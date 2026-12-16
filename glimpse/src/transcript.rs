//! Incremental tail of a subagent's transcript file.
//!
//! A transcript is JSONL that Claude Code appends to while the agent runs.
//! [`TailState::refresh`] reads only the bytes past the last complete line it
//! consumed, so a poll costs the size of what was appended, not of the file.
//! Only `assistant` lines become entries: each `text` block and each
//! `tool_use` block is one; `thinking` blocks and every other line are skipped.
//!
//! **Observed against Claude Code 2.1.283, 2026-09-28.** The line shape read
//! here (`type`, `timestamp`, `message.content[]` blocks, `message.usage`) is
//! not a documented contract. A renamed field degrades to no entries rather
//! than an error, so a panel that goes quiet on a live agent starts here.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::PathBuf;
use std::sync::OnceLock;

use serde_json::Value;
use tomlctl::{TranscriptHomes, TranscriptResolver};

use crate::config::claude_dir;

/// The file a row's stored `transcript_path` names on this machine, through
/// tomlctl's shared resolver: a relative value is looked up under the default
/// and the current Claude config directory (or the Codex home, for a `codex`
/// row), an absolute one is used as is. One resolver serves the process, so a
/// session's project directory is scanned for at most once.
pub(crate) fn locate(harness: &str, stored: &str) -> Option<PathBuf> {
    static RESOLVER: OnceLock<TranscriptResolver> = OnceLock::new();
    RESOLVER
        .get_or_init(|| TranscriptResolver::new(homes_from_env(claude_dir()), None))
        .resolve(harness, stored)
}

/// The transcript homes this process sees, with `claude_dir` as the current
/// Claude config directory.
fn homes_from_env(claude_dir: Option<PathBuf>) -> TranscriptHomes {
    let var = |name: &str| std::env::var(name).ok();
    TranscriptHomes {
        claude_dir,
        default_claude_dir: tomlctl::claude_dir_from(
            None,
            var("USERPROFILE").as_deref(),
            var("HOME").as_deref(),
        ),
        codex_home: tomlctl::codex_home_from(
            var("CODEX_HOME").as_deref(),
            var("USERPROFILE").as_deref(),
            var("HOME").as_deref(),
        ),
    }
}

/// The transcript a tail follows: an agent row's stored path and its
/// harness, which picks the directory a relative path resolves against.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct TailTarget {
    /// The row's `harness`, in the agents store's vocabulary.
    pub(crate) harness: String,
    /// The row's `transcript_path`, as stored.
    pub(crate) path: String,
}

