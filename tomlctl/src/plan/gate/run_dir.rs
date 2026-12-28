//! The run directory `gate run-list` executes: `list.toml` and one `<id>.sh`
//! per command, plus `<id>.fix.sh` for an entry carrying a fix. A script is
//! the only place a stored check becomes something executable; the stored
//! command is written to `list.toml` unchanged, and only its script carries
//! the report and run-everything arguments the runner module gives it.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Component, Path, PathBuf};

use anyhow::{Context, Result};
use serde_json::Value as JsonValue;

use crate::errors::refusal as refuse;
pub(in crate::plan) use crate::gate::run_dir::ListHeader;
pub(in crate::plan) use crate::gate::run_dir::{CLEANUP_TIER as TIER_CLEANUP, DEFAULT_TIMEOUT_S};
use crate::gate::run_dir::{InnerReport, List, ListEntry, Report, write_list};
use crate::gate::runner::{
    Recognised, ReportFormat, fill_report_args, recognise, report_format, rerun_args, with_run_all,
};
use crate::gates_config::{GatesConfig, InnerRunner, SETUP_TIER};
use crate::plan::schema::PlanStore;

use super::verdict::is_base_failure;

/// One command of a run directory. `runner` is the adapter that reads its
/// ids; when absent the writer takes the one the runner module recognises.
#[derive(Clone, Debug, Default)]
pub(in crate::plan) struct RunEntry {
    pub(in crate::plan) command: String,
    pub(in crate::plan) source: String,
    pub(in crate::plan) tier: Option<String>,
    pub(in crate::plan) runner: Option<String>,
    pub(in crate::plan) rerun: Option<String>,
    pub(in crate::plan) locks: Vec<String>,
    pub(in crate::plan) timeout_s: Option<u64>,
    pub(in crate::plan) build_lock: bool,
    pub(in crate::plan) fix: Option<String>,
    /// A base list's placeholder: written to `list.toml`, given no script.
    pub(in crate::plan) skip: bool,
    /// Its failure stops no later tier, set by [`mark_routed_base`].
    pub(in crate::plan) continue_on_fail: bool,
    /// The seconds the command is expected to run, written to `list.toml`.
    pub(in crate::plan) expected_s: Option<u64>,
    /// An accept entry's own `expected_s`: the written timeout is never less
    /// than [`TIMEOUT_PER_EXPECTED`] times it.
    pub(in crate::plan) declared_s: Option<u64>,
}

/// The `{report_name}` of every TRX report directory: each entry's directory
/// is its own, so the name need not tell entries apart.
const TRX_REPORT_NAME: &str = "report";

/// How many times an accept check's declared duration its timeout allows.
pub(in crate::plan) const TIMEOUT_PER_EXPECTED: u64 = 2;

impl RunEntry {
    /// An entry of a printed gate list, with the runner facts it carries.
    pub(in crate::plan) fn from_list(entry: &JsonValue) -> Self {
        let text = |key: &str| entry[key].as_str().map(str::to_string);
        RunEntry {
            command: text("command").unwrap_or_default(),
            source: text("source").unwrap_or_default(),
            tier: text("tier"),
            runner: None,
            rerun: text("rerun"),
            locks: entry["locks"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|lock| lock.as_str().map(str::to_string))
                .collect(),
            timeout_s: entry["timeout_s"].as_u64(),
            build_lock: entry["build_lock"].as_bool().unwrap_or(false),
            fix: text("fix"),
            skip: false,
            continue_on_fail: false,
            expected_s: entry["expected_s"].as_u64(),
            declared_s: entry["expected_s"].as_u64(),
        }
    }

    /// The timeout `list.toml` gives the entry, `default` when it sets none,
    /// raised to fit its declared duration.
    fn timeout(&self, default: u64) -> u64 {
        let fit = self
            .declared_s
            .map_or(0, |declared| declared.saturating_mul(TIMEOUT_PER_EXPECTED));
        self.timeout_s.unwrap_or(default).max(fit)
    }
}

