//! `plan emit`: what the execution engine passes on, computed from the stores
//! rather than assembled by hand from row reads. Each leaf prints one JSON
//! object and writes nothing, save `gate-list --run-dir`, which writes the
//! scripts `gate run-list` executes. As in `plan probes`, no stored command is
//! run: an `after:` premise's check is printed for the orchestrator to read.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::Command;

use anyhow::Result;
use serde_json::{Value as JsonValue, json};
use sha2::{Digest, Sha256};
use toml::Value as TomlValue;

use super::claims;
use super::gate::list::{
    GateSets, add_pending, base_list, gate_sets, gate_sets_with, milestone_config, narrow_owned,
    narrow_run_entry, narrows_of, owed_proof_entries, size_entries, split_carried,
    whitespace_round,
};
use super::gate::run_dir::{self, RunEntry};
use super::schema::{CheckResult, GateAcceptKind, PlanStore, RunState};
use super::schema_request::Request;
use super::store;
use super::surface_brief::{self, HeldPassage};
use super::surface_round;
use crate::capture::state_names;
use crate::cli::{
    PlanEmitCommitNotesArgs, PlanEmitGateListArgs, PlanEmitLaunchArgs, PlanEmitOp,
    PlanEmitReproduceUnitsArgs, PlanEmitSurfaceArgs, ReadIntegrityArgs,
};
use crate::convert::toml_to_json;
use crate::design::Grade;
use crate::errors::{ErrorKind, tagged_err};
use crate::gates_config::GatesConfig;
use crate::generated::canonical_path;
use crate::integrity::hex_lower;
use crate::io::{read_toml, repo_or_cwd_root};
use crate::output::print_json_line;
use crate::review::reproduce_state;
use crate::tasks::schema::{
    MilestoneSpec, Premise, RUN_BY_WORKER, Status, Store, TaskRow, TaskSpec, premise_target,
};
use crate::tasks::surfaces::{MustHave, Surface, SurfaceState, unknown_key};
use crate::tasks::{load_store, resolve_store_path};
use crate::time::instant;
use crate::ui_capture::{self, CaptureCommand};

/// The `spec.executor` values a worker is launched for.
pub(super) const EXECUTORS: [&str; 2] = ["lite", "deep"];
/// A row whose `agent` is one of these has had a worker start on it.
pub(super) const WORKER_AGENTS: [&str; 2] = ["plan-worker-lite", "plan-worker-deep"];
const ANCHOR_CHECK: &str = "tomlctl review anchor ";
const PREMISE_AT_BASE: &str = "base";
const VERDICT_HOLDS: &str = "holds";
const VERDICT_FAILS: &str = "fails";
const VERDICT_UNCHECKED: &str = "unchecked";

fn refuse(message: String) -> anyhow::Error {
    tagged_err(ErrorKind::Validation, None, message)
}

pub(super) fn dispatch(op: PlanEmitOp) -> Result<()> {
    match op {
        PlanEmitOp::LaunchArgs(args) => launch_args(args),
        PlanEmitOp::GateList(args) => gate_list(args),
        PlanEmitOp::ReproduceUnits(args) => reproduce_units(args),
        PlanEmitOp::LaneCheck(args) => super::lane::lane_check(args),
        PlanEmitOp::CommitPaths(args) => super::commit_paths::run(args),
        PlanEmitOp::CommitNotes(args) => commit_notes(args),
        PlanEmitOp::Schedule(args) => super::schedule::run(args),
        PlanEmitOp::SurfaceArgs(args) => surface_args(args),
    }
}

/// The flow's task store, refused when it declares no milestone `milestone`.
pub(super) fn load_milestone_store(
    slug: &str,
    milestone: &str,
    verify_integrity: bool,
) -> Result<Store> {
    let path = resolve_store_path(Some(slug), None)?;
    if !path.exists() {
        store::require_plan_store(&store::resolve(slug)?)?;
    }
    let tasks = load_store(
        &path,
        &ReadIntegrityArgs {
            verify_integrity,
            strict_read: true,
        },
    )?;
    if !tasks.milestones.iter().any(|m| m.id == milestone) {
        return Err(refuse(format!(
            "`--milestone {milestone}` names no milestone in the store"
        )));
    }
    Ok(tasks)
}

fn launch_args(args: PlanEmitLaunchArgs) -> Result<()> {
    let PlanEmitLaunchArgs {
        target,
        milestone,
        max_compile_parallel,
        integrity,
    } = args;
    if max_compile_parallel == Some(0) {
        return Err(refuse(
            "`--max-compile-parallel 0` must be at least 1".to_string(),
        ));
    }
    // Stamped before the read, so a trail row written after the read never
    // escapes both the lane check's window and its digest.
    let taken = crate::time::now_toml_datetime()?;
    let tasks = load_milestone_store(&target.slug, &milestone, integrity.verify_integrity)?;
    let digest_at = super::lane::window_open(&tasks, &taken)?;
    let process_root = repo_or_cwd_root()?;
    let root = git(&process_root, &["rev-parse", "--show-toplevel"])?;
    let head = git(&process_root, &["rev-parse", "--verify", "HEAD^{commit}"])?;
    let plan = optional_plan(&target.slug, integrity.verify_integrity)?;
    let held = handover_holds(plan.as_ref());
    let launch = Launch::build(&tasks, &milestone, &head, &held)?;
    let ids: Vec<u32> = launch.tasks.iter().map(|task| task.id).collect();
    let store_digest =
        super::lane::encode_digest(&super::lane::store_digest(&tasks, &ids, &digest_at));

    let dispatched: Vec<JsonValue> = launch
        .tasks
        .iter()
        .map(|task| {
            let mut entry = json!({
                "id": task.id,
                "title": task.title,
                "executor": task.executor,
                "needs": task.needs,
                "after": task.after,
                "files": task.files,
                "conflicts": task.conflicts,
            });
            if task.builds {
                entry["builds"] = json!(true);
            }
            entry
        })
        .collect();
    let mut args = json!({
        "slug": target.slug,
        "milestone": milestone,
        "root": root,
    });
    if let Some(cap) = max_compile_parallel {
        args["max_compile_parallel"] = json!(cap);
    }
    args["tasks"] = json!(dispatched);
    let args_sha256 = hex_lower(&Sha256::digest(serde_json::to_string(&args)?.as_bytes()));
    let after_checks: Vec<JsonValue> = launch
        .after_checks
        .iter()
        .map(|check| {
            json!({
                "task": check.task,
                "premise": check.premise,
                "after": check.after,
                "check": check.check,
            })
        })
        .collect();
    let dropped: Vec<JsonValue> = launch
        .dropped
        .iter()
        .map(|(id, reason)| json!({ "id": id, "reason": reason }))
        .collect();
    print_json_line(&json!({
        "args": args,
        "args_sha256": args_sha256,
        "store_digest": store_digest,
        "digest_at": digest_at.to_string(),
        "after_checks": after_checks,
        "dropped": dropped,
    }))
}

