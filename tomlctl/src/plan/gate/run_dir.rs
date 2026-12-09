//! The run directory `gate run-list` executes: `list.toml` and one `<id>.sh`
//! per command, plus `<id>.fix.sh` for an entry carrying a fix. A script is
//! the only place a stored check becomes something executable; the stored
//! command is written to `list.toml` unchanged, and only its script carries
//! the report and run-everything arguments the runner module gives it.

use std::fs;
use std::path::{Component, Path, PathBuf};

use anyhow::{Context, Result};
use serde_json::Value as JsonValue;

use crate::errors::{ErrorKind, tagged_err};
pub(in crate::plan) use crate::gate::run_dir::{CLEANUP_TIER as TIER_CLEANUP, DEFAULT_TIMEOUT_S};
use crate::gate::run_dir::{List, ListEntry, Report, write_list};
use crate::gate::runner::{Recognised, ReportFormat, fill_report_args, recognise, with_run_all};
use crate::gates_config::GatesConfig;

fn refuse(message: String) -> anyhow::Error {
    tagged_err(ErrorKind::Validation, None, message)
}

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
}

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
        }
    }
}

/// `raw`, taken from `root` when relative, as an absolute path inside the
/// repository at `root`, created when absent. Refused when it leaves the
/// repository, through `..` or a link, or already holds anything, since a
/// leftover log would be read as this run's.
pub(in crate::plan) fn prepare(root: &Path, raw: &Path) -> Result<PathBuf> {
    let root_real = crate::strip_verbatim_drive(
        root.canonicalize()
            .with_context(|| format!("resolving {}", root.display()))?,
    );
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
    if resolved.starts_with(root_real.join(crate::flow::tracking::RUNS_DIR)) {
        crate::flow::tracking::runs_root(&root_real)?;
    }
    fs::create_dir_all(&resolved).with_context(|| format!("creating {}", resolved.display()))?;
    Ok(resolved)
}

/// Writes `list.toml` and the scripts of `entries` into `dir`, an absolute
/// directory [`prepare`] returned, and returns each entry's id, `c1` onward
/// in order. `timeout_s` is the budget of an entry that sets none.
pub(in crate::plan) fn write(
    dir: &Path,
    entries: &[RunEntry],
    config: &GatesConfig,
    transient: &[String],
    timeout_s: u64,
) -> Result<Vec<String>> {
    let mut list = List {
        transient: transient.to_vec(),
        entries: Vec::with_capacity(entries.len()),
    };
    for (index, entry) in entries.iter().enumerate() {
        let id = format!("c{}", index + 1);
        let recognised = recognise(&entry.command, config);
        let runner = entry
            .runner
            .clone()
            .or_else(|| recognised.as_ref().and_then(|rec| rec.runner.clone()));
        let mut written = ListEntry {
            id: id.clone(),
            command: entry.command.clone(),
            source: entry.source.clone(),
            runner,
            tier: entry.tier.clone(),
            timeout_s: entry.timeout_s.unwrap_or(timeout_s),
            rerun: entry.rerun.clone(),
            locks: entry.locks.clone(),
            build_lock: entry.build_lock,
            fix: None,
            skip: entry.skip,
            report: None,
        };
        if !entry.skip {
            let report_path = dir.join(format!("{id}.report"));
            let script = script(&entry.command, recognised.as_ref(), config, &report_path);
            write_script(dir, &format!("{id}.sh"), &script.text)?;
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
    fn runs_root_ignores_itself() {
        let dir = tempfile::tempdir().unwrap();
        let run = prepare(dir.path(), Path::new(".implement-v2-runs/demo/list")).unwrap();
        assert!(run.is_dir());
        let ignore = dir.path().join(".implement-v2-runs").join(".gitignore");
        assert_eq!(fs::read_to_string(ignore).unwrap(), "*\n");
    }
}