/// Marks `continue_on_fail` each entry outside tier `setup` whose command an
/// earlier run of `milestone` recorded as a base failure, by
/// [`is_base_failure`]. Each such failure was routed to the user before the
/// next run, so its repeat runs on into the later tiers; it is still recorded
/// `fail`, and the verdict judges it.
pub(in crate::plan) fn mark_routed_base(
    entries: &mut [RunEntry],
    plan: &PlanStore,
    milestone: &str,
) {
    let routed: BTreeSet<&str> = plan
        .gate_rounds
        .iter()
        .filter(|gate| gate.milestone == milestone)
        .flat_map(|gate| &gate.commands)
        .filter(|command| is_base_failure(command))
        .map(|command| command.command.as_str())
        .collect();
    for entry in entries.iter_mut().filter(|entry| {
        !entry.skip
            && entry.tier.as_deref() != Some(SETUP_TIER)
            && routed.contains(entry.command.as_str())
    }) {
        entry.continue_on_fail = true;
    }
}

fn real_root(root: &Path) -> Result<PathBuf> {
    Ok(crate::strip_verbatim_drive(
        root.canonicalize()
            .with_context(|| format!("resolving {}", root.display()))?,
    ))
}

/// The directory [`check`] resolves `raw` to, created when absent.
pub(in crate::plan) fn prepare(root: &Path, raw: &Path) -> Result<PathBuf> {
    let dir = check(root, raw)?;
    create(root, &dir)?;
    Ok(dir)
}

/// `raw`, taken from `root` when relative, as an absolute path inside the
/// repository at `root`, writing nothing. Refused when it leaves the
/// repository, through `..` or a link, or already holds anything, since a
/// leftover log would be read as this run's.
pub(in crate::plan) fn check(root: &Path, raw: &Path) -> Result<PathBuf> {
    let root_real = real_root(root)?;
    let joined = if raw.is_absolute() {
        raw.to_path_buf()
    } else {
        root.join(raw)
    };
    let mut existing = joined.as_path();
    let mut rest: Vec<&std::ffi::OsStr> = Vec::new();
    while !existing.exists() {
        match existing.components().next_back() {
            Some(Component::Normal(name)) => rest.push(name),
            _ => {
                return Err(refuse(format!(
                    "`--run-dir {}` must resolve inside the repository",
                    raw.display()
                )));
            }
        }
        existing = existing.parent().unwrap_or(Path::new(""));
    }
    let mut resolved = crate::strip_verbatim_drive(
        existing
            .canonicalize()
            .with_context(|| format!("resolving {}", existing.display()))?,
    );
    for name in rest.iter().rev() {
        resolved.push(name);
    }
    if !resolved.starts_with(&root_real) || resolved == root_real {
        return Err(refuse(format!(
            "`--run-dir {}` must resolve inside the repository, below {}",
            raw.display(),
            root_real.display()
        )));
    }
    if resolved.exists() {
        if !resolved.is_dir() {
            return Err(refuse(format!(
                "`--run-dir {}` names a file, not a directory",
                raw.display()
            )));
        }
        let occupied = fs::read_dir(&resolved)
            .with_context(|| format!("reading {}", resolved.display()))?
            .next()
            .is_some();
        if occupied {
            return Err(refuse(format!(
                "`--run-dir {}` already holds files: give each run a directory of its own",
                raw.display()
            )));
        }
    }
    Ok(resolved)
}

/// Creates `dir`, which [`check`] returned for `root`.
pub(in crate::plan) fn create(root: &Path, dir: &Path) -> Result<()> {
    let root_real = real_root(root)?;
    if dir.starts_with(root_real.join(crate::flow::tracking::RUNS_DIR)) {
        crate::flow::tracking::runs_root(&root_real)?;
    }
    fs::create_dir_all(dir).with_context(|| format!("creating {}", dir.display()))
}

/// The id [`write_headed`] gives the entry at `index`, `c1` onward.
pub(in crate::plan) fn entry_id(index: usize) -> String {
    format!("c{}", index + 1)
}

/// Writes `list.toml` and the scripts of `entries` into `dir`, an absolute
/// directory [`prepare`] returned, and returns each entry's [`entry_id`] in
/// order. `timeout_s` is the budget of an entry that sets none.
pub(in crate::plan) fn write(
    dir: &Path,
    entries: &[RunEntry],
    config: &GatesConfig,
    transient: &[String],
    timeout_s: u64,
) -> Result<Vec<String>> {
    write_headed(dir, None, entries, config, transient, timeout_s)
}