/// Each milestone row's newest attempt, the last of the row's `[[attempt]]`
/// entries in store order: its summary and the commands of its `not-run`
/// checks, both empty for a row no attempt records.
fn commit_notes(args: PlanEmitCommitNotesArgs) -> Result<()> {
    let PlanEmitCommitNotesArgs {
        target,
        milestone,
        integrity,
    } = args;
    let tasks = load_milestone_store(&target.slug, &milestone, integrity.verify_integrity)?;
    let plan = optional_plan(&target.slug, integrity.verify_integrity)?;
    let attempts = plan
        .as_ref()
        .map_or(&[][..], |plan| plan.attempts.as_slice());
    let rows: Vec<JsonValue> = tasks
        .items
        .iter()
        .filter(|row| row.milestone == milestone)
        .map(|row| {
            let newest = attempts.iter().rfind(|attempt| attempt.task == row.id);
            let not_run: Vec<&str> = newest
                .into_iter()
                .flat_map(|attempt| &attempt.checks)
                .filter(|check| check.result == CheckResult::NotRun)
                .map(|check| check.command.as_str())
                .collect();
            json!({
                "id": row.id,
                "title": row.title,
                "summary": newest.map_or("", |attempt| attempt.summary.as_str()),
                "not_run": not_run,
            })
        })
        .collect();
    print_json_line(&json!({ "tasks": rows }))
}

/// Everything a critic is given. A round and a test pair both fill it, so the
/// two are asked the same way; what would tell the new candidate from the old,
/// the picked direction and the builder's reasons have no field here.
struct CriticArgs {
    job: String,
    grade: Option<Grade>,
    passages: Vec<HeldPassage>,
    /// The document's other passages by name, empty under a placeholder.
    outline: JsonValue,
    must_haves: Vec<MustHave>,
    /// Named as their captures are.
    states: Vec<SurfaceState>,
    /// The text of the document's "Choosing a part", as in [`surface_brief::HeldTo`].
    part_tables: Vec<String>,
    candidates: Vec<(char, String)>,
    note: String,
}

impl CriticArgs {
    fn to_json(&self) -> Result<JsonValue> {
        let passages: Vec<JsonValue> = self
            .passages
            .iter()
            .map(|p| json!({ "name": p.name, "text": p.text, "firm": p.firm }))
            .collect();
        let must_haves: Vec<JsonValue> = surface_brief::users_first(&self.must_haves)
            .into_iter()
            .map(|m| json!({ "text": m.text, "by": m.by }))
            .collect();
        let states: Vec<JsonValue> = self
            .states
            .iter()
            .map(|s| {
                json!({
                    "name": s.name,
                    "shows": s.shows,
                    "size": s.size,
                    "theme": s.theme,
                    "must_fit": s.must_fit,
                })
            })
            .collect();
        let candidates: Vec<JsonValue> = self
            .candidates
            .iter()
            .map(|(letter, dir)| json!({ "letter": letter, "dir": dir }))
            .collect();
        Ok(json!({
            "job": self.job,
            "grade": self.grade.map(Grade::as_str),
            "passages": passages,
            "outline": self.outline,
            "must_haves": must_haves,
            "states": states,
            "shared_parts": surface_brief::shared_parts(&self.part_tables)?,
            "candidates": candidates,
            "note": self.note,
        }))
    }
}

fn surface_args(args: PlanEmitSurfaceArgs) -> Result<()> {
    let root = repo_or_cwd_root()?;
    let critic = match (&args.pair, &args.out) {
        (Some(pair), Some(out)) => pair_critic_args(&root, pair, out, args.reading)?,
        _ => round_critic_args(&root, &args)?,
    };
    print_json_line(&critic.to_json()?)
}

/// The round `--round` names.
pub(super) fn parse_round(name: &str) -> Result<surface_round::Round> {
    surface_round::Round::parse(name).ok_or_else(|| {
        refuse(format!(
            "`--round {name}` is no round: expected {}",
            surface_round::Round::NAMES
        ))
    })
}

/// The surface `id` of `milestone`.
pub(super) fn surface_in<'a>(tasks: &'a Store, milestone: &str, id: &str) -> Result<&'a Surface> {
    tasks
        .milestones
        .iter()
        .filter(|spec| spec.id == milestone)
        .flat_map(|spec| &spec.surfaces)
        .find(|surface| surface.id == id)
        .ok_or_else(|| {
            tagged_err(
                ErrorKind::NotFound,
                None,
                format!("milestone `{milestone}` holds no surface `{id}`"),
            )
        })
}

fn round_critic_args(root: &Path, args: &PlanEmitSurfaceArgs) -> Result<CriticArgs> {
    let (Some(slug), Some(milestone), Some(id), Some(round)) =
        (&args.slug, &args.milestone, &args.surface, &args.round)
    else {
        return Err(refuse(
            "a surface is named by `--slug`, `--milestone`, `--surface` and `--round`".to_string(),
        ));
    };
    let round = parse_round(round)?;
    let tasks = load_milestone_store(slug, milestone, args.integrity.verify_integrity)?;
    let surface = surface_in(&tasks, milestone, id)?;
    let paths = surface_round::SurfacePaths {
        slug,
        milestone,
        surface: id,
    };
    let reading = paths.reading(round, args.reading);
    let candidates = surface_round::candidates(root, &reading);
    if candidates.is_empty() {
        return Err(tagged_err(
            ErrorKind::NotFound,
            Some(root.join(&reading)),
            format!(
                "{reading} holds no candidate: the round is not laid out, or has no such reading"
            ),
        ));
    }
    let capture = ui_capture::command_or_refusal(root)?;
    let states = captured_states(root, &candidates, &surface.states, &capture)?;
    let held = surface_brief::held_to(root, surface)?;
    let (grade, passages, outline, part_tables) = match held {
        Some(held) => {
            let outline = match held.grade {
                Grade::Placeholder => json!([]),
                Grade::Forming | Grade::Settled => held.rest,
            };
            (Some(held.grade), held.passages, outline, held.part_tables)
        }
        None => (None, Vec::new(), json!([]), Vec::new()),
    };
    Ok(CriticArgs {
        job: surface.job.clone(),
        grade,
        passages,
        outline,
        must_haves: surface.must_haves.clone(),
        states,
        part_tables,
        candidates,
        note: paths.note(round, args.reading),
    })
}

