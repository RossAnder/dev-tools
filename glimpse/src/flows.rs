//! Discovery of the repo's flows and selection of the freshest one.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::SystemTime;

use serde::Deserialize;

/// One flow that has a task store on disk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct FlowEntry {
    pub(crate) slug: String,
    pub(crate) status: String,
    pub(crate) updated: String,
    /// Modification time of the flow's `tasks.toml`; the freshness key.
    pub(crate) tasks_mtime: SystemTime,
}

#[derive(Deserialize)]
struct Envelope {
    #[serde(default)]
    flows: Vec<RawFlow>,
}

#[derive(Deserialize)]
struct RawFlow {
    slug: String,
    #[serde(default)]
    status: String,
    #[serde(default)]
    updated: String,
}

/// Parses a `flow list` envelope, keeping only flows for which `mtime` yields a
/// `tasks.toml` modification time.
pub(crate) fn parse_flows(
    value: &serde_json::Value,
    mtime: impl Fn(&str) -> Option<SystemTime>,
) -> Result<Vec<FlowEntry>, String> {
    let env = Envelope::deserialize(value).map_err(|e| format!("bad `flow list` envelope: {e}"))?;
    Ok(env
        .flows
        .into_iter()
        .filter_map(|f| {
            let tasks_mtime = mtime(&f.slug)?;
            Some(FlowEntry {
                slug: f.slug,
                status: f.status,
                updated: f.updated,
                tasks_mtime,
            })
        })
        .collect())
}

/// Sorts newest `tasks.toml` first; equal times fall back to slug order so the
/// result is deterministic.
pub(crate) fn rank(entries: &mut [FlowEntry]) {
    entries.sort_by(|a, b| {
        b.tasks_mtime
            .cmp(&a.tasks_mtime)
            .then_with(|| a.slug.cmp(&b.slug))
    });
}

/// The flow whose task store changed most recently.
pub(crate) fn freshest(entries: &[FlowEntry]) -> Option<&FlowEntry> {
    entries.iter().max_by(|a, b| {
        a.tasks_mtime
            .cmp(&b.tasks_mtime)
            .then_with(|| b.slug.cmp(&a.slug))
    })
}

/// `<root>/.claude/flows`, the directory holding one subdirectory per flow.
pub(crate) fn flows_root(root: &Path) -> PathBuf {
    root.join(".claude").join("flows")
}

/// Lists the repo's flows named in `task_stores`, the `tasks.toml` mtime of every flow that
/// has one, freshest first. No other flow's `context.toml` is read.
pub(crate) fn list(
    root: &Path,
    task_stores: &BTreeMap<String, SystemTime>,
) -> Result<Vec<FlowEntry>, String> {
    let value = tomlctl::flow_list_matching(root, |slug| task_stores.contains_key(slug))
        .map_err(|e| format!("{e:#}"))?;
    let mut entries = parse_flows(&value, |slug| task_stores.get(slug).copied())?;
    rank(&mut entries);
    Ok(entries)
}

/// The repository root for `cwd`: the top level git would report, found without
/// spawning git where tomlctl can (a git spawn costs ~50 ms on Windows), else the
/// nearest ancestor holding `.claude/flows`.
pub(crate) fn repo_root(cwd: &Path) -> Option<PathBuf> {
    let top = match tomlctl::discover_repo_root(cwd) {
        Some(found) => found,
        None => git_toplevel(cwd),
    };
    top.or_else(|| {
        cwd.ancestors()
            .find(|dir| flows_root(dir).is_dir())
            .map(Path::to_path_buf)
    })
}

/// Writes the layout stamp under `root`, which tomlctl requires before it reads a
/// repository that already holds flow stores.
#[cfg(test)]
pub(crate) fn stamp_layout(root: &Path) {
    let stamp = root.join(tomlctl::layout::LAYOUT_STAMP);
    std::fs::create_dir_all(stamp.parent().expect("the stamp has a parent")).expect("claude dir");
    std::fs::write(stamp, tomlctl::layout::LAYOUT_STAMP_CONTENT).expect("layout stamp");
}

fn git_toplevel(cwd: &Path) -> Option<PathBuf> {
    Command::new("git")
        .args(["rev-parse", "--show-toplevel"])
        .current_dir(cwd)
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn at(secs: u64) -> SystemTime {
        SystemTime::UNIX_EPOCH + Duration::from_secs(secs)
    }

    fn entry(slug: &str, secs: u64) -> FlowEntry {
        FlowEntry {
            slug: slug.to_string(),
            status: "in-progress".to_string(),
            updated: "2026-09-29".to_string(),
            tasks_mtime: at(secs),
        }
    }

    const SAMPLE: &str = r#"{"ok":true,"flows":[
        {"slug":"a","status":"complete","updated":"2026-06-09","branch":"main","scope":["x/**"]},
        {"slug":"b","status":"in-progress","updated":"2026-09-29","scope":[]}
    ],"skipped":[]}"#;

    fn sample() -> serde_json::Value {
        serde_json::from_str(SAMPLE).expect("sample is JSON")
    }

    #[test]
    fn parse_keeps_only_flows_with_a_task_store() {
        let got = parse_flows(&sample(), |slug| (slug == "b").then(|| at(5))).unwrap();
        assert_eq!(got.len(), 1);
        assert_eq!(got[0].slug, "b");
        assert_eq!(got[0].status, "in-progress");
        assert_eq!(got[0].tasks_mtime, at(5));
    }

    #[test]
    fn parse_rejects_a_malformed_envelope() {
        let bad = serde_json::json!({"flows": [{"status": "complete"}]});
        assert!(parse_flows(&bad, |_| Some(at(1))).is_err());
        assert!(parse_flows(&serde_json::json!("not an envelope"), |_| Some(at(1))).is_err());
    }

    #[test]
    fn rank_orders_newest_first_with_slug_tiebreak() {
        let mut v = vec![entry("old", 1), entry("z", 9), entry("a", 9)];
        rank(&mut v);
        let slugs: Vec<_> = v.iter().map(|e| e.slug.as_str()).collect();
        assert_eq!(slugs, ["a", "z", "old"]);
    }

    #[test]
    fn freshest_agrees_with_rank_head() {
        let v = vec![entry("old", 1), entry("z", 9), entry("a", 9)];
        assert_eq!(freshest(&v).map(|e| e.slug.as_str()), Some("a"));
        assert!(freshest(&[]).is_none());
    }
}
