Status: done — plan run report builds audit, handover and ignored-path entries with --include and replaces a re-recorded report

```toml run-note
files_touched = [
  "tomlctl/src/plan/run_report.rs",
  "tomlctl/src/cli/types/plan.rs",
  "tomlctl/src/plan/view.rs",
  "tomlctl/src/plan/commit_paths.rs",
  "tomlctl/src/plan/emit.rs",
  "tomlctl/src/agents/audit.rs",
  "tomlctl/tests/plan_run_records.rs",
  "claude/skills/tomlctl/references/plan-run.md",
]

[[deviations]]
what = "An accept check counts as allowed only when plan emit gate-list does not print it, so a worker's verbatim run of a gate-owned accept check is a breach like a run of a milestone gate"
why = "The detail allows 'an accept check of a row of the milestone' but also says a verbatim gate run is a breach; a gate-owned accept check is in the gate list, so the two rules conflict for it. Alternatives: allow every accept check (a worker running a build-writing gate check would read allowed), or only run_by worker ones (would also refuse covered checks such as the dispatch-test subset that workers are told to run). Excluding the gate list keeps both rules true"
means = "detail: allowed set is every accept check of a row of the milestone"

[[deviations]]
what = "Segments are also split at || and at line breaks, and a segment that is only `cd <dir>` is dropped wherever it sits"
why = "Splitting only at && and ; let `cargo clippy || cargo test` or a multi-line `cargo clippy\\ncargo build` read as `cargo clippy` with extra arguments, so a breach would be classed allowed. A pipe is not split, so `cargo clippy 2>&1 | tail` stays allowed. Reading 'a leading cd' per segment drops a bare cd segment anywhere; it runs nothing"
means = "detail: classify each &&- or ;-separated segment after dropping a leading cd"

[[deviations]]
what = "The audit's gates are the gate list's commands and its held (external) commands"
why = "A worker running an external gate is as much a breach as running a normal one; the gate list helper returns both"
means = "detail: as gates, the milestone's gate commands"

[[deviations]]
what = "Entries order: --ndjson rows that override nothing first, in their order, then the built entries (audit, handovers, ignored), an overriding row taking the built entry's place"
why = "The detail fixes no order; this keeps a plain --ndjson report unchanged and keeps an override where the entry it settles was. Easy to unwind"
means = ""

[[deviations]]
what = "Replace rule compares with started >= at and treats an unreadable time as a later run; audit with no --transcripts and no implement run names the step implement:<milestone> in place of a run id; --transcripts without audit in --include is refused"
why = "Edge cases the detail leaves open; each picks the side that never overwrites a report on a guess and never writes an empty id"
means = ""

[[deviations]]
what = "Two existing report tests changed and the whole test file reformatted with rustfmt"
why = "a_report_keeps_its_entries_with_their_defaults asserted the exact old output, which now gains recorded and replaced; two_reports_are_kept_in_order now starts a later implement run between the calls, since without one the second call is a re-record that replaces. The file carried five unformatted gate-test calls from an earlier task's edit, which would fail the milestone's fmt gate"
means = ""

[[tangential]]
kind = "debt"
area = "tomlctl/src/plan/schema.rs"
summary = "The doc comment on Report still says reports are 'appended, never merged'; a re-record now replaces the newest report"
why = "schema.rs is outside this task's files; the comment misstates the store's behaviour"

[[checks]]
command = "cargo clippy --manifest-path tomlctl/Cargo.toml --all-targets"
result = "pass"

[[checks]]
command = "rustfmt --edition 2024 --check <each edited .rs file>"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^plan_run_records::report_(include|rerecord)_/)'"
result = "not-run"
```

## What changed

- `tomlctl/src/plan/run_report.rs`: `--include audit,handovers,ignored` and `--transcripts <dir>` (repeatable). Audit entries come from `agents::audit::matching` over each directory with the default patterns and the milestone's gate commands, each command classified on its whole text: split into segments, leading `VAR=value` dropped, bare `cd <dir>` segments dropped, allowed when the segments run through allowed checks (milestone accept checks not in the gate list, the dispatch-tests subset, `cargo clippy`, `bun run type-check`), each equal or extended with arguments. Without transcripts the single "not audited" entry is written. Handover entries come from `view::undone_handovers`, ignored entries from `commit_paths::ignored`. `--ndjson` rows override built ones (audit on text without its verdict, others on kind and text). The newest report is replaced when it names the same milestone and no `implement:<milestone>` run started at or after its `at`. Output gains `recorded` and `replaced`. ReportEntry and the kind vocabulary are unchanged. Unit tests cover the classifier and verdict stripping.
- `tomlctl/src/agents/audit.rs`: `matching` returns each matched row with the agent, the whole command and the windowed text; `rows` maps it to its unchanged output.
- `tomlctl/src/plan/view.rs`: `undone_handovers` extracted; `open_items` calls it, output unchanged.
- `tomlctl/src/plan/commit_paths.rs`: the two ignored computations extracted into `work_ignored` / `flow_ignored`, which `run` calls as before, plus `ignored` combining both scopes for the report.
- `tomlctl/src/plan/emit.rs`: `gate_commands` returns the gate list's commands then held ones from `gate_sets`.
- `tomlctl/src/cli/types/plan.rs`: the two new flags on `PlanRunReportArgs`.
- `tomlctl/tests/plan_run_records.rs`: `report_include_*` cases for each include (audit allowed with a cd prefix, a verbatim gate run as breach, an override flipping a breach, no transcripts, transcripts without audit refused, handovers and their override, ignored for both scopes, git-gated) and `report_rerecord_*` cases for replace and for append after a later run.
- `claude/skills/tomlctl/references/plan-run.md`: the 'never replaces' sentence replaced by the replace rule, the two flags, the built entries, the override rule and the new output.

The accept check is marked Run by: gate (it builds), so I did not run it: the new integration tests have only been compiled, through clippy --all-targets, and never executed. The gate's run is the first.