fn pair_critic_args(root: &Path, pair: &Path, out: &Path, reading: u32) -> Result<CriticArgs> {
    let dir = canonical_path(&pair.to_string_lossy());
    let name = surface_round::pair_name(&dir).ok_or_else(|| {
        refuse(format!(
            "`--pair {}` names no folder under a `pairs/` folder",
            pair.display()
        ))
    })?;
    let sides = surface_round::pair_sides(reading).ok_or_else(|| {
        refuse(format!(
            "`--reading {reading}`: a test pair has readings 1 and 2"
        ))
    })?;
    let brief = PairBrief::read(&root.join(&dir))?;
    let candidates: Vec<(char, String)> = sides
        .into_iter()
        .map(|(letter, side)| (letter, format!("{dir}/{side}")))
        .collect();
    let states = captured_states(
        root,
        &candidates,
        &brief.surface.states,
        &CaptureCommand::default(),
    )?;
    Ok(CriticArgs {
        job: brief.surface.job,
        grade: Some(brief.grade),
        passages: brief.passages,
        outline: json!([]),
        must_haves: brief.surface.must_haves,
        states,
        part_tables: brief.part_table.into_iter().collect(),
        candidates,
        note: surface_round::pair_note(&out.to_string_lossy(), &name, reading),
    })
}

/// Those of `states` a candidate's folder holds a capture of, each under its
/// captured name. A round leaves out a state that did not change, so one that
/// is in no folder is none of the critic's.
pub(super) fn captured_states(
    root: &Path,
    candidates: &[(char, String)],
    states: &[SurfaceState],
    capture: &CaptureCommand,
) -> Result<Vec<SurfaceState>> {
    let mut held = BTreeSet::new();
    for (_, dir) in candidates {
        held.extend(state_names(&root.join(dir))?);
    }
    let captured: Vec<SurfaceState> = states
        .iter()
        .map(|state| SurfaceState {
            name: capture.captured_name(&state.name, &state.theme),
            ..state.clone()
        })
        .filter(|state| held.contains(&state.name))
        .collect();
    if captured.is_empty() {
        let dirs: Vec<&str> = candidates.iter().map(|(_, dir)| dir.as_str()).collect();
        return Err(refuse(format!(
            "no state of the surface has a picture or grid in {}",
            dirs.join(", ")
        )));
    }
    Ok(captured)
}

/// What a test pair's `brief.toml` says in place of a surface and a design home.
pub(super) struct PairBrief {
    /// Its job, states and must-haves alone.
    pub(super) surface: Surface,
    pub(super) grade: Grade,
    pub(super) passages: Vec<HeldPassage>,
    part_table: Option<String>,
}

impl PairBrief {
    pub(super) fn read(dir: &Path) -> Result<Self> {
        let path = dir.join("brief.toml");
        let doc = read_toml(&path)?;
        Self::parse(doc).map_err(|reason| {
            let message = format!("{}: {reason}", path.display());
            tagged_err(ErrorKind::Validation, Some(path.clone()), message)
        })
    }

    fn parse(doc: TomlValue) -> std::result::Result<Self, String> {
        let TomlValue::Table(mut table) = doc else {
            return Err("not a table".to_string());
        };
        let grade = table.remove("grade");
        let grade = grade
            .as_ref()
            .and_then(TomlValue::as_str)
            .and_then(Grade::parse)
            .ok_or("`grade` must be placeholder, forming or settled")?;
        let part_table = match table.remove("parts_table") {
            None => None,
            Some(TomlValue::String(text)) => Some(text),
            Some(_) => return Err("`parts_table` must be a string".to_string()),
        };
        let passages = match table.remove("passages") {
            None => Vec::new(),
            Some(TomlValue::Array(entries)) => entries
                .iter()
                .map(pair_passage)
                .collect::<Option<Vec<_>>>()
                .ok_or(PASSAGE_SHAPE)?,
            Some(_) => return Err(PASSAGE_SHAPE.to_string()),
        };
        if let Some(key) = table
            .keys()
            .find(|key| !["job", "states", "must_haves"].contains(&key.as_str()))
        {
            return Err(format!("unknown key `{key}`"));
        }
        table.insert("id".to_string(), TomlValue::String("pair".to_string()));
        let row = TomlValue::Table(table);
        if let Some(problem) = toml_to_json(&row).as_object().and_then(unknown_key) {
            return Err(problem);
        }
        let surface = Surface::from_toml(&row, "brief").map_err(|e| format!("{e:#}"))?;
        if surface.job.trim().is_empty() {
            return Err("`job` is missing".to_string());
        }
        Ok(Self {
            surface,
            grade,
            passages,
            part_table,
        })
    }
}

const PASSAGE_SHAPE: &str =
    "`passages` must be a list of tables with a `name`, a `text` and an optional `firm`";

fn pair_passage(entry: &TomlValue) -> Option<HeldPassage> {
    let table = entry.as_table()?;
    if table
        .keys()
        .any(|key| !["name", "text", "firm"].contains(&key.as_str()))
    {
        return None;
    }
    Some(HeldPassage {
        place: String::new(),
        name: table.get("name")?.as_str()?.to_string(),
        text: table.get("text")?.as_str()?.to_string(),
        firm: match table.get("firm") {
            None => false,
            Some(firm) => firm.as_bool()?,
        },
    })
}

/// The flow's plan store, `None` when the flow has no `plan.toml`.
pub(super) fn optional_plan(slug: &str, verify_integrity: bool) -> Result<Option<PlanStore>> {
    let path = store::resolve(slug)?;
    if !path.is_file() {
        return Ok(None);
    }
    let read = ReadIntegrityArgs {
        verify_integrity,
        strict_read: false,
    };
    store::load(&path, &read).map(Some)
}

/// Each task a handover not yet `done` blocks, keyed to the first such
/// handover in store order.
fn handover_holds(plan: Option<&PlanStore>) -> BTreeMap<u32, String> {
    let mut held = BTreeMap::new();
    for handover in plan
        .into_iter()
        .flat_map(|plan| &plan.handovers)
        .filter(|handover| !handover.done)
    {
        for &task in &handover.blocks {
            held.entry(task).or_insert_with(|| handover.id.clone());
        }
    }
    held
}