/// [`write()`], with `header` naming the milestone gate run the list belongs
/// to at the top of `list.toml`.
pub(in crate::plan) fn write_headed(
    dir: &Path,
    header: Option<ListHeader>,
    entries: &[RunEntry],
    config: &GatesConfig,
    transient: &[String],
    timeout_s: u64,
) -> Result<Vec<String>> {
    let mut list = List {
        transient: transient.to_vec(),
        transient_defaults: config.transient_defaults,
        entries: Vec::with_capacity(entries.len()),
        header,
    };
    for (index, entry) in entries.iter().enumerate() {
        let id = entry_id(index);
        let recognised = recognise(&entry.command, config);
        let runner = entry
            .runner
            .clone()
            .or_else(|| recognised.as_ref().and_then(|rec| rec.runner.clone()));
        let gate = config.lookup(&entry.command);
        let mut written = ListEntry {
            id: id.clone(),
            command: entry.command.clone(),
            source: entry.source.clone(),
            runner,
            tier: entry.tier.clone(),
            timeout_s: entry.timeout(timeout_s),
            rerun: entry.rerun.clone(),
            locks: entry.locks.clone(),
            build_lock: entry.build_lock,
            fix: None,
            skip: entry.skip,
            continue_on_fail: entry.continue_on_fail,
            report: None,
            expected_s: entry.expected_s,
            transient: gate
                .map(|g| g.transient_patterns.clone())
                .unwrap_or_default(),
            retry: gate.map_or(0, |g| g.retry),
            rerun_max_s: gate.and_then(|g| g.rerun_max_s),
            runners: Vec::new(),
        };
        if !entry.skip {
            written.runners = gate
                .into_iter()
                .flat_map(|g| &g.runners)
                .map(inner_report)
                .collect();
        }
        if !entry.skip {
            let trx = recognised
                .as_ref()
                .and_then(|rec| rec.report.as_ref())
                .is_some_and(|spec| spec.format == ReportFormat::Trx);
            // A TRX report is a directory, `{report_dir}` filling as the
            // directory and `{report_name}` as a name every entry shares, since
            // a solution writes one report per project; any other is the one
            // file `{report}`. The directory is then the only text of the
            // entry's own in its rerun, which the list runner sets aside to
            // find two entries filling the same rerun.
            let (report_path, filled_path) = if trx {
                let reports = dir.join(format!("{id}.reports"));
                let named = reports.join(TRX_REPORT_NAME);
                (reports, named)
            } else {
                let report = dir.join(format!("{id}.report"));
                (report.clone(), report)
            };
            let script = script(&entry.command, recognised.as_ref(), config, &filled_path);
            write_script(dir, &format!("{id}.sh"), &script.text)?;
            if trx
                && script.report.is_some()
                && let (Some(rerun), Some(recognised)) = (&written.rerun, recognised.as_ref())
            {
                written.rerun = Some(rerun_with_report(
                    rerun,
                    &entry.command,
                    recognised,
                    config,
                    &filled_path,
                ));
            }
            written.report = script.report.map(|format| Report {
                path: report_path,
                format,
            });
            if let Some(fix) = &entry.fix {
                write_script(dir, &format!("{id}.fix.sh"), fix)?;
                written.fix = Some(fix.clone());
            }
        }
        list.entries.push(written);
    }
    write_list(dir, &list)?;
    Ok(list.entries.into_iter().map(|entry| entry.id).collect())
}

/// The report a wrapper's inner runner leaves, in its declared format or else
/// the runner's own; no format for a runner with neither, whose ids are read
/// from the wrapper's log.
fn inner_report(inner: &InnerRunner) -> InnerReport {
    InnerReport {
        runner: inner.runner.clone(),
        report: inner.report.clone(),
        format: inner.format.or_else(|| report_format(&inner.runner)),
    }
}

fn write_script(dir: &Path, name: &str, text: &str) -> Result<()> {
    let path = dir.join(name);
    fs::write(&path, format!("{text}\n")).with_context(|| format!("writing {}", path.display()))
}

struct Script {
    text: String,
    /// The report's format, when the script writes one.
    report: Option<ReportFormat>,
}

