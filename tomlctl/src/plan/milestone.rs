//! `plan milestone add` and `plan milestone update`.
//!
//! A milestone is one `[[milestones]]` row: the id, its goal as `rationale`,
//! and its gates and elaboration, written under one lock. A review edit sets
//! one field through the same write as `update`.

use std::collections::BTreeMap;

use anyhow::Result;
use serde_json::{Value as JsonValue, json};

use super::check::tracked_under;
use super::claims::escapes;
use super::store;
use crate::cli::{PlanMilestoneAddArgs, PlanMilestoneUpdateArgs, WriteIntegrityArgs, strict_read};
use crate::convert::distinct;
use crate::errors::{ErrorKind, refusal as refuse, tagged_err};
use crate::generated::canonical_path;
use crate::output::print_json_compact;
use crate::tasks::schema::{
    BASELINE_FAIL, BASELINE_NULL_CONTROL, BASELINE_PASS, BaselineProof, Change, DEFAULT_ACTOR,
    ELABORATION_DEFERRED, ELABORATION_ELABORATED, ELABORATION_FIELD, ELABORATION_UPFRONT, GateLock,
    GateProbe, GateRerun, MilestoneSpec, Store, milestone_ref,
};
use crate::tasks::surfaces::surfaces_json;
use crate::tasks::{
    ReviewEditOutcome, load_store, mutate_store, resolve_store_path, unwritten_outcome,
    written_only,
};

pub(super) fn trimmed(raw: Option<&str>) -> &str {
    raw.map(str::trim).unwrap_or_default()
}

pub(super) fn change(
    id: &str,
    field: &str,
    old: String,
    new: String,
    actor: &str,
    reason: &str,
) -> Result<Change> {
    Ok(Change {
        at: Some(crate::time::now_toml_datetime()?),
        r#ref: milestone_ref(id),
        field: field.to_string(),
        old,
        new,
        actor: actor.to_string(),
        reason: reason.to_string(),
    })
}

const GATE_PROBE_SEPARATOR: &str = " :: ";

/// Splits each `--gate-probe` value at its first ` :: ` into `(gate, probe)`.
/// A gate's own command is refused as its probe, since running it is no cheaper
/// than the gate.
fn parse_gate_probes(raw: &[String]) -> Result<Vec<(String, String)>> {
    raw.iter()
        .map(|value| {
            let Some((gate, probe)) = value.split_once(GATE_PROBE_SEPARATOR) else {
                return Err(refuse(format!(
                    "`--gate-probe {value}` has no ` :: `: pass `<gate> :: <probe>`"
                )));
            };
            if gate.trim().is_empty() || probe.trim().is_empty() {
                return Err(refuse(format!(
                    "`--gate-probe {value}` needs both a gate and a probe around ` :: `"
                )));
            }
            if gate == probe {
                return Err(refuse(format!(
                    "`--gate-probe {value}` names the gate as its own probe: a probe is a cheap \
                     command, such as the gate's dry run"
                )));
            }
            Ok((gate.to_string(), probe.to_string()))
        })
        .collect()
}

/// The stored probes for `pairs`, each of which must name one of `gates`. A
/// pair already in `old` keeps its recorded verdict.
fn gate_probes_for(
    id: &str,
    pairs: &[(String, String)],
    gates: &[String],
    old: &[GateProbe],
) -> Result<Vec<GateProbe>> {
    pairs
        .iter()
        .map(|(gate, probe)| {
            if !gates.contains(gate) {
                return Err(refuse(format!(
                    "`--gate-probe` names `{gate}`, which is no gate of milestone `{id}`"
                )));
            }
            Ok(old
                .iter()
                .find(|entry| &entry.gate == gate && &entry.probe == probe)
                .cloned()
                .unwrap_or_else(|| GateProbe {
                    gate: gate.clone(),
                    probe: probe.clone(),
                    verdict: String::new(),
                    at: String::new(),
                }))
        })
        .collect()
}

/// Splits each `flag` value at its first ` :: ` into `(left, value)`, both
/// non-empty; `left` names the left-hand side in a refusal.
fn parse_gate_pairs(
    flag: &str,
    left: &str,
    what: &str,
    raw: &[String],
) -> Result<Vec<(String, String)>> {
    raw.iter()
        .map(|value| match value.split_once(GATE_PROBE_SEPARATOR) {
            Some((gate, text)) if !gate.trim().is_empty() && !text.trim().is_empty() => {
                Ok((gate.to_string(), text.to_string()))
            }
            Some(_) => Err(refuse(format!(
                "`{flag} {value}` needs both a {left} and a {what} around ` :: `"
            ))),
            None => Err(refuse(format!(
                "`{flag} {value}` has no ` :: `: pass `<{left}> :: <{what}>`"
            ))),
        })
        .collect()
}

/// Refuses a path that is empty, absolute, climbs out of the repository or
/// names the repository itself, since the base tree and a reap act on it under
/// the repository root.
pub(super) fn check_repo_path(flag: &str, path: &str) -> Result<()> {
    let trimmed = path.trim();
    let reason = escapes(trimmed).or_else(|| {
        canonical_path(trimmed)
            .is_empty()
            .then_some("names nothing below the repository root")
    });
    match reason {
        Some(reason) => Err(refuse(format!(
            "`{flag} {path}` is not a repo-relative path inside the repository: it {reason}"
        ))),
        None => Ok(()),
    }
}

/// The base-tree paths for `flag`, each repo-relative and given once.
fn base_paths(flag: &str, raw: &[String]) -> Result<Vec<String>> {
    for (index, path) in raw.iter().enumerate() {
        check_repo_path(flag, path)?;
        if raw[..index].contains(path) {
            return Err(refuse(format!("`{flag} {path}` is given twice")));
        }
    }
    Ok(raw.to_vec())
}

/// Refuses a `--base-link` path with tracked files under it in the repository
/// the verb runs in: a checkout of the revision already holds that path, so the
/// link could never be made. Outside a git work tree nothing is checked.
fn check_links_untracked(links: &[String]) -> Result<()> {
    if links.is_empty() {
        return Ok(());
    }
    let root = crate::io::repo_or_cwd_root()?;
    for link in links {
        if tracked_under(&root, link) {
            return Err(refuse(format!(
                "`--base-link {link}` has tracked files under it, so a base tree's checkout \
                 already holds it and the link can never be made: pass `--base-overlay {link}` \
                 to take in its ignored files instead"
            )));
        }
    }
    Ok(())
}

fn base_cleanup_value(raw: Option<&str>) -> Option<String> {
    raw.map(|text| text.trim().to_string())
}

/// The stored rerun templates for `pairs`, at most one for each of `gates`.
fn gate_reruns_for(
    id: &str,
    pairs: &[(String, String)],
    gates: &[String],
) -> Result<Vec<GateRerun>> {
    let mut kept: Vec<GateRerun> = Vec::new();
    for (gate, rerun) in pairs {
        if !gates.contains(gate) {
            return Err(refuse(format!(
                "`--gate-rerun` names `{gate}`, which is no gate of milestone `{id}`"
            )));
        }
        if kept.iter().any(|entry| &entry.gate == gate) {
            return Err(refuse(format!(
                "`--gate-rerun` gives `{gate}` two templates: pass one per gate"
            )));
        }
        kept.push(GateRerun {
            gate: gate.clone(),
            rerun: rerun.clone(),
        });
    }
    Ok(kept)
}