/// The milestone's gates in stored order, then each gate-owned accept check of
/// its rows by row id and entry. A gate named in the milestone's
/// `external_gates`, or a gate-owned accept check whose `effect` is
/// `external`, goes to `held` instead of `commands`, with the `source` it
/// would have had there; each proof the milestone's latest run holds
/// `unjudged` also joins `held`, as its check run whole, so the held run
/// settles it. A held command, plan-marked or named by `--hold`, that an
/// `accept` of the latest run's round names is settled and left out of
/// `held`; `held` is printed only when it is not empty. Each
/// command carries its runner facts, `commands` run task, cheap, then suite,
/// and a check a suite gate proves is printed under `proofs` instead. A
/// milestone whose row holds the gates config reads it at `HEAD` and prints
/// `gates_config = "head"`. A milestone with `base_links`,
/// `base_copies`, `base_overlays` or `base_cleanup` gets a `base` object
/// holding the links and copies, and the overlays and cleanup when set. A milestone with
/// `ui_states` also gets a `visual` object holding its look entries, which
/// are judged rather than run and so never enter `commands` or `skipped`, and
/// its state and control descriptions under `describe`.
/// With `--after-round`, a whitespace-only change since that round moves the
/// commands it passed to `carried`. With `--narrow`, the list is the fix
/// round's narrow list instead, and only it and `scope` are printed. With
/// `--run-dir`, the commands, or with `--held` the held rows, or with `--base`
/// the base rerun's list, are also written there, each printed with its `id`.
fn gate_list(args: PlanEmitGateListArgs) -> Result<()> {
    let PlanEmitGateListArgs {
        target,
        milestone,
        after_round,
        narrow,
        run_dir,
        timeout_s,
        hold,
        held: write_held,
        base,
        integrity,
    } = args;
    let tasks = load_milestone_store(&target.slug, &milestone, integrity.verify_integrity)?;
    let milestone_spec = tasks.milestones.iter().find(|spec| spec.id == milestone);
    let root = repo_or_cwd_root()?;
    let plan = optional_plan(&target.slug, integrity.verify_integrity)?;
    let requests = plan
        .as_ref()
        .map_or(&[][..], |plan| plan.requests.as_slice());
    let config = milestone_config(&tasks, requests, &milestone, &root)?;
    let header = run_dir::ListHeader {
        milestone: milestone.clone(),
        round: list_round(plan.as_ref(), &milestone, narrow.or(after_round)),
        scope: if narrow.is_some() { "narrow" } else { "full" }.to_string(),
    };
    let writer = run_dir.map(|dir| RunDirCall {
        dir,
        config: &config.config,
        timeout_s: timeout_s.unwrap_or(run_dir::DEFAULT_TIMEOUT_S),
        root: &root,
        header,
    });
    if let Some(round) = narrow {
        let plan = plan.unwrap_or_default();
        let narrowed = narrow_owned(&plan, &tasks, &milestone, round, &root)?;
        let mut commands = narrowed.commands;
        let with_dropped = |mut out: JsonValue| {
            if !narrowed.dropped.is_empty() {
                out["dropped"] = json!(narrowed.dropped);
            }
            out
        };
        let Some(writer) = writer else {
            return print_json_line(&with_dropped(
                json!({ "commands": commands, "scope": "narrow" }),
            ));
        };
        refuse_unlisted_holds(&hold, &commands)?;
        let full = gate_sets(&tasks, &plan.requests, &milestone, &root)?;
        if base {
            let mut held: BTreeSet<String> = full
                .held
                .iter()
                .filter_map(|entry| entry["command"].as_str().map(str::to_string))
                .collect();
            held.extend(hold);
            let entries = base_list(
                &plan,
                &tasks,
                &milestone,
                round,
                &root,
                &held,
                &config.config,
            )?;
            let (dir, ids) = writer.write(&entries, Some(&plan))?;
            let printed: Vec<JsonValue> = entries
                .iter()
                .zip(&ids)
                .map(|(entry, id)| {
                    let mut row =
                        json!({ "id": id, "command": entry.command, "source": entry.source });
                    if entry.skip {
                        row["skip"] = json!(true);
                    }
                    if let Some(tier) = &entry.tier {
                        row["tier"] = json!(tier);
                    }
                    row
                })
                .collect();
            return print_json_line(&with_dropped(json!({
                "commands": printed,
                "scope": "narrow",
                "base": true,
                "run_dir": dir,
            })));
        }
        let held_full: Vec<&str> = full
            .held
            .iter()
            .filter_map(|entry| entry["command"].as_str())
            .collect();
        let (mut held, listed): (Vec<JsonValue>, Vec<JsonValue>) =
            commands.into_iter().partition(|entry| {
                narrows_of(entry)
                    .iter()
                    .any(|full| held_full.contains(full))
                    || entry["command"]
                        .as_str()
                        .is_some_and(|command| hold.iter().any(|held| held == command))
            });
        commands = listed;
        let accepted = accepted_commands(Some(&plan), &milestone);
        held.retain(|entry| !settled_by_accept(entry, &accepted));
        let known: Vec<JsonValue> = full.commands.iter().chain(&full.held).cloned().collect();
        let written = if write_held { &mut held } else { &mut commands };
        let entries: Vec<RunEntry> = written
            .iter()
            .map(|entry| narrow_run_entry(entry, &known, &config.config))
            .collect();
        let (dir, ids) = writer.write(&entries, Some(&plan))?;
        stamp_ids(written, &ids);
        let mut out =
            with_dropped(json!({ "commands": commands, "scope": "narrow", "run_dir": dir }));
        if !held.is_empty() {
            out["held"] = json!(held);
        }
        return print_json_line(&out);
    }
    let mut sets = gate_sets_with(&tasks, &milestone, &root, &config)?;
    add_pending(
        &mut sets,
        &tasks,
        &milestone,
        &target.slug,
        &root,
        &config.config,
    );
    let GateSets {
        mut commands,
        mut held,
        skipped,
        looks,
        proofs,
        config_at_head,
    } = sets;
    let mut carried: Option<Vec<JsonValue>> = None;
    if let Some(round) = after_round
        && let Some(run) = plan
            .as_ref()
            .and_then(|plan| whitespace_round(plan, &tasks, &milestone, round, &root))
    {
        let (pass, owed) = split_carried(commands, run);
        commands = owed;
        carried = Some(pass);
    }
    if let Some(plan) = &plan {
        for entry in owed_proof_entries(plan, &tasks, &milestone, &root, &config.config)? {
            if !held
                .iter()
                .any(|known| known["command"] == entry["command"])
            {
                held.push(entry);
            }
        }
    }
    let accepted = accepted_commands(plan.as_ref(), &milestone);
    held.retain(|entry| !settled_by_accept(entry, &accepted));
    let mut written_to: Option<String> = None;
    if let Some(writer) = writer {
        refuse_unlisted_holds(&hold, &commands)?;
        let (moved, kept): (Vec<JsonValue>, Vec<JsonValue>) =
            commands.into_iter().partition(|entry| {
                entry["command"]
                    .as_str()
                    .is_some_and(|command| hold.iter().any(|held| held == command))
            });
        commands = kept;
        held.extend(
            moved
                .into_iter()
                .filter(|entry| !settled_by_accept(entry, &accepted)),
        );
        let written = if write_held { &mut held } else { &mut commands };
        let entries: Vec<RunEntry> = written.iter().map(RunEntry::from_list).collect();
        let (dir, ids) = writer.write(&entries, plan.as_ref())?;
        stamp_ids(written, &ids);
        written_to = Some(dir);
    }
    let mut out = json!({ "commands": commands, "skipped": skipped });
    if let Some(dir) = written_to {
        out["run_dir"] = json!(dir);
    }
    if after_round.is_some() {
        if let Some(carried) = &carried {
            out["carried"] = json!(carried);
        }
        out["narrowed"] = json!(carried.is_some());
    }
    if !held.is_empty() {
        out["held"] = json!(held);
    }
    if !proofs.is_empty() {
        out["proofs"] = json!(proofs);
    }
    if config_at_head {
        out["gates_config"] = json!("head");
    }
    if let Some(spec) = milestone_spec.filter(|spec| {
        !spec.base_links.is_empty()
            || !spec.base_copies.is_empty()
            || !spec.base_overlays.is_empty()
            || !spec.base_cleanup.is_empty()
    }) {
        let mut base = json!({ "links": spec.base_links, "copies": spec.base_copies });
        if !spec.base_overlays.is_empty() {
            base["overlays"] = json!(spec.base_overlays);
        }
        if !spec.base_cleanup.is_empty() {
            base["cleanup"] = json!(spec.base_cleanup);
        }
        out["base"] = base;
    }
    if let Some(spec) = milestone_spec.filter(|spec| !spec.ui_states.is_empty()) {
        out["visual"] = visual_object(spec, &looks);
    }
    print_json_line(&out)
}

