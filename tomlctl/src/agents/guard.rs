//! `tomlctl agents guard` — a Claude Code `PreToolUse` hook that denies a tool
//! call before it runs when `agents audit` would report it afterwards: a copy
//! of the tree or a build target outside it, found by [`audit::tree_copy`],
//! and a read of a barred path, found by [`audit::barred_reads`]. It fails
//! open: unreadable input, an invalid flag or any internal error allows the
//! call and prints nothing, so a broken guard never stops an agent. The audit
//! stays the backstop for whatever the guard lets through.

use std::io::Read;
use std::path::{Path, PathBuf};

use regex::Regex;
use serde_json::{Value as JsonValue, json};

use super::audit::{self, Prefix};
use crate::invocation;
use crate::output::print_json_line;

/// The most stdin the guard reads; a larger payload is allowed unread.
const STDIN_CAP: u64 = 8 * 1024 * 1024;

/// Read one hook payload from stdin and print a deny decision when the call
/// is barred; print nothing otherwise. Judging never fails: only printing a
/// decision can, such as under an output option the hook never passes.
pub(crate) fn run(read_paths: &[String], read_prefixes: &[String]) -> anyhow::Result<()> {
    if invocation::stdin_is_terminal() {
        return Ok(());
    }
    let mut text = String::new();
    if invocation::stdin_reader()
        .take(STDIN_CAP)
        .read_to_string(&mut text)
        .is_err()
    {
        return Ok(());
    }
    let decided = std::panic::catch_unwind(|| decide_text(&text, read_paths, read_prefixes));
    match decided {
        Ok(Some(reason)) => print_json_line(&deny(&reason)),
        _ => Ok(()),
    }
}

/// The `PreToolUse` output that denies the call with `reason`.
pub(crate) fn deny(reason: &str) -> JsonValue {
    json!({"hookSpecificOutput": {
        "hookEventName": "PreToolUse",
        "permissionDecision": "deny",
        "permissionDecisionReason": reason,
    }})
}

/// [`decide`] over raw payload text; `None` when it is not a JSON object.
pub(crate) fn decide_text(
    text: &str,
    read_paths: &[String],
    read_prefixes: &[String],
) -> Option<String> {
    let payload: JsonValue = serde_json::from_str(text).ok()?;
    decide(&payload, read_paths, read_prefixes)
}

/// Why the call `payload` describes is denied, or `None` to allow it. Only a
/// `PreToolUse` payload, or one naming no event, is judged. Relative paths in
/// the call are read against the payload's `cwd` (the process's own when it
/// has none); relative `read_prefixes` against the repository root above it,
/// which is also the root a tree copy is judged against. An invalid
/// `read_paths` regex allows every call.
pub(crate) fn decide(
    payload: &JsonValue,
    read_paths: &[String],
    read_prefixes: &[String],
) -> Option<String> {
    let event = payload.get("hook_event_name").and_then(JsonValue::as_str);
    if event.is_some_and(|event| event != "PreToolUse") {
        return None;
    }
    let tool = payload.get("tool_name")?.as_str()?;
    let input = payload.get("tool_input").filter(|v| v.is_object())?;
    let cwd = match payload.get("cwd").and_then(JsonValue::as_str) {
        Some(cwd) if Path::new(cwd).is_absolute() => PathBuf::from(cwd),
        _ => std::env::current_dir().ok()?,
    };
    let root = repo_root(&cwd).unwrap_or_else(|| cwd.clone());

    if tool == "Bash"
        && let Some(command) = input.get("command").and_then(JsonValue::as_str)
        && let Some(shown) =
            audit::tree_copy_from(&audit::without_heredoc_bodies(command), &root, &cwd)
    {
        return Some(format!(
            "tomlctl agents guard: `{shown}` copies the repository tree or builds outside it. \
             Build and check in place, in the shared target directory; the milestone gate owns \
             full builds."
        ));
    }

    let barred = read_paths
        .iter()
        .map(|p| Regex::new(p))
        .collect::<Result<Vec<_>, _>>()
        .ok()?;
    let prefixes: Vec<Prefix> = read_prefixes
        .iter()
        .filter_map(|p| Prefix::new(&root, p))
        .collect();
    if barred.is_empty() && prefixes.is_empty() {
        return None;
    }
    let path = audit::barred_reads(tool, input, &cwd, &barred, &prefixes)
        .into_iter()
        .next()?;
    Some(format!(
        "tomlctl agents guard: {tool} would read `{path}`, which holds or contains a path this \
         agent is barred from reading. Read only the files your prompt names."
    ))
}

