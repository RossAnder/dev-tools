Status: done — both audits ask the runner module whether a run is narrowed, on every stack; per-task check allowed; copied transcript calls read once

```toml run-note
files_touched = [
  "tomlctl/src/agents/audit.rs",
  "tomlctl/src/plan/run_report.rs",
  "tomlctl/tests/agents_audit.rs",
  "tomlctl/tests/plan_run_records.rs",
  "claude/skills/tomlctl/references/agents.md",
  "claude/skills/tomlctl/references/plan-run.md",
]

[[deviations]]
what = "The runner module answers which runner a command runs and its selection words (recognise), but not whether that selection names tests. The rule that a selection names a test lives in agents/audit.rs (names_tests, with a short list of valued flags whose value names no test: --test, --skip, --shard, --exclude, -m, --filter-not-*, a filterset with no test()). A cargo test run must also hold --lib, and a pytest run may name a .py file, which recognise keeps as a scope path."
why = "Recognised.selection is Some for selections that are not narrow by name, such as --lib alone, --skip x, --shard 1/2, -E 'package(x)', and --filter-not-class. Reading it as 'narrowed' would have let whole-suite runs through and broken the existing breach cases. narrows() is the strict proof translation: it returns None for libtest and for vitest -t, so it cannot answer the audit's question. Putting a predicate into gate/runner/ would have needed mod.rs and every adapter file, none of which this task holds."
means = "D4: every caller takes its runner facts from gate::runner"

[[deviations]]
what = "A wrapped command a [[gate]] entry declares is judged by recompiling the entry's match regex (Gate.pattern), taking the words after the match minus one leading --, prefixing the runner's own direct head (for example 'vitest run' for runner vitest), and recognising that with an empty config."
why = "recognise() leaves selection None for a configured entry, so a wrapped run has no selection to read. Re-reading the tail as the runner's own arguments lets the adapter drop its run-control flags. A raw word test would count '--reporter verbose' as a test name."
means = "the design's 'ask the runner module'"

[[deviations]]
what = "One existing unit case in run_report.rs changed from --filterset=test(x) to '--filterset=test(x)'"
why = "Unquoted parentheses are a shell syntax error, and the runner lexer treats them as operators. The case was not a command a shell could run."
means = ""

[[tangential]]
kind = "debt"
area = "tomlctl/src/gate/runner/mod.rs"
summary = "Whether a recognised run's selection names tests (as opposed to picking a target, a shard or an exclusion) is decided in agents/audit.rs names_tests rather than by each adapter"
why = "Per D4 the flag lists belong beside each adapter's own flag table. An adapter method such as names_tests(&Recognised) would remove the duplicated lists in audit.rs."

[[tangential]]
kind = "bug"
area = "tomlctl/src/gate/runner/report.rs"
summary = "parse_report has no arm for ReportFormat::Console, so the shared tree's tomlctl lib fails with E0004 and nothing that builds tomlctl can run"
why = "Tasks 3, 5 and 6 already reported this. It still blocks the milestone gate until an arm is added."

[[checks]]
command = "cargo clippy --manifest-path tomlctl/Cargo.toml --all-targets (shared tree)"
result = "fail"

[[checks]]
command = "cargo clippy --all-targets (scratch copy of tomlctl, separate target dir, report.rs given a Console arm)"
result = "pass"

[[checks]]
command = "rustfmt --edition 2024 --check on the four edited .rs files"
result = "pass"

[[checks]]
command = "cargo nextest run --no-tests=fail -E 'test(/^agents_audit::/) | test(/^plan_run_records::narrow_test_/) | test(/agents::audit::tests/) | test(/plan::run_report::tests/) | test(/^plan_run_records::report_include_audit/)' (scratch copy)"
result = "pass"

[[checks]]
command = "cargo test --lib -- cli::dispatch::tests (scratch copy)"
result = "fail"

[[checks]]
command = "bash scripts/verify-shared-blocks.sh (shared tree)"
result = "pass"
```

## Cause of the duplicate audit lines

`bash_commands` in `agents/audit.rs` read every `tool_use` in every JSON line of a transcript.
Claude Code transcripts also hold `api-request-blob` lines, and each one carries the request sent
to the API, which replays earlier assistant turns and their tool calls. I counted this over this
repo's local subagent transcripts. Of 5,589 Bash `tool_use` entries, 2,216 repeated an `id` already
seen in the same file, and every repeat was an `assistant` line followed by one or more
`api-request-blob` lines. No `id` appeared in two files. The fix reads a call once per transcript,
keyed on its `id` and command. Two separate calls of the same command still give two rows.

## What changed

- `tomlctl/src/agents/audit.rs`:
  - New `worker_run(command, config)`: true for a `tomlctl plan task-check` call, or for a test run
    that `gate::runner::recognise` recognises and whose selection names tests.
  - Wrapped commands are read through their `[[gate]]` entry.
  - New `load_config(root)` loads `.claude/gates.toml` with the gates config loader. A missing file
    gives an empty config; a malformed one is refused with `kind=validation`.
  - With the default patterns, `rows` skips any match whose text from the match onwards is a
    worker's own run. `matching` gained an `exempt` argument for this.
  - Calls are deduplicated by `id` and command.
  - New unit test over the stacks.
- `tomlctl/src/plan/run_report.rs`:
  - `narrow_test` now delegates to `audit::worker_run`. The cargo-only word parsers are removed.
  - The audit loads the gates config from the repo root and holds it in `Allowed`.
  - A narrowed run is still listed in the report, as `allowed`; a whole run stays a breach.
- `tomlctl/tests/agents_audit.rs`, three new `narrow_` cases:
  - narrowed vitest, pytest, dotnet and cargo runs, plus the task-check call, are allowed, while
    the whole and sharded runs and the `--filter-not` run are flagged;
  - copied transcript lines are reported once;
  - a wrapped `npm test` run declared by a `[[gate]]` entry is allowed only with the config present.
  - The long-command case in `audit_reports_a_bun_suite_and_cuts_long_commands` now puts its
    300-character tail after `&&`. Otherwise `bun test xxx…` would be a narrowed run.
- `tomlctl/tests/plan_run_records.rs`, two `narrow_test_` cases:
  - allowed and breach verdicts across the stacks, with a task-check call recorded nowhere;
  - a wrapped command that follows the gates config.
- `claude/skills/tomlctl/references/agents.md`: the `agents audit` section describes the
  single-read rule, the worker-run exemption, the narrowed-run rule and the gates config.
- `claude/skills/tomlctl/references/plan-run.md`: the `audit` bullet points at that rule in place
  of the cargo-only one.

## Checks

The shared tree's tomlctl lib does not compile. `gate/runner/report.rs` `parse_report` has no arm
for `ReportFormat::Console`, a file this task does not hold, and tasks 3, 5 and 6 reported the same
error. To check my own work I copied `tomlctl/` to a cache directory outside the repo and added a
`Console => Ok(Vec::new())` arm there only. I built that copy with its own target dir, so the shared
build lock was never taken. On the copy:

- clippy over all targets was clean in my files. Its one warning is in `io.rs`.
- All 32 tests in the audit filter set passed. That covers both accept checks' filters, plus the
  audit and run-report unit tests and the existing `report_include_audit*` cases.

On the copy, the dispatch tests passed 55 of 56. The one failure, `blocks_verify_agrees_with_shell_gate`,
comes from the copy not being a git checkout: the shell verifier fails there with `cd: null
directory`. In the shared tree, `bash scripts/verify-shared-blocks.sh` reports parity OK.

I did not run the accept checks in the shared tree. They are marked `Run by: gate`, and the tree
does not build. The copy has since been deleted.