/// The visual pass's input: the milestone's states, controls and look entries,
/// and under `describe` the text of each state or control that has one,
/// printed only when one has.
fn visual_object(spec: &MilestoneSpec, looks: &[JsonValue]) -> JsonValue {
    let mut visual = json!({
        "states": spec.ui_states,
        "controls": spec.ui_controls,
        "looks": looks,
    });
    let describe: BTreeMap<&String, &String> = spec
        .ui_describe
        .iter()
        .filter(|(name, _)| spec.ui_states.contains(name) || spec.ui_controls.contains(name))
        .collect();
    if !describe.is_empty() {
        visual["describe"] = json!(describe);
    }
    visual
}

/// Where and how `plan emit gate-list --run-dir` writes its directory.
struct RunDirCall<'a> {
    dir: std::path::PathBuf,
    config: &'a GatesConfig,
    timeout_s: u64,
    root: &'a Path,
    header: run_dir::ListHeader,
}

/// The commands an `accept` of the round of `milestone`'s latest gate run
/// names. Such an accept settles each held command it names, run or not, so
/// the held run must not run it again.
fn accepted_commands(plan: Option<&PlanStore>, milestone: &str) -> BTreeSet<String> {
    let Some(plan) = plan else {
        return BTreeSet::new();
    };
    let Some(round) = plan
        .gate_rounds
        .iter()
        .filter(|gate| gate.milestone == milestone)
        .map(|gate| gate.round)
        .max()
    else {
        return BTreeSet::new();
    };
    plan.gate_accepts
        .iter()
        .filter(|accept| {
            accept.milestone == milestone
                && accept.round == round
                && accept.kind == GateAcceptKind::Accept
        })
        .flat_map(|accept| accept.commands.iter().map(|c| c.command.clone()))
        .collect()
}

/// Whether `entry`, a held row, is a command `accepted` names, as its own text
/// or a full command it narrows. An unjudged proof is never one: only a
/// passing row settles it.
fn settled_by_accept(entry: &JsonValue, accepted: &BTreeSet<String>) -> bool {
    if accepted.is_empty() || entry["unjudged"].as_bool() == Some(true) {
        return false;
    }
    entry["command"]
        .as_str()
        .into_iter()
        .chain(narrows_of(entry))
        .any(|command| accepted.contains(command))
}

/// The round a written list gates: one past the round `after` names, or
/// with neither `--narrow` nor `--after-round` the latest round the plan
/// records for `milestone`, `0` before any.
fn list_round(plan: Option<&PlanStore>, milestone: &str, after: Option<u32>) -> u32 {
    after.map_or_else(
        || {
            plan.into_iter()
                .flat_map(|plan| &plan.gate_rounds)
                .filter(|round| round.milestone == milestone)
                .map(|round| round.round)
                .max()
                .unwrap_or(0)
        },
        |round| round.saturating_add(1),
    )
}

impl RunDirCall<'_> {
    /// Writes `entries`, each with its expected duration from `plan`'s gate
    /// runs and marked `continue_on_fail` when a run recorded its command as a
    /// base failure, and returns the directory, absolute with `/`, and each entry's id.
    fn write(
        &self,
        entries: &[RunEntry],
        plan: Option<&PlanStore>,
    ) -> Result<(String, Vec<String>)> {
        let dir = run_dir::prepare(self.root, &self.dir)?;
        let mut entries = entries.to_vec();
        if let Some(plan) = plan {
            size_entries(&mut entries, plan);
            run_dir::mark_routed_base(&mut entries, plan, &self.header.milestone);
        }
        let ids = run_dir::write_headed(
            &dir,
            Some(self.header.clone()),
            &entries,
            self.config,
            &self.config.transient_patterns,
            self.timeout_s,
        )?;
        Ok((dir.to_string_lossy().replace('\\', "/"), ids))
    }
}

/// Refuses a `--hold` that is not, byte for byte, one of `listed`'s commands.
fn refuse_unlisted_holds(hold: &[String], listed: &[JsonValue]) -> Result<()> {
    for command in hold {
        if !listed
            .iter()
            .any(|entry| entry["command"].as_str() == Some(command.as_str()))
        {
            return Err(refuse(format!(
                "`--hold {command}` names no listed command: give one exactly as the list \
                 prints it"
            )));
        }
    }
    Ok(())
}

fn stamp_ids(entries: &mut [JsonValue], ids: &[String]) {
    for (entry, id) in entries.iter_mut().zip(ids) {
        entry["id"] = json!(id);
    }
}

/// Every command the milestone's gate list names, `commands` then `held`,
/// under the gates config `requests` grant as the emitted list reads it.
pub(super) fn gate_commands(
    tasks: &Store,
    requests: &[Request],
    milestone: &str,
    root: &Path,
) -> Result<Vec<String>> {
    let sets = gate_sets(tasks, requests, milestone, root)?;
    Ok(sets
        .commands
        .iter()
        .chain(&sets.held)
        .filter_map(|entry| entry["command"].as_str().map(str::to_string))
        .collect())
}

use crate::layout::REVIEW_RUNS_DIR;
const FLOW_REVIEW_PREFIX: &str = ".claude/flows/";
const SCOPE_REVIEW_SUFFIX: &str = ".toml";

fn flow_review_suffix() -> String {
    format!("/{}", crate::layout::REVIEW_STORE_FILE)
}

fn scope_review_prefix() -> String {
    format!(".claude/{}/", crate::layout::REVIEW_SCOPE_DIR)
}
const ROUTE_CHECKER: &str = "checker";
const ROUTE_VERIFIER: &str = "verifier";