/// The nearest directory at or above `dir` holding a `.git` entry.
fn repo_root(dir: &Path) -> Option<PathBuf> {
    dir.ancestors()
        .find(|at| at.join(".git").exists())
        .map(Path::to_path_buf)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn repo() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fs::create_dir_all(root.join(".git")).unwrap();
        fs::create_dir_all(root.join("tomlctl").join("src")).unwrap();
        fs::write(root.join("tomlctl").join("Cargo.toml"), "").unwrap();
        fs::create_dir_all(root.join(".claude").join("flows").join("f")).unwrap();
        fs::write(
            root.join(".claude")
                .join("flows")
                .join("f")
                .join("tasks.toml"),
            "",
        )
        .unwrap();
        fs::create_dir_all(root.join("captures")).unwrap();
        fs::write(root.join("captures").join("home.png"), "").unwrap();
        dir
    }

    fn call(root: &Path, tool: &str, input: JsonValue) -> JsonValue {
        json!({
            "hook_event_name": "PreToolUse",
            "agent_type": "ui-inspector",
            "cwd": root.to_string_lossy(),
            "tool_name": tool,
            "tool_input": input,
        })
    }

    const READ_PATHS: &[&str] = &[r"\.claude[/\\]flows[/\\]"];
    const READ_PREFIXES: &[&str] = &[".claude/flows/"];

    fn judged(payload: &JsonValue) -> Option<String> {
        let paths: Vec<String> = READ_PATHS.iter().map(|s| (*s).to_owned()).collect();
        let prefixes: Vec<String> = READ_PREFIXES.iter().map(|s| (*s).to_owned()).collect();
        decide(payload, &paths, &prefixes)
    }

    #[test]
    fn a_tree_copy_is_denied() {
        let dir = repo();
        let root = dir.path();
        for command in [
            "cp -r tomlctl /tmp/copy",
            "rsync -a ./ /tmp/copy",
            "cargo clippy --target-dir /tmp/t",
            "cd tomlctl && cp -r . /tmp/copy",
            r#"MSG="it's" cp -r . /tmp/copy"#,
            "bash -c 'cp -r . /tmp/copy'",
            r#"echo "$(cp -r . /tmp/copy)""#,
            r#"git commit -m "$(printf "don't")" && cp -r . /tmp/x"#,
            "bash a.sh && cat > n.md <<EOF\ndon't\nEOF\ncp -r . /tmp/x",
            "(cd captures && ls); cp -r . /tmp/x",
            "d=$(cd captures && pwd); cp -r . /tmp/x",
            "timeout -s KILL 60 cp -r . /tmp/x",
            "sudo -u ci cp -r . /tmp/x",
            "env -u CI cp -r . /tmp/x",
            "timeout -s KILL 60 bash -c 'cp -r . /tmp/x'",
            "{ cp -r . /tmp/x; }",
            "if true; then cp -r . /tmp/x; fi",
            "for a in b; do cp -r . /tmp/x; done",
            "! cp -r . /tmp/x",
            "ls | xargs cp -r . /tmp/x",
            "{ bash -c 'cp -r . /tmp/x'; }",
            "if true; then bash -c 'cp -r . /tmp/x'; fi",
            "for a in b; do bash -c 'cp -r . /tmp/x'; done",
            "! bash -c 'cp -r . /tmp/x'",
            "ls | xargs bash -c 'cp -r . /tmp/x'",
        ] {
            let reason = decide(&call(root, "Bash", json!({"command": command})), &[], &[]);
            assert!(
                reason
                    .as_deref()
                    .is_some_and(|r| r.contains("copies the repository tree")),
                "{command}: {reason:?}"
            );
        }
        // A command run inside the crate copies the crate by `.`.
        let inside = json!({
            "tool_name": "Bash",
            "cwd": root.join("tomlctl").to_string_lossy(),
            "tool_input": {"command": "cp -r . /tmp/c"},
        });
        assert!(decide(&inside, &[], &[]).is_some());
    }

    #[test]
    fn a_barred_read_is_denied_named_or_by_an_ancestor_search() {
        let dir = repo();
        let root = dir.path();
        for (tool, input) in [
            ("Read", json!({"file_path": ".claude/flows/f/tasks.toml"})),
            ("Grep", json!({"pattern": "plant", "path": ".claude"})),
            ("Grep", json!({"pattern": "plant"})),
            ("Grep", json!({"pattern": "plant", "glob": "*.toml"})),
            ("Glob", json!({"pattern": "**/*.toml"})),
            ("Glob", json!({"pattern": ".claude/**"})),
            ("Bash", json!({"command": "grep -rn plant .claude/"})),
            ("Bash", json!({"command": "rg plant"})),
            ("Bash", json!({"command": r#"A="it's" rg x .claude"#})),
            ("Bash", json!({"command": "bash -c 'rg plant'"})),
            (
                "Bash",
                json!({"command": "cd captures && bash -c 'cd .. && rg x'"}),
            ),
            (
                "Bash",
                json!({"command": r#"echo "$(grep -r plant .claude)""#}),
            ),
            (
                "Bash",
                json!({"command": r#"x="$(rg "it's" captures)"; rg key"#}),
            ),
            (
                "Bash",
                json!({"command": "timeout -s KILL 60 rg x .claude"}),
            ),
            ("Bash", json!({"command": "{ rg x .claude; }"})),
            ("Bash", json!({"command": "if true; then rg x .claude; fi"})),
            (
                "Bash",
                json!({"command": "for a in b; do rg x .claude; done"}),
            ),
            ("Bash", json!({"command": "! rg x .claude"})),
            ("Bash", json!({"command": "ls | xargs rg x .claude"})),
            ("Bash", json!({"command": "find . -name '*.toml'"})),
            ("Bash", json!({"command": "cat .claude/flows/f/tasks.toml"})),
        ] {
            let reason = judged(&call(root, tool, input.clone()));
            assert!(
                reason.as_deref().is_some_and(|r| r.contains("barred")),
                "{tool} {input}: {reason:?}"
            );
        }
    }

    #[test]
    fn an_ordinary_call_is_allowed() {
        let dir = repo();
        let root = dir.path();
        for (tool, input) in [
            ("Read", json!({"file_path": "captures/home.png"})),
            ("Grep", json!({"pattern": "x", "path": "captures"})),
            ("Grep", json!({"pattern": "x", "glob": "*.png"})),
            ("Glob", json!({"pattern": "**/*.png"})),
            ("Glob", json!({"pattern": "captures/*"})),
            ("Bash", json!({"command": "rg -n x tomlctl/src"})),
            (
                "Bash",
                json!({"command": "grep -n x .claude/settings.json"}),
            ),
            ("Bash", json!({"command": "find captures -name '*.png'"})),
            ("Bash", json!({"command": "bash -c 'cd captures && rg x'"})),
            (
                "Bash",
                json!({"command": r#"echo "$(rg -c x tomlctl/src)""#}),
            ),
            (
                "Bash",
                json!({"command": r#"git commit -m "$(printf "%s" "a (b; cp -r . /tmp/x)")""#}),
            ),
            (
                "Bash",
                json!({"command": "n=$((1 << 4))\ncat > n.md <<EOF\ncp -r . /tmp/x\nEOF"}),
            ),
            ("Bash", json!({"command": "echo then cp -r . /tmp/x"})),
            ("Bash", json!({"command": "echo do rg x .claude"})),
            ("Bash", json!({"command": "cargo clippy --workspace"})),
            ("Bash", json!({"command": "cp tomlctl/Cargo.toml /tmp/x"})),
            ("Write", json!({"file_path": ".claude/flows/f/note.md"})),
        ] {
            assert_eq!(
                judged(&call(root, tool, input.clone())),
                None,
                "{tool} {input}"
            );
        }
        // A `cd` inside a substitution leaves the search after it in place.
        let inside = json!({
            "tool_name": "Bash",
            "cwd": root.join("tomlctl").to_string_lossy(),
            "tool_input": {"command": "r=$(cd .. && pwd); rg x"},
        });
        assert_eq!(judged(&inside), None);
        // With no barred path, only the tree copy is judged.
        let read = call(
            root,
            "Read",
            json!({"file_path": ".claude/flows/f/tasks.toml"}),
        );
        assert_eq!(decide(&read, &[], &[]), None);
        // Another event is never judged.
        let mut post = call(root, "Bash", json!({"command": "cp -r . /tmp/c"}));
        post["hook_event_name"] = json!("PostToolUse");
        assert_eq!(decide(&post, &[], &[]), None);
    }

    #[test]
    fn garbage_or_a_bad_flag_fails_open() {
        for text in [
            "",
            "not json",
            "[1,2]",
            "{}",
            r#"{"tool_name": 3}"#,
            r#"{"tool_name":"Bash","tool_input":"cp -r . /x"}"#,
        ] {
            assert_eq!(decide_text(text, &[], &[]), None, "{text}");
        }
        let dir = repo();
        let read = call(
            dir.path(),
            "Read",
            json!({"file_path": ".claude/flows/f/tasks.toml"}),
        );
        assert_eq!(decide(&read, &["(".to_owned()], &[]), None);
        assert_eq!(
            deny("why")["hookSpecificOutput"]["permissionDecision"],
            json!("deny")
        );
    }
}