/// The stored lock files for `pairs`, each naming one of `gates` and each a
/// repo-relative path given once for its gate.
fn gate_locks_for(id: &str, pairs: &[(String, String)], gates: &[String]) -> Result<Vec<GateLock>> {
    let mut kept: Vec<GateLock> = Vec::new();
    for (gate, lock) in pairs {
        if !gates.contains(gate) {
            return Err(refuse(format!(
                "`--gate-lock` names `{gate}`, which is no gate of milestone `{id}`"
            )));
        }
        check_repo_path("--gate-lock", lock)?;
        if kept
            .iter()
            .any(|entry| &entry.gate == gate && &entry.lock == lock)
        {
            return Err(refuse(format!(
                "`--gate-lock {gate} :: {lock}` is given twice"
            )));
        }
        kept.push(GateLock {
            gate: gate.clone(),
            lock: lock.clone(),
        });
    }
    Ok(kept)
}

fn gate_reruns_json(reruns: &[GateRerun]) -> String {
    let pairs: Vec<JsonValue> = reruns
        .iter()
        .map(|entry| json!({ "gate": entry.gate, "rerun": entry.rerun }))
        .collect();
    JsonValue::Array(pairs).to_string()
}

fn gate_locks_json(locks: &[GateLock]) -> String {
    let pairs: Vec<JsonValue> = locks
        .iter()
        .map(|entry| json!({ "gate": entry.gate, "lock": entry.lock }))
        .collect();
    JsonValue::Array(pairs).to_string()
}

/// The gate list and the external marks for `--gate` and `--external-gate`:
/// each external command is appended after the plain gates unless already
/// there, and each external command is stored and marked once. The plain gates
/// are kept as given.
fn gates_and_marks(gates: &[String], external: &[String]) -> (Vec<String>, Vec<String>) {
    let mut all = gates.to_vec();
    let marks = distinct(external.iter().cloned());
    for gate in &marks {
        if !all.contains(gate) {
            all.push(gate.clone());
        }
    }
    (all, marks)
}

/// `--ui yes|no` as the stored call.
fn parse_ui(raw: Option<&str>) -> Result<Option<bool>> {
    match raw.map(str::trim) {
        None => Ok(None),
        Some("yes") => Ok(Some(true)),
        Some("no") => Ok(Some(false)),
        Some(other) => Err(refuse(format!(
            "`--ui {other}` is not a UI call: pass `yes` or `no`"
        ))),
    }
}

/// The baseline gates for `--baseline-gate`, each stored once and each one of
/// `gates`, which holds the external gates too.
fn baseline_gates_for(id: &str, named: &[String], gates: &[String]) -> Result<Vec<String>> {
    for gate in named {
        if !gates.contains(gate) {
            return Err(refuse(format!(
                "`--baseline-gate {gate}` names no gate of milestone `{id}`: a baseline gate must \
                 also be a `--gate` or `--external-gate`"
            )));
        }
    }
    Ok(distinct(named.iter().cloned()))
}

/// One `--baseline-proof`, parsed but not yet checked against the store.
#[derive(Debug, Clone)]
struct ProofArg {
    raw: String,
    gate: String,
    verdict: String,
    task: Option<u32>,
}

/// Splits each `--baseline-proof` value at its first ` :: ` into the gate and
/// the verdict; a `null-control` verdict takes a third part, the task id.
fn parse_baseline_proofs(raw: &[String]) -> Result<Vec<ProofArg>> {
    raw.iter()
        .map(|value| {
            let Some((gate, rest)) = value.split_once(GATE_PROBE_SEPARATOR) else {
                return Err(refuse(format!(
                    "`--baseline-proof {value}` has no ` :: `: pass `<gate> :: <verdict>`"
                )));
            };
            if gate.trim().is_empty() {
                return Err(refuse(format!(
                    "`--baseline-proof {value}` needs a gate before ` :: `"
                )));
            }
            let (verdict, task) = match rest.split_once(GATE_PROBE_SEPARATOR) {
                Some((verdict, task)) => (verdict.trim(), Some(task.trim())),
                None => (rest.trim(), None),
            };
            let task = match (verdict, task) {
                (BASELINE_NULL_CONTROL, Some(task)) => Some(task.parse::<u32>().map_err(|_| {
                    refuse(format!(
                        "`--baseline-proof {value}` names task `{task}`, which is not a task id"
                    ))
                })?),
                (BASELINE_NULL_CONTROL, None) => {
                    return Err(refuse(format!(
                        "`--baseline-proof {value}` is a null-control proof and needs the task \
                         whose accept runs it: pass `<gate> :: null-control :: <task id>`"
                    )));
                }
                (BASELINE_PASS | BASELINE_FAIL, None) => None,
                (BASELINE_PASS | BASELINE_FAIL, Some(_)) => {
                    return Err(refuse(format!(
                        "`--baseline-proof {value}`: a `{verdict}` verdict takes no third part"
                    )));
                }
                _ => {
                    return Err(refuse(format!(
                        "`--baseline-proof {value}` has verdict `{verdict}`: expected one of \
                         {BASELINE_PASS}, {BASELINE_FAIL}, {BASELINE_NULL_CONTROL}"
                    )));
                }
            };
            Ok(ProofArg {
                raw: value.clone(),
                gate: gate.to_string(),
                verdict: verdict.to_string(),
                task,
            })
        })
        .collect()
}

/// Refuses a null-control proof whose task is no row of milestone `id`, or a
/// row whose spec holds no accept entry to run the gate's tool.
fn check_proof_tasks(store: &Store, id: &str, proofs: &[ProofArg]) -> Result<()> {
    for proof in proofs {
        let Some(task) = proof.task else {
            continue;
        };
        let Some(row) = store
            .items
            .iter()
            .find(|row| row.id == task && row.milestone == id)
        else {
            return Err(refuse(format!(
                "`--baseline-proof {}` names task {task}, which is no task of milestone `{id}`",
                proof.raw
            )));
        };
        let has_accept = store
            .specs
            .iter()
            .any(|spec| spec.r#ref == row.r#ref && !spec.accept.is_empty());
        if !has_accept {
            return Err(refuse(format!(
                "`--baseline-proof {}` names task {task}, which holds no accept entry to run the \
                 gate's tool on the base against itself",
                proof.raw
            )));
        }
    }
    Ok(())
}

fn baseline_proofs_json(proofs: &[BaselineProof]) -> String {
    let entries: Vec<JsonValue> = proofs
        .iter()
        .map(|entry| match entry.task {
            Some(task) => json!({ "gate": entry.gate, "verdict": entry.verdict, "task": task }),
            None => json!({ "gate": entry.gate, "verdict": entry.verdict }),
        })
        .collect();
    JsonValue::Array(entries).to_string()
}

fn ui_text(ui: Option<bool>) -> String {
    ui.map(|call| call.to_string()).unwrap_or_default()
}

fn gate_probes_json(probes: &[GateProbe]) -> String {
    let pairs: Vec<JsonValue> = probes
        .iter()
        .map(|entry| json!({ "gate": entry.gate, "probe": entry.probe }))
        .collect();
    JsonValue::Array(pairs).to_string()
}

/// Refuses a milestone id other than an ASCII letter or digit followed by ASCII
/// letters, digits and `-`, ending the message with `remedy`. The Workflow
/// scripts cannot call this crate and hold their own `MILESTONE_ID` pattern,
/// which must agree with this rule.
pub(super) fn check_milestone_id(id: &str, remedy: &str) -> Result<()> {
    let mut chars = id.chars();
    let well_formed = chars.next().is_some_and(|c| c.is_ascii_alphanumeric())
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '-');
    if well_formed {
        Ok(())
    } else {
        Err(refuse(format!(
            "milestone id `{id}` is refused: an id is an ASCII letter or digit followed by ASCII \
             letters, digits and `-`{remedy}"
        )))
    }
}