/// A `[[finding_links]]` store path read back as the object the review
/// pipeline takes: `("slug", s)` or `("scope", s)`.
fn review_store_key(rel: &str) -> Result<(&'static str, &str)> {
    let flow_suffix = flow_review_suffix();
    let scope_prefix = scope_review_prefix();
    let (key, name) = if let Some(slug) = rel
        .strip_prefix(FLOW_REVIEW_PREFIX)
        .and_then(|rest| rest.strip_suffix(flow_suffix.as_str()))
    {
        ("slug", slug)
    } else if let Some(scope) = rel
        .strip_prefix(scope_prefix.as_str())
        .and_then(|rest| rest.strip_suffix(SCOPE_REVIEW_SUFFIX))
    {
        ("scope", scope)
    } else {
        return Err(refuse(format!(
            "finding link store `{rel}` is neither {FLOW_REVIEW_PREFIX}<slug>{flow_suffix} \
             nor {scope_prefix}<scope>{SCOPE_REVIEW_SUFFIX}"
        )));
    };
    crate::flow::validate_slug(name)?;
    Ok((key, name))
}

/// One apply row's findings in one review store.
struct Unit<'a> {
    row: &'a TaskRow,
    findings: Vec<String>,
}

/// The milestone's units grouped by review store path. A finding several rows
/// fix belongs to the highest-id row among them.
fn milestone_units<'a>(tasks: &'a Store, milestone: &str) -> BTreeMap<&'a str, Vec<Unit<'a>>> {
    let mut members: Vec<&TaskRow> = tasks
        .items
        .iter()
        .filter(|row| row.milestone == milestone)
        .collect();
    members.sort_unstable_by_key(|row| row.id);
    let mut owner: BTreeMap<(&str, &str), u32> = BTreeMap::new();
    for row in &members {
        for link in tasks.finding_links.iter().filter(|l| l.r#ref == row.r#ref) {
            for finding in &link.fixes {
                owner.insert((link.store.as_str(), finding.as_str()), row.id);
            }
        }
    }
    let mut by_store: BTreeMap<&str, Vec<Unit>> = BTreeMap::new();
    for row in members {
        for link in tasks.finding_links.iter().filter(|l| l.r#ref == row.r#ref) {
            let units = by_store.entry(link.store.as_str()).or_default();
            let at = match units.iter().position(|unit| unit.row.id == row.id) {
                Some(at) => at,
                None => {
                    units.push(Unit {
                        row,
                        findings: Vec::new(),
                    });
                    units.len() - 1
                }
            };
            for finding in &link.fixes {
                let owned = owner.get(&(link.store.as_str(), finding.as_str())) == Some(&row.id);
                if owned && !units[at].findings.contains(finding) {
                    units[at].findings.push(finding.clone());
                }
            }
        }
    }
    by_store.retain(|_, units| {
        units.retain(|unit| !unit.findings.is_empty());
        !units.is_empty()
    });
    by_store
}

/// The files of the rows dispatched by every `implement:<milestone>` run since
/// the latest finished reproduce run started, or by all of them with no such
/// run. `None` when one of them stored no task list, so no unit can be ruled
/// out.
fn dispatched_files(
    slug: &str,
    tasks: &Store,
    milestone: &str,
    integrity: &ReadIntegrityArgs,
) -> Result<Option<BTreeSet<String>>> {
    let plan = store::load(&store::resolve(slug)?, integrity)?;
    let implement = format!("implement:{milestone}");
    let reproduce = format!("reproduce:{milestone}");
    let checked = plan
        .runs
        .iter()
        .filter(|run| run.step == reproduce && run.state() == RunState::Finished)
        .filter_map(|run| instant(&run.started))
        .max();
    let mut sent: BTreeSet<u32> = BTreeSet::new();
    for run in &plan.runs {
        if run.step != implement || run.state() == RunState::Skipped {
            continue;
        }
        let before_check = checked
            .zip(instant(&run.started))
            .is_some_and(|(since, at)| at <= since);
        if before_check {
            continue;
        }
        if run.tasks.is_empty() {
            return Ok(None);
        }
        sent.extend(&run.tasks);
    }
    Ok(Some(
        tasks
            .items
            .iter()
            .filter(|row| sent.contains(&row.id))
            .flat_map(|row| row.files.iter().cloned())
            .collect(),
    ))
}

fn reproduce_units(args: PlanEmitReproduceUnitsArgs) -> Result<()> {
    let PlanEmitReproduceUnitsArgs {
        target,
        milestone,
        since_launch,
        relaunch,
        round,
        task,
        integrity,
    } = args;
    let named: BTreeSet<&str> = task
        .iter()
        .map(|r| r.trim())
        .filter(|r| !r.is_empty())
        .collect();
    let relaunch_round = match relaunch {
        None if round.is_some() || !task.is_empty() => {
            return Err(refuse(
                "`--round` and `--task` are taken only with `--relaunch`".to_string(),
            ));
        }
        None => None,
        Some(0) => return Err(refuse("`--relaunch` counts from 1".to_string())),
        Some(_) => match round {
            Some(round) if round >= 1 && !named.is_empty() => Some(round),
            Some(0) => return Err(refuse("`--round` counts from 1".to_string())),
            _ => {
                return Err(refuse(
                    "`--relaunch` needs `--round <r>` and `--task <ref>[,<ref>...]`".to_string(),
                ));
            }
        },
    };
    let read_args = ReadIntegrityArgs {
        verify_integrity: integrity.verify_integrity,
        strict_read: false,
    };
    let tasks = load_milestone_store(&target.slug, &milestone, integrity.verify_integrity)?;
    let by_store = milestone_units(&tasks, &milestone);
    let several = by_store.len() > 1;
    let touched = if since_launch {
        dispatched_files(&target.slug, &tasks, &milestone, &read_args)?
    } else {
        None
    };
    let root = repo_or_cwd_root()?;

    let mut launches: Vec<JsonValue> = Vec::new();
    let mut matched: BTreeSet<&str> = BTreeSet::new();
    for (rel, units) in by_store {
        let (key, name) = review_store_key(rel)?;
        let path = root.join(rel);
        if !path.is_file() {
            return Err(tagged_err(
                ErrorKind::NotFound,
                Some(path),
                format!("review store `{rel}` named by the milestone's finding links is missing"),
            ));
        }
        let review = reproduce_state(&path, &target.slug, &milestone, &read_args)?;
        let round = relaunch_round.unwrap_or(review.max_round + 1);

        let mut kept: Vec<JsonValue> = Vec::new();
        for unit in units {
            let task_ref = unit.row.r#ref.as_str();
            if relaunch.is_some() && !named.contains(task_ref) {
                continue;
            }
            matched.insert(task_ref);
            let mut checker = true;
            for finding in &unit.findings {
                let Some(&checkable) = review.checkable.get(finding) else {
                    return Err(tagged_err(
                        ErrorKind::NotFound,
                        Some(path.clone()),
                        format!("no finding {finding} in `{rel}`, which row `{task_ref}` fixes"),
                    ));
                };
                checker &= checkable;
            }
            if since_launch {
                let open = unit.findings.iter().any(|f| !review.gone.contains(f));
                let edited = touched.as_ref().is_none_or(|files| {
                    unit.row
                        .files
                        .iter()
                        .any(|file| files.iter().any(|sent| claims::overlaps(sent, file)))
                });
                if !open && !edited {
                    continue;
                }
            }
            kept.push(json!({
                "task": task_ref,
                "files": unit.row.files,
                "findings": unit.findings,
                "route": if checker { ROUTE_CHECKER } else { ROUTE_VERIFIER },
            }));
        }
        if kept.is_empty() {
            continue;
        }
        let mut run_dir = format!(
            "{REVIEW_RUNS_DIR}/apply-{}-{milestone}-{round}",
            target.slug
        );
        if several {
            run_dir.push_str(&format!("-{name}"));
        }
        if let Some(n) = relaunch {
            run_dir.push_str(&format!("-r{n}"));
        }
        launches.push(json!({
            "mode": "reproduce",
            "store": { (key): name },
            "flow": target.slug,
            "milestone": milestone,
            "round": round,
            "run_dir": run_dir,
            "units": kept,
        }));
    }
    let unmatched: Vec<&str> = named.difference(&matched).copied().collect();
    if !unmatched.is_empty() {
        return Err(refuse(format!(
            "`--task` names no unit of milestone {milestone}: {}",
            unmatched.join(", ")
        )));
    }
    print_json_line(&json!({ "launches": launches }))
}