/// The script of `command`. A command a `[[gate]]` entry matches gets its
/// run-everything and report arguments only through the entry's `extra_args`,
/// filling `{args}`, and nothing when the entry has none; any other gets its
/// runner's run-everything arguments when it stops early, then its report
/// arguments, each where the runner module inserts them.
fn script(
    command: &str,
    recognised: Option<&Recognised>,
    config: &GatesConfig,
    report_path: &Path,
) -> Script {
    let plain = Script {
        text: command.to_string(),
        report: None,
    };
    let Some(recognised) = recognised else {
        return plain;
    };
    let report = recognised
        .report
        .as_ref()
        .and_then(|spec| fill_report_args(spec, report_path).map(|args| (args, spec.format)));
    if recognised.configured {
        let Some(template) = config
            .lookup(command)
            .and_then(|gate| gate.extra_args.as_deref())
            .filter(|template| template.contains("{args}"))
        else {
            return plain;
        };
        let mut args: Vec<String> = Vec::new();
        if let Some(native) = recognise(command, &GatesConfig::default())
            && native.runner.is_some()
            && native.runner == recognised.runner
            && native.stops_early
            && let Some(run_all) = native.run_all
        {
            args.push(run_all);
        }
        if let Some((filled, _)) = &report {
            args.push(filled.clone());
        }
        if args.is_empty() {
            return plain;
        }
        return Script {
            text: format!("{command} {}", template.replace("{args}", &args.join(" "))),
            report: report.map(|(_, format)| format),
        };
    }
    let mut text = with_run_all(command, recognised).unwrap_or_else(|| command.to_string());
    let mut written = None;
    if let Some((filled, format)) = report
        && let Some(with) = insert_args(&text, recognised, filled)
    {
        text = with;
        written = Some(format);
    }
    Script {
        text,
        report: written,
    }
}

/// `rerun` writing the same report as its command, so the rerun's passed ids
/// are read from it; unchanged when it names a results directory of its own
/// or the arguments cannot be filled. A command a `[[gate]]` entry matches
/// passes arguments on only through its `extra_args`, so its rerun takes them
/// by [`declared_with_report`], never before a ` -- ` the wrapper would read.
fn rerun_with_report(
    rerun: &str,
    command: &str,
    recognised: &Recognised,
    config: &GatesConfig,
    report_path: &Path,
) -> String {
    if rerun.contains("--results-directory") {
        return rerun.to_string();
    }
    recognised
        .report
        .as_ref()
        .and_then(|spec| fill_report_args(spec, report_path))
        .and_then(|args| {
            if recognised.configured {
                declared_with_report(rerun, command, recognised, config, &args)
            } else {
                insert_args(rerun, recognised, args)
            }
        })
        .unwrap_or_else(|| rerun.to_string())
}

/// The default rerun of `command`, which a `[[gate]]` entry matches, with
/// `report` at the head of the entry's `{args}`, where [`script()`] puts it,
/// ahead of the runner's rerun arguments. None for any other rerun, such as
/// one the entry or the plan declares: where its text passes arguments on is
/// unknown, so it runs as written and its ids are read from its log.
fn declared_with_report(
    rerun: &str,
    command: &str,
    recognised: &Recognised,
    config: &GatesConfig,
    report: &str,
) -> Option<String> {
    let template = config
        .lookup(command)?
        .extra_args
        .as_deref()
        .filter(|template| template.contains("{args}"))?;
    let ids = rerun_args(recognised.runner.as_deref()?)?;
    let fill = |args: &str| format!("{command} {}", template.replace("{args}", args));
    (rerun == fill(&ids)).then(|| fill(&format!("{report} {ids}")))
}