/// The most a single refresh reads. A first read, or a backlog larger than
/// this, starts at the first line boundary inside the file's last window.
pub(crate) const READ_MAX: u64 = 64 * 1024;
/// Entries kept; older ones are dropped as new ones arrive.
pub(crate) const KEEP_ENTRIES: usize = 64;
/// Characters kept of a tool call's detail and of a text block.
const DETAIL_MAX: usize = 80;
const TEXT_MAX: usize = 200;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum EntryKind {
    ToolUse { name: String, detail: String },
    Text,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Entry {
    /// The line's `timestamp`, verbatim; `""` when it has none.
    pub(crate) ts: String,
    pub(crate) kind: EntryKind,
    /// The block's prose with whitespace collapsed; `""` for a tool call.
    pub(crate) text: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct TailState {
    /// The transcript path as the agents store records it.
    pub(crate) path: String,
    /// The row's harness: a `codex` row's relative path resolves under the
    /// Codex home, any other under the Claude config directory.
    harness: String,
    /// Byte position just past the last complete line consumed.
    pub(crate) offset: u64,
    pub(crate) entries: Vec<Entry>,
    /// Context size from the newest assistant `usage` seen, which the agents
    /// store only fills in once the agent stops.
    pub(crate) tokens: Option<u64>,
    /// Set when the path does not canonicalise under the root; nothing is read.
    pub(crate) rejected: bool,
    /// The canonical file, once the path has resolved under the root.
    file: Option<PathBuf>,
    /// The canonical directory the transcript must sit under, and the one a
    /// relative path is resolved against; `None` rejects every path.
    root: Option<PathBuf>,
    /// The other directories a relative path is resolved against: the default
    /// Claude config directory and the Codex home. A path they resolve to
    /// outside `root` is rejected like any other.
    homes: TranscriptHomes,
}

/// What the activity panel draws of a tail: its fields, without the means to read the
/// file, so the UI thread cannot do file I/O through it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct TailView {
    pub(crate) path: String,
    pub(crate) entries: Vec<Entry>,
    pub(crate) tokens: Option<u64>,
    pub(crate) rejected: bool,
}

impl TailState {
    /// A copy of the fields the panel draws.
    pub(crate) fn view(&self) -> TailView {
        TailView {
            path: self.path.clone(),
            entries: self.entries.clone(),
            tokens: self.tokens,
            rejected: self.rejected,
        }
    }

    /// A tail of `target`, confined to the Claude config directory.
    pub(crate) fn new(target: &TailTarget) -> TailState {
        let root = claude_dir();
        let homes = homes_from_env(root.clone());
        TailState::within(&target.path, root).with_homes(&target.harness, homes)
    }

    /// The tail with `harness` and the homes besides its root that a relative
    /// path resolves against.
    pub(crate) fn with_homes(self, harness: &str, homes: TranscriptHomes) -> TailState {
        TailState {
            harness: harness.to_string(),
            homes: TranscriptHomes {
                claude_dir: None,
                ..homes
            },
            ..self
        }
    }

    /// A tail confined to `root`, canonicalised once here; a root that cannot be
    /// canonicalised rejects every path.
    pub(crate) fn within(path: &str, root: Option<PathBuf>) -> TailState {
        TailState {
            path: path.to_string(),
            root: root.and_then(|root| std::fs::canonicalize(root).ok()),
            ..TailState::default()
        }
    }

    /// Points the tail at `target`, starting over when its path or harness
    /// differs from the current one. The root and homes are kept.
    pub(crate) fn retarget(&mut self, target: &TailTarget) {
        if self.path != target.path || self.harness != target.harness {
            *self = TailState {
                path: target.path.clone(),
                harness: target.harness.clone(),
                root: self.root.take(),
                homes: std::mem::take(&mut self.homes),
                ..TailState::default()
            };
        }
    }

    /// Reads what was appended since the last call. Returns whether anything
    /// visible changed. A file shorter than `offset` was replaced, so the tail
    /// starts over; a trailing line with no newline yet is left for next time.
    pub(crate) fn refresh(&mut self) -> bool {
        // A path already accepted whose length has not moved has nothing to read, and
        // costs one stat instead of canonicalising, opening and statting.
        if !self.rejected
            && self.file.as_ref().is_some_and(|file| {
                std::fs::metadata(file).is_ok_and(|meta| meta.len() == self.offset)
            })
        {
            return false;
        }
        let Some(path) = self.resolve() else {
            return false;
        };
        let Ok(mut file) = File::open(&path) else {
            return false;
        };
        let Ok(len) = file.metadata().map(|meta| meta.len()) else {
            return false;
        };

        let mut changed = false;
        if len < self.offset {
            changed = !self.entries.is_empty() || self.tokens.is_some();
            self.offset = 0;
            self.entries.clear();
            self.tokens = None;
        }
        if len == self.offset {
            return changed;
        }

        // Past the cap the read starts one byte early, so a window that
        // happens to begin exactly on a line boundary is not cut short.
        let skip_partial = len - self.offset > READ_MAX;
        let seek = if skip_partial {
            len - READ_MAX - 1
        } else {
            self.offset
        };
        let mut bytes = Vec::new();
        if file.seek(SeekFrom::Start(seek)).is_err()
            || file.take(len - seek).read_to_end(&mut bytes).is_err()
        {
            return changed;
        }

        let mut base = seek;
        let mut body = bytes.as_slice();
        if skip_partial {
            let Some(cut) = body.iter().position(|b| *b == b'\n') else {
                // One line longer than the window: unreadable as JSON anyway.
                self.offset = seek + bytes.len() as u64;
                return changed;
            };
            base += cut as u64 + 1;
            body = &body[cut + 1..];
        }
        let Some(last) = body.iter().rposition(|b| *b == b'\n') else {
            if skip_partial {
                self.offset = base;
            }
            return changed;
        };
        self.offset = base + last as u64 + 1;

        for line in body[..last].split(|b| *b == b'\n') {
            let line = String::from_utf8_lossy(line);
            let line = line.trim_end_matches('\r');
            let (entries, tokens) = parse_line(line);
            if let Some(tokens) = tokens {
                changed |= self.tokens != Some(tokens);
                self.tokens = Some(tokens);
            }
            changed |= !entries.is_empty();
            self.entries.extend(entries);
        }
        if self.entries.len() > KEEP_ENTRIES {
            let excess = self.entries.len() - KEEP_ENTRIES;
            self.entries.drain(..excess);
        }
        changed
    }

    /// The canonical transcript path when it lies under the root, else `None`
    /// with `rejected` set. A relative path is resolved by tomlctl's resolver
    /// for the row's harness before the check, against the root and the other
    /// homes, and the check runs on what it resolved to: a relative Codex row
    /// that resolves into the Codex home is rejected. A file that does not
    /// exist yet is not rejected.
    fn resolve(&mut self) -> Option<PathBuf> {
        if self.path.is_empty() {
            return None;
        }
        let candidate = match &self.file {
            Some(file) => file.clone(),
            None => {
                let homes = TranscriptHomes {
                    claude_dir: self.root.clone(),
                    ..self.homes.clone()
                };
                TranscriptResolver::new(homes, None).resolve(&self.harness, &self.path)?
            }
        };
        let file = std::fs::canonicalize(&candidate).ok()?;
        let inside = self
            .root
            .as_deref()
            .is_some_and(|root| file.starts_with(root));
        self.rejected = !inside;
        if inside {
            self.file = Some(file.clone());
        }
        inside.then_some(file)
    }
}

/// The entries and the context size one transcript line carries.
fn parse_line(line: &str) -> (Vec<Entry>, Option<u64>) {
    // A cheap filter before the parse: most lines are tool results.
    if !line.contains("\"assistant\"") {
        return (Vec::new(), None);
    }
    let Ok(value) = serde_json::from_str::<Value>(line) else {
        return (Vec::new(), None);
    };
    if value.get("type").and_then(Value::as_str) != Some("assistant") {
        return (Vec::new(), None);
    }
    let ts = value
        .get("timestamp")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    let Some(message) = value.get("message") else {
        return (Vec::new(), None);
    };
    let tokens = message.get("usage").map(|usage| {
        [
            "input_tokens",
            "cache_read_input_tokens",
            "cache_creation_input_tokens",
            "output_tokens",
        ]
        .iter()
        .filter_map(|key| usage.get(*key).and_then(Value::as_u64))
        .fold(0u64, u64::saturating_add)
    });

    let mut entries = Vec::new();
    match message.get("content") {
        Some(Value::String(text)) => push_text(&mut entries, &ts, text),
        Some(Value::Array(blocks)) => {
            for block in blocks {
                match block.get("type").and_then(Value::as_str) {
                    Some("text") => {
                        if let Some(text) = block.get("text").and_then(Value::as_str) {
                            push_text(&mut entries, &ts, text);
                        }
                    }
                    Some("tool_use") => entries.push(Entry {
                        ts: ts.clone(),
                        kind: EntryKind::ToolUse {
                            name: block
                                .get("name")
                                .and_then(Value::as_str)
                                .unwrap_or("?")
                                .to_string(),
                            detail: tool_detail(block.get("input")),
                        },
                        text: String::new(),
                    }),
                    _ => {}
                }
            }
        }
        _ => {}
    }
    (entries, tokens)
}

fn push_text(entries: &mut Vec<Entry>, ts: &str, text: &str) {
    let text = truncate(&collapse(text), TEXT_MAX);
    if !text.is_empty() {
        entries.push(Entry {
            ts: ts.to_string(),
            kind: EntryKind::Text,
            text,
        });
    }
}

/// `input.description`, else `input.command`, else `input.file_path`.
fn tool_detail(input: Option<&Value>) -> String {
    let Some(input) = input else {
        return String::new();
    };
    ["description", "command", "file_path"]
        .iter()
        .filter_map(|key| input.get(*key).and_then(Value::as_str))
        .map(collapse)
        .find(|s| !s.is_empty())
        .map(|s| truncate(&s, DETAIL_MAX))
        .unwrap_or_default()
}

fn collapse(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// At most `max` characters, the last replaced by `…` when cut.
pub(crate) fn truncate(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        return text.to_string();
    }
    let mut out: String = text.chars().take(max.saturating_sub(1)).collect();
    out.push('…');
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use std::path::Path;

    fn temp_dir(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("glimpse-transcript-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("temp dir");
        dir
    }

    fn text_line(ts: &str, text: &str) -> String {
        serde_json::json!({
            "type": "assistant",
            "timestamp": ts,
            "message": {"role": "assistant", "content": [{"type": "text", "text": text}]}
        })
        .to_string()
            + "\n"
    }

    fn tool_line(name: &str, input: Value) -> String {
        serde_json::json!({
            "type": "assistant",
            "timestamp": "2026-09-28T11:05:00Z",
            "message": {"content": [
                {"type": "thinking", "thinking": "hidden"},
                {"type": "tool_use", "id": "t", "name": name, "input": input}
            ], "usage": {"input_tokens": 10, "cache_read_input_tokens": 1000, "output_tokens": 5}}
        })
        .to_string()
            + "\n"
    }

    fn append(path: &Path, text: &str) {
        std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .expect("open")
            .write_all(text.as_bytes())
            .expect("append");
    }

    fn texts(tail: &TailState) -> Vec<&str> {
        tail.entries.iter().map(|e| e.text.as_str()).collect()
    }

    #[test]
    fn refresh_reads_only_the_bytes_past_the_offset() {
        let root = temp_dir("incremental");
        let path = root.join("agent.jsonl");
        let first = text_line("2026-09-28T11:04:30Z", "one");
        let second = text_line("2026-09-28T11:04:31Z", "two");
        append(&path, &first);
        append(&path, &second);

        let mut tail = TailState::within(path.to_str().unwrap(), Some(root.clone()));
        assert!(tail.refresh());
        assert_eq!(texts(&tail), ["one", "two"]);
        assert_eq!(tail.offset, (first.len() + second.len()) as u64);
        assert!(!tail.refresh(), "nothing new, nothing changed");

        // Rewrite the consumed prefix in place at the same length: a tail that
        // re-read from the start would pick up "ONE"/"TWO".
        let third = text_line("2026-09-28T11:04:32Z", "three");
        let rewritten = first.replace("one", "ONE") + &second.replace("two", "TWO") + &third;
        std::fs::write(&path, &rewritten).expect("rewrite");
        assert!(tail.refresh());
        assert_eq!(texts(&tail), ["one", "two", "three"]);
        assert_eq!(tail.offset, rewritten.len() as u64);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_partial_last_line_is_held_back_until_its_newline_lands() {
        let root = temp_dir("partial");
        let path = root.join("agent.jsonl");
        let first = text_line("2026-09-28T11:04:30Z", "whole");
        let second = text_line("2026-09-28T11:04:31Z", "split");
        let (head, rest) = second.split_at(second.len() / 2);
        append(&path, &first);
        append(&path, head);

        let mut tail = TailState::within(path.to_str().unwrap(), Some(root.clone()));
        tail.refresh();
        assert_eq!(texts(&tail), ["whole"]);
        assert_eq!(tail.offset, first.len() as u64);

        append(&path, rest);
        assert!(tail.refresh());
        assert_eq!(texts(&tail), ["whole", "split"]);
        assert_eq!(tail.offset, (first.len() + second.len()) as u64);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_path_outside_the_root_is_rejected_and_never_read() {
        let base = temp_dir("outside");
        let root = base.join("claude");
        let other = base.join("other");
        std::fs::create_dir_all(&root).expect("root");
        std::fs::create_dir_all(&other).expect("other");
        let path = other.join("agent.jsonl");
        append(&path, &text_line("2026-09-28T11:04:30Z", "secret"));

        let mut tail = TailState::within(path.to_str().unwrap(), Some(root.clone()));
        assert!(!tail.refresh());
        assert!(tail.rejected);
        assert!(tail.entries.is_empty());
        assert_eq!(tail.offset, 0);

        // A traversal that starts inside the root is caught after canonicalising.
        let sneaky = root.join("..").join("other").join("agent.jsonl");
        let mut tail = TailState::within(sneaky.to_str().unwrap(), Some(root.clone()));
        assert!(!tail.refresh());
        assert!(tail.rejected);
        assert!(tail.entries.is_empty());

        let mut rootless = TailState::within(path.to_str().unwrap(), None);
        assert!(!rootless.refresh());
        assert!(rootless.rejected);
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn a_relative_transcript_path_is_tailed() {
        let root = temp_dir("relative");
        let session = "0b7c4a1e-5d2f-4c3b-9a8e-1f2d3c4b5a69";
        let dir = root
            .join("projects")
            .join("-some-other-launch-dir")
            .join(session)
            .join("subagents");
        std::fs::create_dir_all(&dir).expect("session dir");
        let path = dir.join("agent-a1.jsonl");
        append(&path, &text_line("2026-09-28T11:04:30Z", "first"));

        let stored = format!("{session}/subagents/agent-a1.jsonl");
        let mut tail = TailState::within(&stored, Some(root.clone()));
        assert!(tail.refresh());
        assert!(!tail.rejected);
        assert_eq!(texts(&tail), ["first"]);
        assert_eq!(tail.view().path, stored, "the panel keeps the stored form");

        append(&path, &text_line("2026-09-28T11:04:31Z", "second"));
        assert!(tail.refresh());
        assert_eq!(texts(&tail), ["first", "second"]);
        assert!(!tail.refresh(), "nothing new, nothing changed");

        // A relative path that climbs out is never joined, so nothing is read.
        let mut climbing = TailState::within("../outside/agent.jsonl", Some(root.clone()));
        assert!(!climbing.refresh());
        assert!(climbing.entries.is_empty());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_relative_codex_row_resolves_into_the_codex_home_and_is_rejected() {
        let base = temp_dir("codex");
        let root = base.join("claude");
        let codex = base.join("codex");
        let day = codex.join("sessions").join("2026").join("09").join("29");
        std::fs::create_dir_all(&root).expect("root");
        std::fs::create_dir_all(&day).expect("day dir");
        append(
            &day.join("rollout-t1.jsonl"),
            &text_line("2026-09-29T10:00:00Z", "codex"),
        );
        let stored = "sessions/2026/09/29/rollout-t1.jsonl";
        let homes = TranscriptHomes {
            codex_home: Some(codex.clone()),
            ..TranscriptHomes::default()
        };

        let mut tail =
            TailState::within(stored, Some(root.clone())).with_homes("codex", homes.clone());
        assert!(!tail.refresh());
        assert!(tail.rejected, "the rollout sits outside the Claude dir");
        assert!(tail.entries.is_empty());

        // Read as a Claude row, the same path names nothing: an empty panel.
        let mut claude =
            TailState::within(stored, Some(root.clone())).with_homes("claude-code", homes);
        assert!(!claude.refresh());
        assert!(!claude.rejected);

        // Retargeting to the same path under another harness starts over.
        claude.retarget(&TailTarget {
            harness: "codex".to_string(),
            path: stored.to_string(),
        });
        assert!(!claude.refresh());
        assert!(claude.rejected);
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn a_first_read_takes_only_the_last_window_from_a_line_boundary() {
        let root = temp_dir("window");
        let path = root.join("agent.jsonl");
        let mut body = String::new();
        let mut n = 0;
        while body.len() as u64 <= 3 * READ_MAX {
            body += &text_line(
                "2026-09-28T11:04:30Z",
                &format!("line {n:05} padding padding"),
            );
            n += 1;
        }
        std::fs::write(&path, &body).expect("write");

        let mut tail = TailState::within(path.to_str().unwrap(), Some(root.clone()));
        tail.refresh();
        assert_eq!(tail.offset, body.len() as u64);
        let last = format!("line {:05} padding padding", n - 1);
        assert_eq!(
            tail.entries.last().map(|e| e.text.as_str()),
            Some(last.as_str())
        );
        assert!(tail.entries.len() <= KEEP_ENTRIES);
        let first_kept = format!("line {:05} padding padding", n - KEEP_ENTRIES);
        assert_eq!(tail.entries[0].text, first_kept);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_truncated_file_starts_the_tail_over() {
        let root = temp_dir("truncated");
        let path = root.join("agent.jsonl");
        append(&path, &text_line("2026-09-28T11:04:30Z", "old one"));
        append(&path, &text_line("2026-09-28T11:04:31Z", "old two"));
        let mut tail = TailState::within(path.to_str().unwrap(), Some(root.clone()));
        tail.refresh();

        std::fs::write(&path, text_line("2026-09-28T11:05:00Z", "new")).expect("replace");
        assert!(tail.refresh());
        assert_eq!(texts(&tail), ["new"]);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn tool_detail_prefers_description_then_command_then_file_path() {
        let (entries, tokens) = parse_line(
            tool_line(
                "Bash",
                serde_json::json!({"command": "cargo test", "description": "Run the tests"}),
            )
            .trim_end(),
        );
        assert_eq!(tokens, Some(1015));
        assert_eq!(
            entries,
            [Entry {
                ts: "2026-09-28T11:05:00Z".to_string(),
                kind: EntryKind::ToolUse {
                    name: "Bash".to_string(),
                    detail: "Run the tests".to_string(),
                },
                text: String::new(),
            }]
        );

        let detail = |input: Value| match &parse_line(tool_line("T", input).trim_end()).0[0].kind {
            EntryKind::ToolUse { detail, .. } => detail.clone(),
            EntryKind::Text => panic!("a tool call"),
        };
        assert_eq!(
            detail(serde_json::json!({"command": "ls  -la\n"})),
            "ls -la"
        );
        assert_eq!(
            detail(serde_json::json!({"file_path": "src/a.rs"})),
            "src/a.rs"
        );
        assert_eq!(detail(serde_json::json!({"pattern": "x"})), "");
        let long = detail(serde_json::json!({"command": "x".repeat(200)}));
        assert_eq!(long.chars().count(), DETAIL_MAX);
        assert!(long.ends_with('…'));
    }

    #[test]
    fn non_assistant_lines_give_no_entries() {
        let user =
            serde_json::json!({"type": "user", "message": {"content": "an \"assistant\" word"}})
                .to_string();
        assert!(parse_line(&user).0.is_empty());
        assert!(parse_line("{not json \"assistant\"").0.is_empty());
    }
}
