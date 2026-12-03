Status: done — milestones carry gate_reruns, gate_locks, base_links and base_copies, set by plan milestone add/update and stamped schema_version 6

```toml run-note
files_touched = [
  "tomlctl/src/tasks/schema.rs",
  "tomlctl/src/tasks/milestones.rs",
  "tomlctl/src/plan/milestone.rs",
  "tomlctl/src/cli/types/plan.rs",
  "tomlctl/tests/plan_milestone.rs",
  "claude/skills/tomlctl/references/plan.md",
  "claude/skills/tomlctl/references/tasks-store.md",
  "tomlctl/src/plan/lane.rs",
]

[[deviations]]
what = "--gate-lock, --base-link and --base-copy refuse an empty or absolute path, or one with a `..` part; --gate-rerun refuses a second template for the same gate; a repeated lock pair or base path is refused"
why = "the base tree and gate reap act on these paths under the repository root, so a path that escapes the root should be refused when it is stored. One template per gate keeps the narrow rerun unambiguous. The design does not cover these refusals. Each can be loosened later, and none changes what a valid call stores."
means = "design/gate.md#milestone-gate-metadata (silent on path validation and duplicates)"

[[deviations]]
what = "requested and edited tomlctl/src/plan/lane.rs (request Q1, path item p1, granted)"
why = "its test helper builds a MilestoneSpec field by field, so lib tests stop compiling unless the four new fields are set there"
means = "Touch no file outside this task's files"

[[tangential]]
kind = "debt"
area = "claude/skills/tomlctl/references/tasks-store.md"
summary = "the `milestones` JSON projection row (the reads table near the end) lists id, gates, elaboration, defer_reason, after, gate_probes only; it already omitted external_gates, ui_*, baseline_* and ui, and now omits the four gate metadata fields too"
why = "a reader of that projection doc may expect fields the projection does not print, or the projection may need to grow; whichever way it goes, the doc should match the code"

[[checks]]
command = "cargo clippy --manifest-path tomlctl/Cargo.toml"
result = "pass"

[[checks]]
command = "rustfmt --edition 2024 --check (schema.rs, milestones.rs, plan/milestone.rs, cli/types/plan.rs, plan/lane.rs, tests/plan_milestone.rs)"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests tasks::schema::tests::milestone_gate_metadata"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-tests=fail -E 'test(/^plan_milestone::gate_meta_/)'"
result = "not-run"
```

## What changed

- `tomlctl/src/tasks/schema.rs`: the new `GateRerun {gate, rerun}` and `GateLock {gate, lock}` structs, and four fields on `MilestoneSpec`. A shared `gate_pairs` reader and `gate_pairs_value` writer handle the two table arrays. Each field is written only when it is non-empty, so a row without them round-trips byte for byte. `SCHEMA_VERSION` is now 6, with `V5_SCHEMA_VERSION = 5`. The new `holds_v6_keys` sits beside `holds_v5_keys` and drives the stamp, and every lower stamp is unchanged. The existing v5 unit test now stamps `V5_SCHEMA_VERSION`. A new unit test, `milestone_gate_metadata_raises_the_stamp_to_version_6`, covers the new stamp.
- `tomlctl/src/plan/milestone.rs`: the four flags are parsed (`<gate> :: <value>` split at the first ` :: `, the same separator as `--gate-probe`). Validation happens on add and in the update patch. A rerun or lock that names a gate the milestone lacks is refused with the `--gate-probe` message shape (``names `X`, which is no gate of milestone `A` ``). On update, each flag replaces its whole list. Audited stores get a `[[changes]]` row per field, with compact JSON. The "nothing to update" guard and its message include the new flags.
- `tomlctl/src/cli/types/plan.rs`: adds `--gate-rerun`, `--gate-lock`, `--base-link` and `--base-copy` to both arg structs.
- `tomlctl/src/tasks/milestones.rs` and `tomlctl/src/plan/lane.rs` (the latter granted by request Q1): test-helper struct literals get the new fields, set to empty.
- `tomlctl/tests/plan_milestone.rs`: four tests named `gate_meta_`:
  - add stores each flag and stamps version 6
  - update replaces each list and leaves absent flags alone
  - an unknown gate or a bad value is refused, on add and on update, and nothing is written
  - an old row round-trips with its old stamp (2)
- References: `plan.md` documents the flags under add and update, the audit field list and the stamp note (which now also mentions version 5). `tasks-store.md` documents the four fields beside `gate_probes` and the version 6 and 5 stamp rule in the `schema_version` row.

The gate-owned accept check (`plan_milestone::gate_meta_`) writes the build, so I did not run it; the gate runs it. The integration tests are written to the existing helpers' conventions. Their logic matches the code as built, but they have not been executed.
