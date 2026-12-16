Status: done — glimpse resolves stored transcript paths, relative or absolute, through tomlctl's resolver for both the stale check and the activity tail

```toml run-note
files_touched = [
  "glimpse/src/app.rs",
  "glimpse/src/transcript.rs",
  "glimpse/src/config.rs",
  "glimpse/tests/cli.rs",
  "glimpse/tests/fixtures/snapshot.json",
]

[[deviations]]
what = "glimpse/src/runtime.rs is not edited. tail_target still sends the stored string, and TailState resolves it against its confinement root through tomlctl's TranscriptResolver"
why = "the poller's Control::Tail carries a String and lives in source.rs, which this task does not hold. Resolving on the poller side also keeps the scan's file I/O off the UI thread"
means = "detail: call the resolver where glimpse tails a transcript (runtime.rs:378)"

[[deviations]]
what = "the stale check's mtime closure now takes &Agent instead of &str, so transcript_mtime can pass the row's harness to the resolver. One process-wide resolver (a OnceLock in transcript.rs) caches each session's project directory"
why = "a relative Codex row has to resolve against the Codex home, so the harness is needed. App has no repo root, so the resolver gets no root guess and relies on the session-id scan, which the decision names as the authority"
means = ""

[[deviations]]
what = "the claude_dir_from test in config.rs is retargeted to tomlctl::claude_dir_from rather than removed"
why = "it pins the resolution order glimpse's claude_dir relies on, and the detail allowed either choice"
means = ""

[[tangential]]
kind = "debt"
area = "glimpse/src/setup.rs"
summary = "setup.rs keeps its own codex_home_from, identical to tomlctl::codex_home_from"
why = "two copies of the Codex home rule can drift apart"
proposal = "replace setup.rs's codex_home_from and its test with a call to tomlctl::codex_home_from"

[[tangential]]
kind = "question"
area = "glimpse/src/transcript.rs"
summary = "the activity tail resolves every row as a Claude row, so a relative Codex row shows an empty panel, not the 'rejected' state an absolute Codex path gets"
why = "the tail is confined to the Claude config dir either way. Only the panel's wording differs"
proposal = "carry the harness in the tail control (source.rs) when Codex tails are wanted"

[[checks]]
command = "tomlctl plan task-check --slug trustworthy-flow-runs --task 18"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path glimpse/Cargo.toml -E 'test(/stale|transcript|claude_dir|a_hook_start_records|tail/)'"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path glimpse/Cargo.toml -E 'test(/a_hook_start_records/) | test(/^model::/) | test(/activity/)'"
result = "pass"
```

## What changed

- `glimpse/src/transcript.rs`:
  - New `locate(harness, stored)`: a process-wide `tomlctl::TranscriptResolver` over glimpse's `claude_dir()` and `tomlctl::codex_home_from`.
  - `TailState` resolves its stored path against its confinement root with the same resolver. An absolute legacy value passes through unchanged. The canonical-path confinement check then runs on the resolved file, so confinement is unchanged.
  - The accepted canonical file is now kept in place of the `accepted` flag. The no-growth fast path stats that file, not the stored string, which may be relative.
  - New test `a_relative_transcript_path_is_tailed`: a row under a project dir whose name matches no encoding is found by the session scan, tailed incrementally, and keeps its stored form in the view. A relative path that climbs out (`../outside/agent.jsonl`) reads nothing.
- `glimpse/src/app.rs`: `transcript_mtime` resolves through `transcript::locate`. As before, a row that does not resolve has no mtime, so it gets today's stale treatment. `stale_agents`, `recheck_stale` and `refresh_stale_with` take `Fn(&Agent)`.
- `glimpse/src/config.rs`:
  - `claude_dir_from` is removed, and `claude_dir` calls `tomlctl::claude_dir_from` with the same signature, so its callers are unchanged.
  - The doc comment that named `claude_dir_from` is reworded, and the unit test now targets the tomlctl function.
- `glimpse/tests/cli.rs`: the hook test now asserts the recorded row holds `transcript_path = "s1/subagents/agent-a1.jsonl"`. The payload's own `transcript_path` stays absolute, as Claude Code sends it.
- `glimpse/tests/fixtures/snapshot.json`: both agent rows hold the relative form.

## Security

The tail's confinement to the Claude config dir is kept, and nothing can get around it:
- The resolver refuses relative values with empty parts, `.`, `..`, backslashes or colons.
- The resolved file is canonicalised and must start with the canonical root before it is read.
- An absolute value is still checked against the root as before.

## Checks

The first two task-check calls reported only `noise`, from compile errors in sibling files (`tomlctl/src/plan/gate/record.rs`, `verdict.rs`) while those were mid-edit. The first call's workspace clippy passed with these edits. The third call passed all 7 checks, including the accept test.