/// One line of a git command's stdout, trimmed.
fn git(root: &Path, args: &[&str]) -> Result<String> {
    let what = format!("git {}", args.join(" "));
    let out = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .output()
        .map_err(|e| tagged_err(ErrorKind::Other, None, format!("{what}: {e}")))?;
    if !out.status.success() {
        return Err(tagged_err(
            ErrorKind::Other,
            None,
            format!(
                "{what} failed: {}",
                String::from_utf8_lossy(&out.stderr).trim()
            ),
        ));
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

struct Dispatched {
    id: u32,
    title: String,
    executor: String,
    needs: Vec<u32>,
    after: Vec<u32>,
    files: Vec<String>,
    /// The other dispatched tasks holding an overlapping file, ascending.
    conflicts: Vec<u32>,
    /// The task holds a check its worker runs that writes the build.
    builds: bool,
}

struct AfterCheck {
    task: u32,
    premise: usize,
    after: u32,
    check: String,
}

/// A pending member that no rule has dropped yet, with the `after:` premises
/// whose task is a pending member too and so must itself be dispatched.
struct Candidate<'a> {
    row: &'a TaskRow,
    executor: &'a str,
    afters: Vec<(usize, u32, &'a str)>,
}

/// Why a premise leaves its task in or out.
enum PremiseRead<'a> {
    Clear,
    Withhold(String),
    /// `(premise, task, check)`: decided once the dispatch set is known.
    After(usize, u32, &'a str),
}

/// The dispatch set and every member left out of it, keyed by id with the
/// first reason that dropped it.
struct Launch {
    tasks: Vec<Dispatched>,
    after_checks: Vec<AfterCheck>,
    dropped: BTreeMap<u32, String>,
}

impl Launch {
    /// `held` maps each task an undone handover blocks to that handover's id.
    fn build(
        store: &Store,
        milestone: &str,
        head: &str,
        held: &BTreeMap<u32, String>,
    ) -> Result<Self> {
        let mut members: Vec<&TaskRow> = store
            .items
            .iter()
            .filter(|row| row.milestone == milestone)
            .collect();
        members.sort_unstable_by_key(|row| row.id);
        let pending: Vec<&TaskRow> = members
            .iter()
            .copied()
            .filter(|row| row.status == Status::Pending)
            .collect();
        refuse_stale_premises(store, milestone, &pending, head)?;

        let mut dropped: BTreeMap<u32, String> = members
            .iter()
            .filter(|row| row.status != Status::Pending)
            .map(|row| (row.id, "not-pending".to_string()))
            .collect();
        let pending_ids: BTreeSet<u32> = pending.iter().map(|row| row.id).collect();
        let mut candidates: BTreeMap<u32, Candidate> = BTreeMap::new();
        let mut cascades: Vec<u32> = Vec::new();
        for row in &pending {
            let spec = spec_of(store, row);
            let mut afters = Vec::new();
            let mut withheld = None;
            for (index, premise) in spec
                .map_or(&[][..], |spec| &spec.premises)
                .iter()
                .enumerate()
            {
                match read_premise(store, row, index, premise, &pending_ids) {
                    PremiseRead::Clear => {}
                    PremiseRead::Withhold(reason) => {
                        withheld = Some(reason);
                        break;
                    }
                    PremiseRead::After(index, task, check) => afters.push((index, task, check)),
                }
            }
            let executor = spec.map_or("", |spec| spec.executor.as_str());
            let reason = if let Some(reason) = withheld {
                cascades.push(row.id);
                reason
            } else if let Some(handover) = held.get(&row.id) {
                cascades.push(row.id);
                format!("handover:{handover}")
            } else if !EXECUTORS.contains(&executor) {
                cascades.push(row.id);
                let value = if executor.is_empty() {
                    "none"
                } else {
                    executor
                };
                format!("executor:{value}")
            } else if row.files.is_empty() {
                "no-files".to_string()
            } else {
                candidates.insert(
                    row.id,
                    Candidate {
                        row,
                        executor,
                        afters,
                    },
                );
                continue;
            };
            dropped.insert(row.id, reason);
        }
        for id in cascades {
            drop_dependents(store, id, &mut candidates, &mut dropped);
        }

        // Each drop can strand a need or an `after:` target of a row still in,
        // so the needs rule runs until nothing more leaves.
        while let Some((id, reason)) = candidates
            .values()
            .find_map(|candidate| stranded(store, candidate, &candidates))
        {
            candidates.remove(&id);
            dropped.insert(id, reason);
            drop_dependents(store, id, &mut candidates, &mut dropped);
        }

        let mut tasks = Vec::new();
        let mut after_checks = Vec::new();
        for candidate in candidates.values() {
            let row = candidate.row;
            let mut after: Vec<u32> = Vec::new();
            for &(premise, target, check) in &candidate.afters {
                if !after.contains(&target) {
                    after.push(target);
                }
                after_checks.push(AfterCheck {
                    task: row.id,
                    premise,
                    after: target,
                    check: check.to_string(),
                });
            }
            tasks.push(Dispatched {
                id: row.id,
                title: row.title.clone(),
                executor: candidate.executor.to_string(),
                needs: row
                    .needs
                    .iter()
                    .copied()
                    .filter(|need| candidates.contains_key(need))
                    .collect(),
                after,
                files: row.files.clone(),
                conflicts: candidates
                    .values()
                    .filter(|other| other.row.id != row.id && files_conflict(row, other.row))
                    .map(|other| other.row.id)
                    .collect(),
                builds: spec_of(store, row).is_some_and(|spec| {
                    spec.accept
                        .iter()
                        .any(|accept| accept.owner() == RUN_BY_WORKER && accept.writes_build)
                }),
            });
        }
        Ok(Self {
            tasks,
            after_checks,
            dropped,
        })
    }
}

/// Letter case is folded because two spellings are one file on a
/// case-insensitive file system.
fn files_conflict(a: &TaskRow, b: &TaskRow) -> bool {
    a.files
        .iter()
        .any(|x| b.files.iter().any(|y| claims::overlaps_folded(x, y)))
}

pub(super) fn spec_of<'a>(store: &'a Store, row: &TaskRow) -> Option<&'a TaskSpec> {
    store.specs.iter().find(|spec| spec.r#ref == row.r#ref)
}

fn status_of(store: &Store, id: u32) -> Option<Status> {
    store
        .items
        .iter()
        .find(|row| row.id == id)
        .map(|row| row.status)
}

/// The premises the engine's premise run checks: a `base` one, or an `after:`
/// one whose task is done, each with a check to run.
fn checkable(store: &Store, premise: &Premise) -> bool {
    if premise.check.trim().is_empty() {
        return false;
    }
    premise.at == PREMISE_AT_BASE
        || premise_target(&premise.at).is_some_and(|id| status_of(store, id) == Some(Status::Done))
}

/// Refuses a checkable premise with no verdict recorded at `head`: the
/// premises run immediately before the args are built, so an older verdict
/// means that step was skipped.
fn refuse_stale_premises(
    store: &Store,
    milestone: &str,
    pending: &[&TaskRow],
    head: &str,
) -> Result<()> {
    let stale: Vec<String> = pending
        .iter()
        .filter_map(|row| Some((row.id, spec_of(store, row)?)))
        .flat_map(|(id, spec)| {
            spec.premises
                .iter()
                .enumerate()
                .filter(|(_, premise)| checkable(store, premise))
                .filter(|(_, premise)| premise.probe.as_ref().is_none_or(|probe| probe.at != head))
                .map(move |(index, _)| format!("{id}:{index}"))
        })
        .collect();
    if stale.is_empty() {
        return Ok(());
    }
    Err(refuse(format!(
        "premises {} carry no verdict recorded at HEAD {head}: run `tomlctl plan probes --emit \
         --premises --milestone {milestone} --slug <slug>` and record its capture before \
         emitting the launch args",
        stale.join(", ")
    )))
}

fn read_premise<'a>(
    store: &Store,
    row: &TaskRow,
    index: usize,
    premise: &'a Premise,
    pending_members: &BTreeSet<u32>,
) -> PremiseRead<'a> {
    let unchecked =
        || PremiseRead::Withhold(format!("withheld:{}:{index}:{VERDICT_UNCHECKED}", row.id));
    if premise.check.trim().is_empty() {
        return unchecked();
    }
    if premise.at != PREMISE_AT_BASE {
        let Some(target) = premise_target(&premise.at) else {
            return unchecked();
        };
        if status_of(store, target) != Some(Status::Done) {
            return if pending_members.contains(&target) {
                PremiseRead::After(index, target, premise.check.as_str())
            } else {
                unchecked()
            };
        }
    }
    let verdict = premise
        .probe
        .as_ref()
        .map_or(VERDICT_UNCHECKED, |probe| probe.verdict.as_str());
    if verdict == VERDICT_HOLDS
        || (verdict == VERDICT_FAILS && own_anchor_work(store, row, premise))
    {
        PremiseRead::Clear
    } else {
        PremiseRead::Withhold(format!("withheld:{}:{index}:{verdict}", row.id))
    }
}

