Status: done — audit entries carry a short ref an override row can name, and plan run start records transcript directories the report reads

```toml run-note
files_touched = [
  "tomlctl/src/agents/audit.rs",
  "tomlctl/src/plan/run_report.rs",
  "tomlctl/src/plan/records.rs",
  "tomlctl/src/plan/schema.rs",
  "tomlctl/src/cli/types/plan.rs",
  "claude/skills/tomlctl/references/plan-run.md",
  "tomlctl/src/plan/lane.rs",
  "tomlctl/tests/plan_run_records.rs",
]

[[deviations]]
what = "A ref override row may leave out `text`: the entry then keeps its `<agent>: <command>` and takes `— allowed` when the row's needs_person is false, `— breach` otherwise. A row with both ref and text matches by ref and takes the row's text. Any override, by ref or by text, keeps the built entry's ref."
why = "The detail says a row names one or the other, but a replaced entry still needs text. Two other options were weighed: keep text required on every row, which brings back most of the byte-for-byte burden, or leave the computed text unchanged, which would show a stale verdict beside needs_person false."
means = "detail: an override row carries ref beside text and names one or the other"

[[deviations]]
what = "The ref goes on the stored report entry as a new `ref` key, omitted while empty. `recorded` prints it only when the entry has one. `agents audit` output is unchanged."
why = "The user needs to see the ref to name it. Changing `agents audit` rows would break the exact-envelope tests in tomlctl/tests/agents_audit.rs, and the task covers the report's audit rows."
means = "action: give each audit row a ref"

[[deviations]]
what = "--transcript-dir values are stored absolute (resolved against the working directory, forward slashes on Windows), duplicates are dropped, and an empty value is refused"
why = "A relative directory would resolve against whatever directory the later report runs from"
means = ""

[[tangential]]
kind = "debt"
area = "claude/skills/tomlctl/references/plan-store.md"
summary = "The plan-store reference documents the run row's keys and report entry keys, but it does not yet list the new run-row `transcript_dirs` or the report entry `ref`"
why = "The store schema reference will drift from what tomlctl writes"

[[tangential]]
kind = "question"
area = "tomlctl/src/plan/records.rs"
summary = "transcript_dirs stores absolute local paths, typically under the user's Claude config directory, in plan.toml, which is committed when flow stores are tracked"
why = "Committed flow stores in a public repository would then hold machine-local home-directory paths"

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 8"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-fail-fast -E 'test(/^plan_run_records::(report|narrow|a_report)/) | test(/plan::schema::tests::a_r/) | test(/plan::lane::tests/) | test(/plan::run_report::tests/)'"
result = "pass"
```

## What changed

- `tomlctl/src/agents/audit.rs`: adds `short_ref(agent, command)`, which returns `<agent>:` followed by the first 8 lowercase hex of the SHA-256 of the whitespace-collapsed command. A unit test covers it.
- `tomlctl/src/plan/schema.rs`: adds `Run.transcript_dirs` (TOML `transcript_dirs`, omitted while empty) and `ReportEntry.ref` (TOML `ref`, omitted while empty), with their codecs and round-trip tests. No schema version bump, following the `store_digest` precedent.
- `tomlctl/src/plan/records.rs`: `plan run start` stores `--transcript-dir` values. It refuses them on a step that is not `implement:` (the same rule as `--store-digest`) and refuses an empty value.
- `tomlctl/src/cli/types/plan.rs`: adds `--transcript-dir` (repeatable) to `PlanRunStartArgs` and updates the help text for `--transcripts` and `--ndjson` on report.
- `tomlctl/src/plan/run_report.rs`:
  - Built audit entries now carry `ref`.
  - Input rows accept a `ref` key, on `audit` rows only.
  - `merge` overrides by ref first and refuses an unknown ref with a validation error naming the line. Nothing is written in that case.
  - Overrides by text still work.
  - With `--include audit` and no `--transcripts`, the report reads the `transcript_dirs` of the milestone's latest implement run that was not skipped. Audit computation moved inside `store::mutate` so the plan is read once.
- `claude/skills/tomlctl/references/plan-run.md`: documents `--transcript-dir`, the run row's `transcript_dirs`, the ref format, ref overrides, and the optional `ref` in `recorded`.
- `tomlctl/src/plan/lane.rs` (granted under request Q3, p1): adds `transcript_dirs: Vec::new()` to its three test `Run` literals.
- `tomlctl/tests/plan_run_records.rs` (granted under Q3, p2):
  - The exact-envelope expectation for the cd-prefixed audit test now includes `ref`.
  - New end-to-end tests: a ref override replaces its row, and an unknown ref is refused with the store unchanged; the report reads the directories recorded by `plan run start`; `--transcript-dir` is refused off an implement step.

## Request

Q3: p1 `tomlctl/src/plan/lane.rs` granted; p2 `tomlctl/tests/plan_run_records.rs` granted.

## Checks

This run restarted from the earlier attempt with its edits in place and made no further code edits. The task check now exits 0: 11 checks passed and 1 was fixed (the formatter reformatted `tomlctl/tests/plan_run_records.rs`). The earlier attempt's one failure was `skills::skill_references_under_line_ceiling` on a sibling's `claude/skills/tomlctl/references/backlog.md`, and that has since cleared. The earlier attempt also ran by hand the 66 tests around the touched code (the report tests, schema, lane and run_report units); all passed.