/// What a refusal says to do about an id the store already holds.
pub(super) const STORED_ID_REMEDY: &str = ". Drop the milestone with `plan milestone drop` and add \
                                           it again under another id";

/// The rule [`ui_name_well_formed`] checks, in words for a refusal.
pub(super) const UI_NAME_RULE: &str = "lowercase letters, digits and `-`, starting with a letter or \
                                       digit, at most 64 characters";

/// Whether `name` matches `^[a-z0-9][a-z0-9-]{0,63}$`, the form of a capture
/// state's name and a surface's id.
pub(super) fn ui_name_well_formed(name: &str) -> bool {
    let mut chars = name.chars();
    name.len() <= 64
        && chars
            .next()
            .is_some_and(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// `--ui-describe NAME :: TEXT` values as a name-to-text map, a later value for
/// a name replacing an earlier one. A name need not be a stored state or
/// control yet; `plan check` reports one that never becomes either.
pub(super) fn parse_ui_describe(raw: &[String]) -> Result<BTreeMap<String, String>> {
    let mut described = BTreeMap::new();
    for (name, text) in parse_gate_pairs("--ui-describe", "state or control", "description", raw)? {
        if text.contains(['\r', '\n']) {
            return Err(refuse(
                "`--ui-describe NAME :: ...` must be one line".to_string(),
            ));
        }
        let name = name.trim();
        if !ui_name_well_formed(name) {
            return Err(refuse(format!(
                "`--ui-describe {name} :: ...` does not name a state: {UI_NAME_RULE}"
            )));
        }
        described.insert(name.to_string(), text.trim().to_string());
    }
    Ok(described)
}

/// Refuses a capture-state name outside `^[a-z0-9][a-z0-9-]{0,63}$`, or one
/// given twice to `flag`.
fn check_ui_names(flag: &str, names: &[String]) -> Result<()> {
    for (index, name) in names.iter().enumerate() {
        if !ui_name_well_formed(name) {
            return Err(refuse(format!(
                "`{flag} {name}` is not a state name: {UI_NAME_RULE}"
            )));
        }
        if names[..index].contains(name) {
            return Err(refuse(format!("`{flag} {name}` is given twice")));
        }
    }
    Ok(())
}

/// `--serves` as criterion ids, each `S` and a number and each given once. A
/// blank value is the empty list, which clears a stored one.
fn parse_serves(raw: Option<&str>) -> Result<Option<Vec<String>>> {
    let Some(raw) = raw.map(str::trim) else {
        return Ok(None);
    };
    let mut ids: Vec<String> = Vec::new();
    if raw.is_empty() {
        return Ok(Some(ids));
    }
    for id in raw.split(',').map(str::trim) {
        let well_formed = id
            .strip_prefix('S')
            .is_some_and(|number| !number.is_empty() && number.chars().all(|c| c.is_ascii_digit()));
        if !well_formed {
            return Err(refuse(format!(
                "`--serves {raw}` names `{id}`, which is not a criterion id: pass `S` and a \
                 number, such as `S1,S3`"
            )));
        }
        if ids.iter().any(|kept| kept == id) {
            return Err(refuse(format!("`--serves {raw}` gives `{id}` twice")));
        }
        ids.push(id.to_string());
    }
    Ok(Some(ids))
}

/// Refuses a name that is both a state the visual pass judges and a control
/// the inspector must fail.
fn check_ui_disjoint(id: &str, states: &[String], controls: &[String]) -> Result<()> {
    match states.iter().find(|name| controls.contains(name)) {
        Some(name) => Err(refuse(format!(
            "`{name}` is both a ui state and a ui control of milestone `{id}`"
        ))),
        None => Ok(()),
    }
}

/// Refuses an `after` id that is not stored before `id` in `[[milestones]]`;
/// an id not yet stored counts as last.
fn check_after(store: &Store, id: &str, after: &[String]) -> Result<()> {
    let own = store
        .milestones
        .iter()
        .position(|entry| entry.id == id)
        .unwrap_or(store.milestones.len());
    for target in after {
        let earlier = store
            .milestones
            .iter()
            .position(|entry| &entry.id == target)
            .is_some_and(|index| index < own);
        if !earlier {
            return Err(refuse(format!(
                "`--after {target}` names no milestone stored before `{id}`"
            )));
        }
    }
    Ok(())
}

/// A drop is final: the row stays as its record, and nothing revives it.
pub(super) fn refuse_dropped(spec: &MilestoneSpec) -> Result<()> {
    if !spec.is_dropped() {
        return Ok(());
    }
    Err(refuse(format!(
        "milestone `{}` was dropped (\"{}\") and is not changed again: add a new milestone for \
         work that is wanted after all",
        spec.id, spec.drop_reason
    )))
}

/// Refuses capture states, controls or descriptions for a milestone holding
/// surfaces, whose own states say what is captured.
fn refuse_beside_surfaces(spec: &MilestoneSpec, patch: &MilestonePatch) -> Result<()> {
    let given = |list: &Option<Vec<String>>| list.as_ref().is_some_and(|names| !names.is_empty());
    if spec.surfaces.is_empty()
        || !(given(&patch.ui_states) || given(&patch.ui_controls) || !patch.ui_describe.is_empty())
    {
        return Ok(());
    }
    Err(refuse(format!(
        "milestone `{}` holds surfaces, so it takes no `--ui-state`, `--ui-control` or \
         `--ui-describe`: give each surface its states with `plan surface set`, or take the \
         surfaces out with `plan surface remove` first",
        spec.id
    )))
}

/// Where a milestone added `--before target` goes: the index of `target` in
/// `[[milestones]]`. Refuses a target that is not stored, or whose rows are all
/// done and committed, since a committed milestone has already run, and a
/// dropped one, which never will.
fn before_slot(store: &Store, target: &str) -> Result<usize> {
    let Some(at) = store.milestones.iter().position(|entry| entry.id == target) else {
        return Err(refuse(format!(
            "`--before {target}` names no stored milestone"
        )));
    };
    refuse_dropped(&store.milestones[at])?;
    if store.milestone_committed(target) {
        return Err(refuse(format!(
            "`--before {target}` names a milestone whose rows are all done and committed, so it \
             has already run"
        )));
    }
    Ok(at)
}

pub(super) fn add(args: PlanMilestoneAddArgs) -> Result<()> {
    let id = args.id.trim().to_string();
    check_milestone_id(&id, "")?;
    let (gates, external_gates) = gates_and_marks(&args.gate, &args.external_gate);
    let gate_probes = gate_probes_for(&id, &parse_gate_probes(&args.gate_probe)?, &gates, &[])?;
    let gate_reruns = gate_reruns_for(
        &id,
        &parse_gate_pairs("--gate-rerun", "gate", "template", &args.gate_rerun)?,
        &gates,
    )?;
    let gate_locks = gate_locks_for(
        &id,
        &parse_gate_pairs("--gate-lock", "gate", "path", &args.gate_lock)?,
        &gates,
    )?;
    let base_links = base_paths("--base-link", &args.base_link)?;
    let base_copies = base_paths("--base-copy", &args.base_copy)?;
    let base_overlays = base_paths("--base-overlay", &args.base_overlay)?;
    let base_cleanup = base_cleanup_value(args.base_cleanup.as_deref()).unwrap_or_default();
    check_links_untracked(&base_links)?;
    let baseline_gates = baseline_gates_for(&id, &args.baseline_gate, &gates)?;
    let ui = parse_ui(args.ui.as_deref())?;
    check_ui_names("--ui-state", &args.ui_state)?;
    check_ui_names("--ui-control", &args.ui_control)?;
    check_ui_disjoint(&id, &args.ui_state, &args.ui_control)?;
    let ui_describe = parse_ui_describe(&args.ui_describe)?;
    let serves = parse_serves(args.serves.as_deref())?.unwrap_or_default();
    let support = trimmed(args.support.as_deref()).to_string();
    let reason = trimmed(args.reason.as_deref()).to_string();
    if args.defer && reason.is_empty() {
        return Err(refuse("`--defer` needs `--reason <text>`".to_string()));
    }
    let before = args.before.as_deref().map(str::trim).map(str::to_string);
    if before.as_deref() == Some(id.as_str()) {
        return Err(refuse(format!(
            "`--before {id}` names the milestone being added"
        )));
    }
    store::require_plan_store(&store::resolve(&args.target.slug)?)?;
    let path = resolve_store_path(Some(&args.target.slug), None)?;
    mutate_store(&path, &args.integrity, |store: &mut Store| {
        if store.audit && reason.is_empty() {
            return Err(refuse(
                "this store is audited: pass --reason <text> to add a milestone".to_string(),
            ));
        }
        if store.milestone(&id).is_some() {
            return Err(refuse(format!("milestone `{id}` already exists")));
        }
        let slot = match before.as_deref() {
            Some(target) => Some(before_slot(store, target)?),
            None => None,
        };
        let spec = MilestoneSpec {
            id: id.clone(),
            rationale: args.goal.clone(),
            gates: gates.clone(),
            elaboration: match args.defer {
                true => ELABORATION_DEFERRED.to_string(),
                false => ELABORATION_UPFRONT.to_string(),
            },
            defer_reason: match args.defer {
                true => reason.clone(),
                false => String::new(),
            },
            gate_probes: gate_probes.clone(),
            after: args.after.clone(),
            ui_states: args.ui_state.clone(),
            ui_controls: args.ui_control.clone(),
            ui_describe: ui_describe.clone(),
            external_gates: external_gates.clone(),
            baseline_gates: baseline_gates.clone(),
            baseline_proofs: Vec::new(),
            ui,
            gate_reruns: gate_reruns.clone(),
            gate_locks: gate_locks.clone(),
            base_links: base_links.clone(),
            base_copies: base_copies.clone(),
            base_overlays: base_overlays.clone(),
            base_cleanup: base_cleanup.clone(),
            serves: serves.clone(),
            support: support.clone(),
            drop_reason: String::new(),
            dropped_rows: Vec::new(),
            dropped_files: Vec::new(),
            surfaces: Vec::new(),
        };
        match slot {
            Some(at) => store.milestones.insert(at, spec),
            None => store.milestones.push(spec),
        }
        check_after(store, &id, &args.after)?;
        if store.audit {
            store.changes.push(change(
                &id,
                "*",
                String::new(),
                args.goal.clone(),
                DEFAULT_ACTOR,
                &reason,
            )?);
        }
        if let Some(target) = before.as_deref() {
            let mut after = store
                .milestone(target)
                .map(|entry| entry.after.clone())
                .unwrap_or_default();
            if !after.contains(&id) {
                after.push(id.clone());
            }
            let patch = MilestonePatch {
                after: Some(after),
                ..MilestonePatch::default()
            };
            patch_milestone(store, target, &patch, DEFAULT_ACTOR, &reason)?;
        }
        Ok(())
    })?;
    print_json_compact(&json!({ "ok": true, "id": id }))
}

pub(super) fn update(args: PlanMilestoneUpdateArgs) -> Result<()> {
    let id = args.id.trim().to_string();
    if args.goal.is_none()
        && args.gate.is_empty()
        && args.external_gate.is_empty()
        && !args.clear_gate
        && args.gate_probe.is_empty()
        && args.gate_rerun.is_empty()
        && args.gate_lock.is_empty()
        && args.base_link.is_empty()
        && args.base_copy.is_empty()
        && args.base_overlay.is_empty()
        && args.base_cleanup.is_none()
        && args.baseline_gate.is_empty()
        && args.baseline_proof.is_empty()
        && args.ui.is_none()
        && args.ui_state.is_empty()
        && args.ui_control.is_empty()
        && args.ui_describe.is_empty()
        && !args.clear_ui
        && args.after.is_empty()
        && !args.clear_after
        && args.serves.is_none()
        && args.support.is_none()
        && !args.defer
        && !args.elaborated
    {
        return Err(refuse(
            "nothing to update: pass `--goal`, `--gate`, `--external-gate`, `--clear-gate`, \
             `--gate-probe`, `--gate-rerun`, `--gate-lock`, `--base-link`, `--base-copy`, \
             `--base-overlay`, `--base-cleanup`, `--baseline-gate`, `--baseline-proof`, `--ui`, \
             `--ui-state`, `--ui-control`, `--ui-describe`, `--clear-ui`, `--after`, \
             `--clear-after`, \
             `--serves`, `--support`, `--defer` or `--elaborated`"
                .to_string(),
        ));
    }
    let serves = parse_serves(args.serves.as_deref())?;
    let ui = parse_ui(args.ui.as_deref())?;
    let baseline_proofs = parse_baseline_proofs(&args.baseline_proof)?;
    if args.clear_ui
        && (!args.ui_state.is_empty()
            || !args.ui_control.is_empty()
            || !args.ui_describe.is_empty())
    {
        return Err(refuse(
            "`--clear-ui` and `--ui-state`, `--ui-control` or `--ui-describe` set the ui lists \
             two different ways"
                .to_string(),
        ));
    }
    check_ui_names("--ui-state", &args.ui_state)?;
    check_ui_names("--ui-control", &args.ui_control)?;
    let ui_describe = parse_ui_describe(&args.ui_describe)?;
    if args.clear_after && !args.after.is_empty() {
        return Err(refuse(
            "`--clear-after` and `--after` set the after list two different ways".to_string(),
        ));
    }
    let gate_probes = parse_gate_probes(&args.gate_probe)?;
    let gate_reruns = parse_gate_pairs("--gate-rerun", "gate", "template", &args.gate_rerun)?;
    let gate_locks = parse_gate_pairs("--gate-lock", "gate", "path", &args.gate_lock)?;
    let base_links = base_paths("--base-link", &args.base_link)?;
    let base_copies = base_paths("--base-copy", &args.base_copy)?;
    let base_overlays = base_paths("--base-overlay", &args.base_overlay)?;
    check_links_untracked(&base_links)?;
    if args.clear_gate && !args.gate.is_empty() {
        return Err(refuse(
            "`--clear-gate` and `--gate` set the gate list two different ways".to_string(),
        ));
    }
    if args.clear_gate && !args.external_gate.is_empty() {
        return Err(refuse(
            "`--clear-gate` and `--external-gate` set the gate list two different ways".to_string(),
        ));
    }
    let gates_given = !args.gate.is_empty() || !args.external_gate.is_empty() || args.clear_gate;
    let lone_gate_flag = match (args.gate.is_empty(), args.external_gate.is_empty()) {
        (false, true) => Some(LoneGateFlag::Gate),
        (true, false) => Some(LoneGateFlag::External),
        _ => None,
    };
    let (gates, external_gates) = gates_and_marks(&args.gate, &args.external_gate);
    if args.defer && args.elaborated {
        return Err(refuse(
            "`--defer` and `--elaborated` move the milestone in opposite directions".to_string(),
        ));
    }
    let reason = trimmed(args.reason.as_deref()).to_string();
    if args.defer && reason.is_empty() {
        return Err(refuse("`--defer` needs `--reason <text>`".to_string()));
    }
    if args.elaborated && reason.is_empty() {
        return Err(refuse("`--elaborated` needs `--reason <text>`".to_string()));
    }
    store::require_plan_store(&store::resolve(&args.target.slug)?)?;
    let path = resolve_store_path(Some(&args.target.slug), None)?;
    let patch = MilestonePatch {
        goal: args.goal.clone(),
        gates: gates_given.then_some(gates),
        external_gates: gates_given.then_some(external_gates),
        lone_gate_flag,
        gate_probes: (!gate_probes.is_empty()).then_some(gate_probes),
        gate_reruns: (!gate_reruns.is_empty()).then_some(gate_reruns),
        gate_locks: (!gate_locks.is_empty()).then_some(gate_locks),
        base_links: (!base_links.is_empty()).then_some(base_links),
        base_copies: (!base_copies.is_empty()).then_some(base_copies),
        base_overlays: (!base_overlays.is_empty()).then_some(base_overlays),
        base_cleanup: base_cleanup_value(args.base_cleanup.as_deref()),
        baseline_gates: (!args.baseline_gate.is_empty()).then(|| args.baseline_gate.clone()),
        baseline_proofs,
        ui,
        ui_states: (!args.ui_state.is_empty() || args.clear_ui).then(|| args.ui_state.clone()),
        ui_controls: (!args.ui_control.is_empty() || args.clear_ui)
            .then(|| args.ui_control.clone()),
        ui_describe,
        clear_ui_describe: args.clear_ui,
        after: (!args.after.is_empty() || args.clear_after).then(|| args.after.clone()),
        serves,
        support: args.support.as_deref().map(|text| text.trim().to_string()),
        elaboration: match (args.defer, args.elaborated) {
            (true, _) => Some(ELABORATION_DEFERRED.to_string()),
            (_, true) => Some(ELABORATION_ELABORATED.to_string()),
            _ => None,
        },
        defer_reason: args.defer.then(|| reason.clone()),
    };
    mutate_store(&path, &args.integrity, |store: &mut Store| {
        patch_milestone(store, &id, &patch, DEFAULT_ACTOR, &reason)
    })?;
    print_json_compact(&json!({ "ok": true, "id": id }))
}

/// The one of `--gate` and `--external-gate` an update passed without the
/// other.
#[derive(Clone, Copy, PartialEq, Eq)]
enum LoneGateFlag {
    Gate,
    External,
}

/// Refuses a lone `--gate` that would drop a stored external gate, or a lone
/// `--external-gate` that would drop a stored plain gate, since either flag
/// replaces the whole gate list.
fn check_lone_gate_flag(
    id: &str,
    spec: &MilestoneSpec,
    flag: LoneGateFlag,
    gates: &[String],
) -> Result<()> {
    let dropped: Vec<&str> = spec
        .gates
        .iter()
        .filter(|gate| spec.external_gates.contains(gate) == (flag == LoneGateFlag::Gate))
        .filter(|gate| !gates.contains(gate))
        .map(String::as_str)
        .collect();
    if dropped.is_empty() {
        return Ok(());
    }
    let (given, other, kind) = match flag {
        LoneGateFlag::Gate => ("--gate", "--external-gate", "external"),
        LoneGateFlag::External => ("--external-gate", "--gate", "plain"),
    };
    let repeat: Vec<String> = dropped
        .iter()
        .map(|gate| format!("`{other} '{gate}'`"))
        .collect();
    Err(refuse(format!(
        "`{given}` without `{other}` replaces the whole gate list and would drop the {kind} \
         gate(s) of milestone `{id}`: repeat {}, or pass `--clear-gate` first to drop them",
        repeat.join(", ")
    )))
}

/// The fields one milestone write sets; `None` leaves a field as it is.
#[derive(Default)]
struct MilestonePatch {
    goal: Option<String>,
    gates: Option<Vec<String>>,
    /// The external marks replacing the whole mark list. `None` with `gates`
    /// set keeps only the marks whose command is still a gate.
    external_gates: Option<Vec<String>>,
    /// Set when the gate list came from one of `--gate` and `--external-gate`
    /// alone: a stored gate of the other kind it would drop refuses the patch.
    lone_gate_flag: Option<LoneGateFlag>,
    /// `(gate, probe)` pairs replacing the whole probe list, each checked
    /// against the gates the patch leaves.
    gate_probes: Option<Vec<(String, String)>>,
    /// `(gate, template)` and `(gate, path)` pairs replacing each whole list,
    /// checked like the probes.
    gate_reruns: Option<Vec<(String, String)>>,
    gate_locks: Option<Vec<(String, String)>>,
    base_links: Option<Vec<String>>,
    base_copies: Option<Vec<String>>,
    base_overlays: Option<Vec<String>>,
    /// `Some("")` clears the stored command.
    base_cleanup: Option<String>,
    /// The baseline gates replacing the whole list, each checked against the
    /// gates the patch leaves. `None` with `gates` set keeps only the baseline
    /// gates still a gate.
    baseline_gates: Option<Vec<String>>,
    /// Proofs upserted by gate, each naming a baseline gate the patch leaves.
    baseline_proofs: Vec<ProofArg>,
    ui: Option<bool>,
    ui_states: Option<Vec<String>>,
    ui_controls: Option<Vec<String>>,
    /// Descriptions upserted by name; the names not given keep theirs.
    ui_describe: BTreeMap<String, String>,
    /// Empties every stored description before `ui_describe` is applied.
    clear_ui_describe: bool,
    after: Option<Vec<String>>,
    /// `Some` of an empty list or text clears the stored one.
    serves: Option<Vec<String>>,
    support: Option<String>,
    elaboration: Option<String>,
    defer_reason: Option<String>,
}

pub(super) fn milestone_index(store: &Store, id: &str) -> Result<usize> {
    store
        .milestones
        .iter()
        .position(|spec| spec.id == id)
        .ok_or_else(|| {
            tagged_err(
                ErrorKind::NotFound,
                None,
                format!("no milestone `{id}` in the store"),
            )
        })
}

/// Writes `patch` to milestone `id` and audits each field that changed under
/// `actor`. Only a deferred milestone can become `elaborated`, and a milestone left
/// deferred by the patch needs a `defer_reason`.
fn patch_milestone(
    store: &mut Store,
    id: &str,
    patch: &MilestonePatch,
    actor: &str,
    reason: &str,
) -> Result<()> {
    if store.audit && reason.is_empty() {
        return Err(refuse(
            "this store is audited: pass --reason <text> to update a milestone".to_string(),
        ));
    }
    let index = milestone_index(store, id)?;
    refuse_dropped(&store.milestones[index])?;
    refuse_beside_surfaces(&store.milestones[index], patch)?;
    if let Some(after) = &patch.after {
        check_after(store, id, after)?;
    }
    check_proof_tasks(store, id, &patch.baseline_proofs)?;
    let spec = &mut store.milestones[index];
    let mut changes: Vec<(&str, String, String)> = Vec::new();
    if let Some(goal) = &patch.goal {
        let old = std::mem::replace(&mut spec.rationale, goal.clone());
        changes.push(("goal", old, goal.clone()));
    }
    if let (Some(flag), Some(gates)) = (patch.lone_gate_flag, &patch.gates) {
        check_lone_gate_flag(id, spec, flag, gates)?;
    }
    if let Some(gates) = &patch.gates {
        let old = std::mem::replace(&mut spec.gates, gates.clone());
        changes.push(("gates", json!(old).to_string(), json!(gates).to_string()));
    }
    let marks = match (&patch.external_gates, &patch.gates) {
        (Some(marks), _) => Some(marks.clone()),
        (None, Some(_)) => Some(
            spec.external_gates
                .iter()
                .filter(|mark| spec.gates.contains(mark))
                .cloned()
                .collect(),
        ),
        (None, None) => None,
    };
    if let Some(marks) = marks {
        let old = std::mem::replace(&mut spec.external_gates, marks);
        changes.push((
            "external_gates",
            json!(old).to_string(),
            json!(spec.external_gates).to_string(),
        ));
    }
    if let Some(pairs) = &patch.gate_probes {
        let probes = gate_probes_for(id, pairs, &spec.gates, &spec.gate_probes)?;
        let old = std::mem::replace(&mut spec.gate_probes, probes);
        changes.push((
            "gate_probes",
            gate_probes_json(&old),
            gate_probes_json(&spec.gate_probes),
        ));
    } else if patch.gates.is_some()
        && spec
            .gate_probes
            .iter()
            .any(|p| !spec.gates.contains(&p.gate))
    {
        let kept: Vec<GateProbe> = spec
            .gate_probes
            .iter()
            .filter(|p| spec.gates.contains(&p.gate))
            .cloned()
            .collect();
        let old = std::mem::replace(&mut spec.gate_probes, kept);
        changes.push((
            "gate_probes",
            gate_probes_json(&old),
            gate_probes_json(&spec.gate_probes),
        ));
    }
    if let Some(pairs) = &patch.gate_reruns {
        let reruns = gate_reruns_for(id, pairs, &spec.gates)?;
        let old = std::mem::replace(&mut spec.gate_reruns, reruns);
        changes.push((
            "gate_reruns",
            gate_reruns_json(&old),
            gate_reruns_json(&spec.gate_reruns),
        ));
    } else if patch.gates.is_some()
        && spec
            .gate_reruns
            .iter()
            .any(|r| !spec.gates.contains(&r.gate))
    {
        let kept: Vec<GateRerun> = spec
            .gate_reruns
            .iter()
            .filter(|r| spec.gates.contains(&r.gate))
            .cloned()
            .collect();
        let old = std::mem::replace(&mut spec.gate_reruns, kept);
        changes.push((
            "gate_reruns",
            gate_reruns_json(&old),
            gate_reruns_json(&spec.gate_reruns),
        ));
    }
    if let Some(pairs) = &patch.gate_locks {
        let locks = gate_locks_for(id, pairs, &spec.gates)?;
        let old = std::mem::replace(&mut spec.gate_locks, locks);
        changes.push((
            "gate_locks",
            gate_locks_json(&old),
            gate_locks_json(&spec.gate_locks),
        ));
    } else if patch.gates.is_some()
        && spec
            .gate_locks
            .iter()
            .any(|l| !spec.gates.contains(&l.gate))
    {
        let kept: Vec<GateLock> = spec
            .gate_locks
            .iter()
            .filter(|l| spec.gates.contains(&l.gate))
            .cloned()
            .collect();
        let old = std::mem::replace(&mut spec.gate_locks, kept);
        changes.push((
            "gate_locks",
            gate_locks_json(&old),
            gate_locks_json(&spec.gate_locks),
        ));
    }
    if let Some(links) = &patch.base_links {
        let old = std::mem::replace(&mut spec.base_links, links.clone());
        changes.push((
            "base_links",
            json!(old).to_string(),
            json!(links).to_string(),
        ));
    }
    if let Some(copies) = &patch.base_copies {
        let old = std::mem::replace(&mut spec.base_copies, copies.clone());
        changes.push((
            "base_copies",
            json!(old).to_string(),
            json!(copies).to_string(),
        ));
    }
    if let Some(overlays) = &patch.base_overlays {
        let old = std::mem::replace(&mut spec.base_overlays, overlays.clone());
        changes.push((
            "base_overlays",
            json!(old).to_string(),
            json!(overlays).to_string(),
        ));
    }
    if let Some(cleanup) = &patch.base_cleanup {
        let old = std::mem::replace(&mut spec.base_cleanup, cleanup.clone());
        changes.push(("base_cleanup", old, cleanup.clone()));
    }
    let baseline = match (&patch.baseline_gates, &patch.gates) {
        (Some(named), _) => Some(baseline_gates_for(id, named, &spec.gates)?),
        (None, Some(_)) => Some(
            spec.baseline_gates
                .iter()
                .filter(|gate| spec.gates.contains(gate))
                .cloned()
                .collect(),
        ),
        (None, None) => None,
    };
    if let Some(baseline) = baseline {
        let old = std::mem::replace(&mut spec.baseline_gates, baseline);
        changes.push((
            "baseline_gates",
            json!(old).to_string(),
            json!(spec.baseline_gates).to_string(),
        ));
    }
    let old_proofs = baseline_proofs_json(&spec.baseline_proofs);
    let gates_left = spec.baseline_gates.clone();
    spec.baseline_proofs
        .retain(|proof| gates_left.contains(&proof.gate));
    if !patch.baseline_proofs.is_empty() {
        let at = crate::time::now_toml_datetime()?;
        for proof in &patch.baseline_proofs {
            if !spec.baseline_gates.contains(&proof.gate) {
                return Err(refuse(format!(
                    "`--baseline-proof {}` names `{}`, which is no baseline gate of milestone \
                     `{id}`",
                    proof.raw, proof.gate
                )));
            }
            let entry = BaselineProof {
                gate: proof.gate.clone(),
                verdict: proof.verdict.clone(),
                at: Some(at),
                task: proof.task,
            };
            match spec
                .baseline_proofs
                .iter()
                .position(|stored| stored.gate == proof.gate)
            {
                Some(slot) => spec.baseline_proofs[slot] = entry,
                None => spec.baseline_proofs.push(entry),
            }
        }
    }
    changes.push((
        "baseline_proofs",
        old_proofs,
        baseline_proofs_json(&spec.baseline_proofs),
    ));
    if let Some(ui) = patch.ui {
        let old = spec.ui.replace(ui);
        changes.push(("ui", ui_text(old), ui_text(spec.ui)));
    }
    if patch.ui_states.is_some() || patch.ui_controls.is_some() {
        check_ui_disjoint(
            id,
            patch.ui_states.as_deref().unwrap_or(&spec.ui_states),
            patch.ui_controls.as_deref().unwrap_or(&spec.ui_controls),
        )?;
    }
    if let Some(states) = &patch.ui_states {
        let old = std::mem::replace(&mut spec.ui_states, states.clone());
        changes.push((
            "ui_states",
            json!(old).to_string(),
            json!(states).to_string(),
        ));
    }
    if let Some(controls) = &patch.ui_controls {
        let old = std::mem::replace(&mut spec.ui_controls, controls.clone());
        changes.push((
            "ui_controls",
            json!(old).to_string(),
            json!(controls).to_string(),
        ));
    }
    let lists_replaced = patch.ui_states.is_some() || patch.ui_controls.is_some();
    if patch.clear_ui_describe || !patch.ui_describe.is_empty() || lists_replaced {
        let mut described = match patch.clear_ui_describe {
            true => BTreeMap::new(),
            false => spec.ui_describe.clone(),
        };
        if lists_replaced {
            // A replaced list drops the descriptions of the names it no longer
            // holds; the `--ui-describe` values of this call are applied after.
            described
                .retain(|name, _| spec.ui_states.contains(name) || spec.ui_controls.contains(name));
        }
        described.extend(patch.ui_describe.clone());
        let old = std::mem::replace(&mut spec.ui_describe, described);
        changes.push((
            "ui_describe",
            json!(old).to_string(),
            json!(spec.ui_describe).to_string(),
        ));
    }
    if let Some(after) = &patch.after {
        let old = std::mem::replace(&mut spec.after, after.clone());
        changes.push(("after", json!(old).to_string(), json!(after).to_string()));
    }
    if let Some(serves) = &patch.serves {
        let old = std::mem::replace(&mut spec.serves, serves.clone());
        changes.push(("serves", json!(old).to_string(), json!(serves).to_string()));
    }
    if let Some(support) = &patch.support {
        let old = std::mem::replace(&mut spec.support, support.clone());
        changes.push(("support", old, support.clone()));
    }
    if let Some(elaboration) = &patch.elaboration {
        if !ELABORATIONS.contains(&elaboration.as_str()) {
            return Err(refuse(format!(
                "unknown elaboration `{elaboration}` — expected one of {}",
                ELABORATIONS.join(", ")
            )));
        }
        if elaboration == ELABORATION_ELABORATED && !spec.is_deferred() {
            return Err(refuse(format!(
                "milestone `{id}` is `{}`, and only a deferred milestone can be elaborated",
                spec.elaboration
            )));
        }
        let old = std::mem::replace(&mut spec.elaboration, elaboration.clone());
        changes.push((ELABORATION_FIELD, old, elaboration.clone()));
    }
    if let Some(defer_reason) = &patch.defer_reason {
        let old = std::mem::replace(&mut spec.defer_reason, defer_reason.clone());
        changes.push(("defer_reason", old, defer_reason.clone()));
    }
    if (patch.elaboration.is_some() || patch.defer_reason.is_some())
        && spec.is_deferred()
        && spec.defer_reason.trim().is_empty()
    {
        return Err(refuse(format!(
            "milestone `{id}` is deferred and needs a `defer_reason`"
        )));
    }
    if store.audit {
        for (field, old, new) in changes.into_iter().filter(|(_, old, new)| old != new) {
            store
                .changes
                .push(change(id, field, old, new, actor, reason)?);
        }
    }
    Ok(())
}

const ELABORATIONS: [&str; 3] = [
    ELABORATION_UPFRONT,
    ELABORATION_DEFERRED,
    ELABORATION_ELABORATED,
];

const SURFACES: &str = "surfaces";

/// The milestone fields a review targets and the plan digest covers. `goal` is
/// the milestone row's `rationale`; the rest are its fields of the same name.
/// A review edit reaches every one but `surfaces`.
pub(super) const REVIEW_FIELDS: [&str; 5] =
    ["goal", "gates", "elaboration", "defer_reason", SURFACES];

/// One compare-and-set edit to a milestone field. `expect` is required and
/// `new` is the field's whole value: a string, or an array of strings for
/// `gates`.
pub(crate) struct MilestoneEdit<'a> {
    pub(crate) id: &'a str,
    pub(crate) field: &'a str,
    pub(crate) expect: Option<&'a JsonValue>,
    pub(crate) new: &'a JsonValue,
    pub(crate) actor: &'a str,
    pub(crate) reason: &'a str,
}

/// Applies `edit` to the flow's task store, re-reading the field and checking
/// `expect` inside the store lock, through the write `plan milestone update`
/// makes. Only `Applied` writes; a refusal is an error and writes nothing.
pub(crate) fn apply_review_edit(
    slug: &str,
    integrity: &WriteIntegrityArgs,
    edit: &MilestoneEdit<'_>,
) -> Result<ReviewEditOutcome> {
    store::require_plan_store(&store::resolve(slug)?)?;
    let path = resolve_store_path(Some(slug), None)?;
    let integrity = WriteIntegrityArgs {
        no_create: true,
        ..integrity.clone()
    };
    unwritten_outcome(mutate_store(&path, &integrity, |store: &mut Store| {
        written_only(milestone_edit(store, edit)?)
    }))
}

/// What `apply_review_edit` would return against the store as it stands,
/// writing nothing.
pub(crate) fn validate_review_edit(
    slug: &str,
    integrity: &WriteIntegrityArgs,
    edit: &MilestoneEdit<'_>,
) -> Result<ReviewEditOutcome> {
    store::require_plan_store(&store::resolve(slug)?)?;
    let path = resolve_store_path(Some(slug), None)?;
    let mut store = load_store(&path, &strict_read(integrity))?;
    milestone_edit(&mut store, edit)
}

fn milestone_edit(store: &mut Store, edit: &MilestoneEdit<'_>) -> Result<ReviewEditOutcome> {
    let id = edit.id;
    let refuse_edit =
        |message: &str| refuse(format!("milestone `{id}` `{}`: {message}", edit.field));
    if !REVIEW_FIELDS.contains(&edit.field) {
        return Err(refuse_edit(&format!(
            "a review edit targets one of {}",
            REVIEW_FIELDS.join(", ")
        )));
    }
    if edit.field == SURFACES {
        return Err(refuse_edit(
            "a review edit cannot rewrite a surface, whose must-haves are the user's: change it \
             with `plan surface set`",
        ));
    }
    let Some(expect) = edit.expect else {
        return Err(refuse_edit("the edit needs `expect`"));
    };
    let mut patch = MilestonePatch::default();
    match edit.field {
        "gates" => {
            let gates = edit
                .new
                .as_array()
                .and_then(|entries| {
                    entries
                        .iter()
                        .map(|entry| entry.as_str().map(str::to_string))
                        .collect::<Option<Vec<_>>>()
                })
                .ok_or_else(|| refuse_edit("`new` must be an array of strings"))?;
            patch.gates = Some(gates);
        }
        field => {
            let text = edit
                .new
                .as_str()
                .ok_or_else(|| refuse_edit("`new` must be a string"))?
                .to_string();
            match field {
                "goal" => patch.goal = Some(text),
                "elaboration" => patch.elaboration = Some(text),
                _ => patch.defer_reason = Some(text),
            }
        }
    }
    let current = milestone_value(store, id, edit.field).ok_or_else(|| {
        tagged_err(
            ErrorKind::NotFound,
            None,
            format!("no milestone `{id}` in the store"),
        )
    })?;
    if &current == edit.new {
        return Ok(ReviewEditOutcome::Already);
    }
    if expect != &current {
        return Ok(ReviewEditOutcome::Stale { found: current });
    }
    patch_milestone(store, id, &patch, edit.actor, edit.reason)?;
    Ok(ReviewEditOutcome::Applied)
}

/// The field as a review reads it. A milestone with no surface has no
/// `surfaces` value, so the plan digest gains no key for it.
pub(super) fn milestone_value(store: &Store, id: &str, field: &str) -> Option<JsonValue> {
    let spec = store.milestone(id)?;
    Some(match field {
        "goal" => json!(spec.rationale),
        "gates" => json!(spec.gates),
        "elaboration" => json!(spec.elaboration),
        "defer_reason" => json!(spec.defer_reason),
        SURFACES if !spec.surfaces.is_empty() => surfaces_json(&spec.surfaces),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seeded() -> Store {
        let mut store = Store {
            audit: true,
            ..Store::default()
        };
        store.milestones.push(MilestoneSpec::new("A", "old goal"));
        store
    }

    fn edit<'a>(
        field: &'a str,
        expect: Option<&'a JsonValue>,
        new: &'a JsonValue,
    ) -> MilestoneEdit<'a> {
        MilestoneEdit {
            id: "A",
            field,
            expect,
            new,
            actor: "review",
            reason: "review r1 F2",
        }
    }

    #[test]
    fn a_ui_description_update_replaces_only_its_name_and_clear_ui_empties_them() {
        let mut store = seeded();
        let describe = |raw: &[&str]| {
            parse_ui_describe(&raw.iter().map(|s| s.to_string()).collect::<Vec<_>>())
                .expect("parses")
        };
        let patch = MilestonePatch {
            ui_describe: describe(&["empty :: no items", "full :: ten items"]),
            ..MilestonePatch::default()
        };
        patch_milestone(&mut store, "A", &patch, DEFAULT_ACTOR, "describe").expect("writes");
        let patch = MilestonePatch {
            ui_describe: describe(&["full :: twenty items"]),
            ..MilestonePatch::default()
        };
        patch_milestone(&mut store, "A", &patch, DEFAULT_ACTOR, "redescribe").expect("writes");
        assert_eq!(
            store.milestones[0].ui_describe,
            describe(&["empty :: no items", "full :: twenty items"])
        );
        assert_eq!(
            store.changes.last().map(|c| c.field.as_str()),
            Some("ui_describe")
        );
        let patch = MilestonePatch {
            clear_ui_describe: true,
            ..MilestonePatch::default()
        };
        patch_milestone(&mut store, "A", &patch, DEFAULT_ACTOR, "clear").expect("writes");
        assert!(store.milestones[0].ui_describe.is_empty());
        assert!(parse_ui_describe(&["Bad Name :: text".to_string()]).is_err());
        assert!(parse_ui_describe(&["no-text :: ".to_string()]).is_err());
        assert!(parse_ui_describe(&["empty :: list view\nroute /x".to_string()]).is_err());
    }

    #[test]
    fn replacing_a_ui_list_prunes_the_descriptions_of_names_it_drops() {
        let mut store = seeded();
        let describe = |raw: &[&str]| {
            parse_ui_describe(&raw.iter().map(|s| s.to_string()).collect::<Vec<_>>())
                .expect("parses")
        };
        let names = |raw: &[&str]| Some(raw.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        let patch = MilestonePatch {
            ui_states: names(&["empty", "full"]),
            ui_controls: names(&["clipped"]),
            ui_describe: describe(&["empty :: no items", "full :: ten items", "clipped :: cut"]),
            ..MilestonePatch::default()
        };
        patch_milestone(&mut store, "A", &patch, DEFAULT_ACTOR, "seed").expect("writes");
        let patch = MilestonePatch {
            ui_states: names(&["full", "loading"]),
            ui_describe: describe(&["loading :: spinner", "stray :: kept as given"]),
            ..MilestonePatch::default()
        };
        patch_milestone(&mut store, "A", &patch, DEFAULT_ACTOR, "rename").expect("writes");
        assert_eq!(
            store.milestones[0].ui_describe,
            describe(&[
                "clipped :: cut",
                "full :: ten items",
                "loading :: spinner",
                "stray :: kept as given",
            ])
        );
        let patch = MilestonePatch {
            ui_controls: names(&[]),
            ..MilestonePatch::default()
        };
        patch_milestone(&mut store, "A", &patch, DEFAULT_ACTOR, "drop").expect("writes");
        assert_eq!(
            store.milestones[0].ui_describe,
            describe(&["full :: ten items", "loading :: spinner"])
        );
        assert!(
            store
                .changes
                .iter()
                .rev()
                .take_while(|c| c.reason == "drop")
                .any(|c| c.field == "ui_describe")
        );
    }

    #[test]
    fn a_milestone_edit_sets_audits_then_reports_already_and_stale() {
        let mut store = seeded();
        let (old, new) = (json!([]), json!(["cargo test"]));
        assert_eq!(
            milestone_edit(&mut store, &edit("gates", Some(&old), &new)).expect("applies"),
            ReviewEditOutcome::Applied
        );
        assert_eq!(store.milestones[0].gates, vec!["cargo test".to_string()]);
        let audit = store.changes.last().expect("an audit row");
        assert_eq!(
            (
                audit.r#ref.as_str(),
                audit.field.as_str(),
                audit.actor.as_str()
            ),
            ("milestone:A", "gates", "review")
        );
        assert_eq!(
            milestone_edit(&mut store, &edit("gates", Some(&old), &new)).expect("no error"),
            ReviewEditOutcome::Already
        );
        let (stale_expect, goal) = (json!("not the goal"), json!("new goal"));
        assert_eq!(
            milestone_edit(&mut store, &edit("goal", Some(&stale_expect), &goal))
                .expect("no error"),
            ReviewEditOutcome::Stale {
                found: json!("old goal")
            }
        );
        assert_eq!(store.changes.len(), 1);
    }

    #[test]
    fn a_milestone_edit_refuses_what_the_update_path_refuses() {
        let mut store = seeded();
        let upfront = json!("upfront");
        let values = [
            json!("elaborated"),
            json!("deferred"),
            json!("later"),
            json!("cargo test"),
            json!("new goal"),
            json!("B"),
        ];
        let cases = [
            edit("elaboration", Some(&upfront), &values[0]),
            edit("elaboration", Some(&upfront), &values[1]),
            edit("elaboration", Some(&upfront), &values[2]),
            edit("gates", Some(&upfront), &values[3]),
            edit("goal", None, &values[4]),
            edit("id", Some(&upfront), &values[5]),
            edit("surfaces", Some(&upfront), &values[5]),
        ];
        for case in &cases {
            assert!(
                milestone_edit(&mut store.clone(), case).is_err(),
                "{} {} should be refused",
                case.field,
                case.new
            );
        }
        store.milestones.clear();
        let (goal, new) = (json!("old goal"), json!("x"));
        assert!(milestone_edit(&mut store, &edit("goal", Some(&goal), &new)).is_err());
    }
}