/// An anchor premise that fails on an apply row a worker already started reads
/// the row's own edit, not a false premise.
fn own_anchor_work(store: &Store, row: &TaskRow, premise: &Premise) -> bool {
    premise.check.starts_with(ANCHOR_CHECK)
        && WORKER_AGENTS.contains(&row.agent.as_str())
        && store
            .finding_links
            .iter()
            .any(|link| link.r#ref == row.r#ref)
}

/// The first need or `after:` target that leaves `candidate` unable to run: a
/// need neither done nor dispatched, or an `after:` task no longer dispatched.
fn stranded(
    store: &Store,
    candidate: &Candidate,
    candidates: &BTreeMap<u32, Candidate>,
) -> Option<(u32, String)> {
    let id = candidate.row.id;
    for &need in &candidate.row.needs {
        let need_row = store.items.iter().find(|row| row.id == need);
        let status = need_row.map(|row| row.status);
        let outside = need_row.is_some_and(|row| row.milestone != candidate.row.milestone);
        if outside && status == Some(Status::Done) {
            if need_row.is_some_and(|row| row.commit.is_empty()) {
                return Some((id, format!("need-not-committed:{need}")));
            }
            continue;
        }
        if status == Some(Status::Done) || candidates.contains_key(&need) {
            continue;
        }
        let status = status.map_or("missing", Status::as_str);
        return Some((id, format!("need-not-done:{need}:{status}")));
    }
    candidate
        .afters
        .iter()
        .find(|(_, target, _)| !candidates.contains_key(target))
        .map(|(premise, _, _)| (id, format!("withheld:{id}:{premise}:{VERDICT_UNCHECKED}")))
}

/// Drops every candidate that transitively needs `id`, over the `needs` and
/// `coupling` edges `tasks closure --down` walks, naming `id` as the cause.
fn drop_dependents(
    store: &Store,
    id: u32,
    candidates: &mut BTreeMap<u32, Candidate>,
    dropped: &mut BTreeMap<u32, String>,
) {
    let mut seen = BTreeSet::from([id]);
    let mut queue = vec![id];
    while let Some(current) = queue.pop() {
        for row in &store.items {
            let depends = row.needs.contains(&current) || row.coupling.contains(&current);
            if depends && seen.insert(row.id) {
                queue.push(row.id);
                if candidates.remove(&row.id).is_some() {
                    dropped.insert(row.id, format!("needs-withheld:{id}"));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_described_state_is_emitted_for_the_visual_pass() {
        let mut spec = MilestoneSpec::new("A", "the cart");
        spec.ui_states = vec!["empty-cart".to_string()];
        spec.ui_controls = vec!["clipped-total".to_string()];
        assert!(
            visual_object(&spec, &[]).get("describe").is_none(),
            "a milestone describing nothing prints no describe"
        );

        spec.ui_describe = super::super::milestone::parse_ui_describe(&[
            "empty-cart :: the cart with no items, at /cart, fixture empty".to_string(),
            "clipped-total :: the cart with three items, at /cart, fixture three".to_string(),
            "empty-cart :: the cart with no items, at /cart?view=list, fixture empty".to_string(),
            "stray :: named by neither list".to_string(),
        ])
        .expect("parses");
        let visual = visual_object(&spec, &[]);
        assert_eq!(
            visual["describe"],
            json!({
                "clipped-total": "the cart with three items, at /cart, fixture three",
                "empty-cart": "the cart with no items, at /cart?view=list, fixture empty",
            }),
            "{visual}"
        );
        assert_eq!(visual["states"], json!(["empty-cart"]));
        assert_eq!(visual["controls"], json!(["clipped-total"]));
    }
}
