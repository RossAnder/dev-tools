Status: done — transcript_path is stored relative and resolved through one public tomlctl helper

```toml run-note
files_touched = [
  "tomlctl/src/agents/transcript.rs",
  "tomlctl/src/agents/mod.rs",
  "tomlctl/src/agents/record.rs",
  "tomlctl/src/agents/correlate.rs",
  "tomlctl/src/agents/schema.rs",
  "tomlctl/src/lib.rs",
  "tomlctl/src/review/catalogue.rs",
  "tomlctl/tests/agents_record.rs",
  "claude/skills/tomlctl/references/agents.md",
]

[[deviations]]
what = "reap's mtime_of closure now takes (Harness, &str) instead of &str, and record() delegates to a private record_in(…, TranscriptHomes) so tests inject the Claude config dir and Codex home"
why = "a relative Codex value and a relative Claude value resolve against different homes, so the reaper needs the row's harness. Without an injectable home, a unit test could only reach the Codex home through std::env::set_var, which the constraints forbid"
means = "detail: reap and idle resolve through the helper"

[[deviations]]
what = "a Codex rollout that canonicalises outside $CODEX_HOME is still stored absolute, and so are a Claude transcript and root that cannot be relativised"
why = "the outcome requires that every row still resolves. An absolute fallback keeps such a row readable through the legacy branch instead of recording an empty path"
means = ""

[[deviations]]
what = "the resolver API is TranscriptResolver::new(TranscriptHomes, Option<repo_root>) / ::from_env(Option<&Path>) with resolve(harness: &str, stored) -> Option<PathBuf>. Re-exported from lib.rs along with claude_dir_from, codex_home_from and encode_project_dir"
why = "the detail left the shape open. The harness is a store-vocabulary string, so glimpse (task 18) can pass a snapshot row's harness field without the crate-private Harness enum. A Mutex-held per-session cache keeps the resolver Sync for glimpse's threads"
means = ""

[[deviations]]
what = "the project-dir encoder does not reproduce Claude Code's over-200-unit truncation and hash suffix"
why = "the session-id scan already covers it, and notes/transcript-paths.md names the scan as the authority"
means = ""

[[checks]]
command = "tomlctl plan task-check --slug trustworthy-flow-runs --task 17"
result = "pass"
```

## What changed

- `tomlctl/src/agents/transcript.rs` (new): `claude_dir_from` is moved here from `review/catalogue.rs`, unchanged and now public. It adds `codex_home_from`, copied from glimpse/src/setup.rs: empty counts as unset, and USERPROFILE is tried before HOME. `encode_project_dir` maps every UTF-16 unit outside [A-Za-z0-9] to `-`. `relative_to` and `stored_form` give the write side. `TranscriptHomes` and `TranscriptResolver` give the read side:
  - An absolute value passes through without touching the disk. That covers `/…`, `\…` and a drive letter.
  - A relative value whose parts include an empty part, `.`, `..`, a backslash or a colon resolves to nothing.
  - A Codex value is joined to the Codex home.
  - A Claude value is tried under `projects/<encoded repo root>/`, then under the cached project dir for its session, then by scanning `projects/*/` for `<session_id>/`, and the hit is cached.
  - A relative value that resolves to no existing file gives `None`.
  - Unit tests cover the encoder, both home functions, the encoded hit, the scan and its cache, absolute passthrough, refusal of climbing paths, Codex resolution and the absolute fallback.
- `correlate.rs`: `subagent_transcript` now returns the canonical transcript together with its canonical session root. Its tests are updated to match.
- `record.rs`:
  - The writer stores `stored_form(root, path)`, which gives `<session>/subagents/[workflows/<run>/]agent-<id>.jsonl` for Claude and the path relative to the Codex home for Codex.
  - The idle branch and the reap closure resolve through one `TranscriptResolver` built per event. A row that does not resolve is skipped.
  - In the tests, the reap closures are updated, the Claude record tests assert the relative form, and a new test, `a_codex_transcript_path_is_relative_to_codex_home`, injects the Codex home.
- `schema.rs`: the doc on the `transcript_path` field is updated.
- `lib.rs`: re-exports the resolver API for glimpse.
- `review/catalogue.rs`: `claude_dir` now calls `agents::transcript::claude_dir_from`. The duplicate function and its test are removed; the test moved to transcript.rs.
- `tests/agents_record.rs`:
  - `record_with` sets `CLAUDE_CONFIG_DIR` to the fake tree, worked out from the payload's `transcript_path`, so a child process never scans the real `~/.claude`.
  - New `a_recorded_transcript_path_is_relative`.
  - New `a_relative_transcript_row_is_reaped_and_read_on_idle`. On idle, a retasked teammate's new task id is read through the resolved path. Then the subagent's transcript mtime is set two hours back, and the next start reaps it.
- `agents.md`: the tracked-with-the-flow paragraph, the store example, the `transcript_path` field row, the reaping rule and the idle-transcript sentence now describe the relative form and how it resolves.
- `tomlctl/tests/output_options.rs` was not edited. Its fixture records an agent and asserts nothing about the path, and its checks passed.

## Checks

This run restarted from the earlier attempt's edits, which were complete; nothing further was edited. The task check now exits 0 with 15 passes, covering all four accept checks, the format check and clippy. The earlier attempt's one failure, the reference line-ceiling test on a sibling's `plan-engine.md`, no longer occurs.

I edited one line of agents.md with `sed -i` (an anchor fix) instead of the Edit tool. The file is still LF-only UTF-8, and the diff touches only that line.