/// `text` with `args` inserted where [`with_run_all`] inserts a runner's
/// run-everything arguments: before any ` -- `, else at the end of the words.
fn insert_args(text: &str, recognised: &Recognised, args: String) -> Option<String> {
    if args.trim().is_empty() {
        return None;
    }
    let mut carrier = recognised.clone();
    carrier.stops_early = true;
    carrier.run_all = Some(args);
    with_run_all(text, &carrier)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_command_recorded_as_a_base_failure_runs_on_past_its_tier() {
        let text = "schema_version = 8\n\
             \n[[gate_round]]\nmilestone = \"A\"\nround = 0\nseq = 1\n\
             at = 2026-11-06T12:00:00Z\nscope = \"full\"\noutcome = \"fail\"\n\
             \n[[gate_round.commands]]\ncommand = \"lint\"\noutcome = \"fail\"\n\
             base_checked = true\nbase_whole_failed = true\n\
             \n[[gate_round.commands]]\ncommand = \"fmt\"\noutcome = \"fail\"\n\
             \n[[gate_round.commands]]\ncommand = \"test\"\noutcome = \"not_run\"\n";
        let doc: toml::Value = toml::from_str(text).expect("fixture parses");
        let plan = crate::plan::schema::from_toml(&doc).expect("fixture is a plan store");
        let entry = |command: &str, tier: &str| RunEntry {
            command: command.into(),
            tier: Some(tier.into()),
            ..RunEntry::default()
        };
        let mut entries = [
            entry("lint", "cheap"),
            entry("fmt", "cheap"),
            entry("lint", SETUP_TIER),
            entry("test", "suite"),
        ];
        mark_routed_base(&mut entries, &plan, "A");
        let marked: Vec<bool> = entries.iter().map(|e| e.continue_on_fail).collect();
        assert_eq!(marked, [true, false, false, false]);

        mark_routed_base(&mut entries, &plan, "B");
        let dir = tempfile::tempdir().unwrap();
        write(dir.path(), &entries, &GatesConfig::default(), &[], 30).unwrap();
        let list = crate::gate::run_dir::read_list(dir.path()).unwrap();
        assert!(list.entries[0].continue_on_fail && !list.entries[1].continue_on_fail);
    }

    #[test]
    fn wrapper_runners_reach_the_list_in_their_own_or_the_runners_format() {
        let project = tempfile::tempdir().unwrap();
        fs::create_dir_all(project.path().join(".claude")).unwrap();
        fs::write(
            project.path().join(crate::gates_config::CONFIG),
            "[[gate]]\nmatch = '^bun run gates$'\nrunners = [\n  \
             { runner = \"vitest\", report = \"r/v.json\", match = 'vitest' },\n  \
             { runner = \"bun\", report = \"r/*.xml\", match = '^bun test', format = \"junit\" },\n  \
             { runner = \"pytest\", report = \"r/py.xml\", match = '^pytest' },\n]\n",
        )
        .unwrap();
        let config = crate::gates_config::load(project.path()).unwrap();
        let dir = tempfile::tempdir().unwrap();
        let entries = [RunEntry {
            command: "bun run gates".into(),
            source: "gate".into(),
            ..RunEntry::default()
        }];

        write(dir.path(), &entries, &config, &[], 30).unwrap();

        let list = crate::gate::run_dir::read_list(dir.path()).unwrap();
        let runners: Vec<(&str, &str, Option<ReportFormat>)> = list.entries[0]
            .runners
            .iter()
            .map(|inner| (inner.runner.as_str(), inner.report.as_str(), inner.format))
            .collect();
        // pytest's ids come from its log, so with no format it has no report.
        assert_eq!(
            runners,
            [
                ("vitest", "r/v.json", Some(ReportFormat::VitestJson)),
                ("bun", "r/*.xml", Some(ReportFormat::Junit)),
                ("pytest", "r/py.xml", None),
            ]
        );
        assert_eq!(list.entries[0].runner, None);
        assert_eq!(list.entries[0].report, None);
    }

    #[test]
    fn run_dir_a_fix_is_written_to_the_list_and_its_own_script() {
        let dir = tempfile::tempdir().unwrap();
        let entries = [
            RunEntry {
                command: "rustfmt --edition 2024 --check src/a.rs".into(),
                source: "task:1:fmt".into(),
                fix: Some("rustfmt --edition 2024 src/a.rs".into()),
                ..RunEntry::default()
            },
            RunEntry {
                command: "make check".into(),
                source: "gate".into(),
                ..RunEntry::default()
            },
        ];

        let ids = write(dir.path(), &entries, &GatesConfig::default(), &[], 30).unwrap();

        assert_eq!(ids, ["c1", "c2"]);
        let list: toml::Table = fs::read_to_string(dir.path().join(crate::gate::run_dir::LIST))
            .unwrap()
            .parse()
            .unwrap();
        let rows = list["command"].as_array().unwrap();
        assert_eq!(
            rows[0]["fix"].as_str(),
            Some("rustfmt --edition 2024 src/a.rs")
        );
        assert!(rows[1].get("fix").is_none());
        assert_eq!(rows[1]["timeout_s"].as_integer(), Some(30));
        assert_eq!(
            fs::read_to_string(dir.path().join("c1.fix.sh")).unwrap(),
            "rustfmt --edition 2024 src/a.rs\n"
        );
        assert!(!dir.path().join("c2.fix.sh").exists());
    }

    #[test]
    fn run_dir_gives_a_trx_per_project_report_a_directory_its_rerun_writes_to() {
        let dir = tempfile::tempdir().unwrap();
        let project = tempfile::tempdir().unwrap();
        let cd = format!("cd '{}' && ", project.path().display());
        let entries = [RunEntry {
            command: format!("{cd}dotnet test App.sln"),
            source: "gate".into(),
            rerun: Some(format!(
                "{cd}dotnet test App.sln --filter {{ids_filter:FullyQualifiedName}}"
            )),
            ..RunEntry::default()
        }];

        write(dir.path(), &entries, &GatesConfig::default(), &[], 30).unwrap();

        let list: toml::Table = fs::read_to_string(dir.path().join(crate::gate::run_dir::LIST))
            .unwrap()
            .parse()
            .unwrap();
        let row = &list["command"].as_array().unwrap()[0];
        let report = row["report"].as_table().expect("a report");
        assert_eq!(report["format"].as_str(), Some("trx"));
        let path = report["path"].as_str().unwrap();
        assert!(path.ends_with("c1.reports"), "{path}");
        let args = format!(
            "--results-directory '{}' --logger 'trx;LogFilePrefix=report'",
            dir.path().join("c1.reports").display()
        );
        let script = fs::read_to_string(dir.path().join("c1.sh")).unwrap();
        assert_eq!(script, format!("{cd}dotnet test App.sln {args}\n"));
        assert_eq!(
            row["rerun"].as_str().unwrap(),
            format!("{cd}dotnet test App.sln --filter {{ids_filter:FullyQualifiedName}} {args}")
        );
    }

    /// The rerun `list.toml` gives each of `entries` under a gates config
    /// declaring `scripts/dn.sh` a VSTest wrapper taking `-- {args}` and
    /// `scripts/mtp.sh` an MTP one taking `{args}`, with each entry's report
    /// directory.
    fn wrapped_reruns(entries: &[(&str, Option<String>)]) -> Vec<(Option<String>, String)> {
        let project = tempfile::tempdir().unwrap();
        fs::create_dir_all(project.path().join(".claude")).unwrap();
        fs::write(
            project.path().join(crate::gates_config::CONFIG),
            "[[gate]]\nmatch = '^scripts/dn\\.sh$'\nrunner = \"vstest\"\nextra_args = \"-- {args}\"\n\n\
             [[gate]]\nmatch = '^scripts/mtp\\.sh$'\nrunner = \"mtp\"\nextra_args = \"{args}\"\n",
        )
        .unwrap();
        let config = crate::gates_config::load(project.path()).unwrap();
        let dir = tempfile::tempdir().unwrap();
        let entries: Vec<RunEntry> = entries
            .iter()
            .map(|(command, rerun)| RunEntry {
                command: (*command).into(),
                source: "gate".into(),
                rerun: rerun.clone(),
                ..RunEntry::default()
            })
            .collect();
        write(dir.path(), &entries, &config, &[], 30).unwrap();
        let list = crate::gate::run_dir::read_list(dir.path()).unwrap();
        list.entries
            .iter()
            .map(|entry| {
                let reports = dir.path().join(format!("{}.reports", entry.id));
                (entry.rerun.clone(), reports.display().to_string())
            })
            .collect()
    }

    #[test]
    fn a_wrapped_default_rerun_takes_its_report_arguments_through_extra_args() {
        let vstest = rerun_args("vstest").unwrap();
        let mtp = rerun_args("mtp").unwrap();
        let reruns = wrapped_reruns(&[
            ("scripts/dn.sh", Some(format!("scripts/dn.sh -- {vstest}"))),
            ("scripts/mtp.sh", Some(format!("scripts/mtp.sh {mtp}"))),
        ]);

        let (rerun, reports) = &reruns[0];
        assert_eq!(
            rerun.as_deref(),
            Some(
                format!(
                    "scripts/dn.sh -- --results-directory '{reports}' \
                     --logger 'trx;LogFilePrefix=report' {vstest}"
                )
                .as_str()
            ),
            "the report arguments go after the wrapper's own `--`, as its script's do"
        );
        let (rerun, reports) = &reruns[1];
        assert_eq!(
            rerun.as_deref(),
            Some(
                format!("scripts/mtp.sh --results-directory '{reports}' --report-xunit-trx {mtp}")
                    .as_str()
            ),
            "the report arguments go ahead of the rerun's own `--`, as the script's do"
        );
    }

    #[test]
    fn a_wrapped_declared_rerun_runs_as_written() {
        let declared = "scripts/dn.sh -- --filter {ids_filter:Name}";
        let reruns = wrapped_reruns(&[("scripts/dn.sh", Some(declared.into()))]);

        assert_eq!(reruns[0].0.as_deref(), Some(declared));
    }

    #[test]
    fn two_dotnet_entries_failing_one_test_rerun_it_once() {
        let root = tempfile::tempdir().unwrap();
        let dir = tempfile::tempdir().unwrap();
        let at = root.path().display().to_string();
        let trx = |outcome: &str| {
            format!(
                "<TestRun><Results><UnitTestResult testName=\"Ns.Calc.Adds\" \
                 outcome=\"{outcome}\"/></Results></TestRun>"
            )
        };
        fs::write(
            root.path().join("rerun.sh"),
            format!(
                "echo x >> '{at}/launches'\n\
                 while [ $# -gt 0 ]; do\n\
                 [ \"$1\" = --results-directory ] && out=\"$2\"\n\
                 shift\n\
                 done\n\
                 mkdir -p \"$out\"\n\
                 printf '%s' '{}' > \"$out/App.Tests.trx\"\n\
                 echo 'Passed!  - Failed:     0, Passed:     1 - App.Tests.dll (net8.0)'\n",
                trx("Passed")
            ),
        )
        .unwrap();
        let rerun = format!("bash '{at}/rerun.sh' {{ids}}");
        let entries = [
            RunEntry {
                command: "dotnet test App.sln".into(),
                source: "gate".into(),
                rerun: Some(rerun.clone()),
                ..RunEntry::default()
            },
            RunEntry {
                command: "dotnet test App.sln --filter Ns.Calc".into(),
                source: "accept".into(),
                rerun: Some(rerun),
                ..RunEntry::default()
            },
        ];
        write(dir.path(), &entries, &GatesConfig::default(), &[], 60).unwrap();
        let list = crate::gate::run_dir::read_list(dir.path()).unwrap();
        let reruns: Vec<&str> = list
            .entries
            .iter()
            .map(|entry| entry.rerun.as_deref().unwrap())
            .collect();
        assert_ne!(reruns[0], reruns[1], "each rerun writes its own report");
        for id in ["c1", "c2"] {
            let reports = dir.path().join(format!("{id}.reports"));
            fs::write(
                dir.path().join(format!("{id}.sh")),
                format!(
                    "mkdir -p '{reports}'\n\
                     printf '%s' '{}' > '{reports}/App.Tests.trx'\n\
                     echo 'Failed!  - Failed:     1, Passed:     0 - App.Tests.dll (net8.0)'\n\
                     exit 1\n",
                    trx("Failed"),
                    reports = reports.display()
                ),
            )
            .unwrap();
        }

        let opts = crate::gate::RunListOpts {
            cwd: Some(root.path().to_path_buf()),
            ..crate::gate::RunListOpts::default()
        };
        let result = crate::gate::run_list(dir.path(), &opts).unwrap();

        let launches = fs::read_to_string(root.path().join("launches")).unwrap();
        assert_eq!(launches.lines().count(), 1, "the rerun ran once");
        for row in &result.commands {
            assert_eq!(row.outcome, crate::gate::run_dir::Outcome::Flaky, "{row:?}");
            assert!(row.failed_ids.is_empty(), "{row:?}");
        }
        assert!(
            !dir.path().join("c2.rerun.sh").exists(),
            "c2 ran its own rerun"
        );
        let read = |path: &str| fs::read_to_string(dir.path().join(path)).unwrap();
        assert_eq!(read("c2.reports/App.Tests.trx"), trx("Passed"));
        assert_eq!(read("c2.reports.first/App.Tests.trx"), trx("Failed"));
        assert_eq!(read("c2.log.passed").trim(), "Ns.Calc.Adds");
    }

    #[test]
    fn runs_root_ignores_itself() {
        let dir = tempfile::tempdir().unwrap();
        let run = prepare(dir.path(), Path::new(".implement-runs/demo/list")).unwrap();
        assert!(run.is_dir());
        let ignore = dir.path().join(".implement-runs").join(".gitignore");
        assert_eq!(fs::read_to_string(ignore).unwrap(), "*\n");
    }
}
