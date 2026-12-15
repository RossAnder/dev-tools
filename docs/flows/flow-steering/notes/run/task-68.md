Status: done — the report's audit neither matches nor stores a file heredoc's body, and stores at most a 200-character window per command

```toml run-note
files_touched = ["tomlctl/src/plan/run_report.rs", "tomlctl/src/agents/audit.rs", "tomlctl/tests/plan_run_records.rs", "claude/skills/tomlctl/references/plan-run.md"]

[[deviations]]
what = "`agents audit` itself still matches and prints a command whose file heredoc mentions a build; only `plan run report --include audit` drops the body before matching"
why = "Dropping it there too would make claude/skills/tomlctl/references/agents.md incomplete, and that file is outside this task's files. It would also hide heredoc text from the `--pattern` audit that looks for a worker ruling its own request. `agents audit` stores nothing and already cuts its rows."
means = "none: a choice the spec left open"

[[deviations]]
what = "a breach is windowed around the first segment that makes it a breach, not around the first pattern match"
why = "A long command can open with an allowed narrow test and breach later, so a window on the first match would show only the allowed part beside a breach verdict"
means = "none: a choice the spec left open"

[[deviations]]
what = "a shell behind `timeout`, `time`, `nice` or `env` now counts as reading its heredoc as commands"
why = "A body that is dropped is no longer matched at all, so `timeout 60 bash <<EOF` would have gone unreported"
means = "none: a choice the spec left open"

[[tangential]]
kind = "debt"
area = "tomlctl/src/agents/audit.rs"
summary = "`agents audit`, which the implement drain reads, still reports a command whose file heredoc only mentions a build, while the report no longer does"
why = "The drain and the report can list different commands for one run, and the orchestrator reads the false leads by hand"
proposal = "Pass the heredoc reader to `matching` from `rows` when the default patterns are used, keep given `--pattern`s on the whole command, and say so in agents.md"

[[tangential]]
kind = "defect"
area = "tomlctl/src/plan/run_report.rs"
summary = "`feeds_shell` knows a shell only as the first word of a pipeline part, so `(bash <<EOF`, `then bash <<EOF`, `exec bash <<EOF` and `sudo bash <<EOF` are read as file content"
why = "Commands in such a body are not reported; before this change they were reported as allowed"
proposal = "Skip leading shell keywords, grouping characters, `exec` and `sudo` before looking up the interpreter"

[[checks]]
command = "tomlctl plan task-check --slug flow-steering --task 68"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^plan::run_report::tests/) | test(/^agents::audit::tests/) | test(/^agents_audit::/) | test(/^plan_run_records::.*(audit|narrow_test)/)'"
result = "pass"
```

## What changed

- `tomlctl/src/plan/run_report.rs`: the heredoc reader runs on each command before it is matched. The
  verdict is judged on what is left, and the stored text is an excerpt of that. The ref is still taken
  over the whole command, so it does not change. `split_segments` keeps each segment's position so the
  excerpt can be centred on the breaching one. A command that loses no heredoc body and fits 200
  characters is stored exactly as before.
- `tomlctl/src/agents/audit.rs`: `matching` takes a function applied to each command before matching,
  and returns the form it matched beside the whole command. `agents audit` passes the command unchanged,
  so its output is the same.
- `tomlctl/tests/plan_run_records.rs`: the accept test covers a file-only heredoc, a file heredoc
  followed by a build, a shell heredoc, a late build and a late gate command in a long line, the refs and
  the stored text.
- `claude/skills/tomlctl/references/plan-run.md`: describes the dropped body, the window, the ref, and
  that a text override matches the text as stored.

Entries already stored are not touched. An override by text of a command over 200 characters must now
quote the stored, cut text; an override by `ref` is unaffected.

The first task check call reported its lint, narrow and accept checks as noise: a running sibling's edit
to `tomlctl/src/backlog/relate.rs` did not compile yet. The second call, after that edit landed, passed
all six checks. The second command above ran 49 tests.
