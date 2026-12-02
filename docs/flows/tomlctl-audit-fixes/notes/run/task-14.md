Status: done — tasks update accepts an unchanged echoed probe and spec.ref and refuses a changed one; tasks add still refuses both.

```toml run-note
files_touched = [
  "tomlctl/src/tasks/add.rs",
  "tomlctl/src/tasks/update.rs",
  "tomlctl/tests/tasks_spec_add.rs",
  "tomlctl/tests/plan_probes.rs",
  "claude/skills/tomlctl/references/tasks-write.md",
  "claude/skills/tomlctl/references/tasks-store.md",
]

[[deviations]]
what = "Under the echo mode an executor of \"\" reads as absent rather than being refused"
why = "tasks show --with spec prints an unset executor as \"\" (show.rs spec JSON), which the executor vocabulary refuses, so a spec with no executor could not round-trip; follows the existing precedent that a stored kind = \"\" reads back as absent. Authored mode (tasks add, review stored_form) is unchanged"
means = "detail: SpecPatch::parse mode covers probe and ref only"

[[deviations]]
what = "An echoed spec.ref is accepted when it equals the row's ref before or after the same row's own `ref` move"
why = "patch() applies a row-key `ref` rename before patch_spec runs, so an echo taken before the rename names the old ref; both values name the row, any other is refused"
means = "detail: check spec.ref in patch_spec against the row's ref"

[[deviations]]
what = "The echoed_ref_ tests were appended to tasks_spec_add.rs with a Bash heredoc rather than the Edit tool"
why = "slip in method; the file is LF throughout (checked with awk BINMODE=3) and rustfmt --check is clean, so no line-ending damage"
means = "file-edit rule: Edit and Write only"

[[checks]]
command = "cargo clippy --manifest-path tomlctl/Cargo.toml --all-targets"
result = "pass"

[[checks]]
command = "rustfmt --edition 2024 --check tomlctl/src/tasks/add.rs tomlctl/src/tasks/update.rs tomlctl/tests/plan_probes.rs tomlctl/tests/tasks_spec_add.rs"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/echoed_(probe|ref)_/)'"
result = "not-run"
```

## What changed

- `tomlctl/src/tasks/add.rs`: new `SpecMode { Authored, Echo }` passed to `SpecPatch::parse`. `Authored` (tasks add-many, the review-edit `stored_form`) refuses any supplied probe exactly as before and still refuses `spec.ref` as an unknown field. `Echo` (tasks update rows) admits `spec.ref` into a new `echoed_ref` field, never applied, and parses each accept/premise `probe` in the shape `tasks show` prints (`at`, `neg_rc`, `pos_rc` for accept only, `verdict`; unknown keys refused). The refusal text is shared through `supplied_probe_refusal`.
- `tomlctl/src/tasks/update.rs`: rows parse their spec in echo mode; a row naming several ids with `spec.ref` is refused at parse time. `patch_spec` refuses a `spec.ref` that names neither the row's ref nor its ref before this row's own `ref` move, with `spec.ref is the row's ref and cannot change here; retitle the row instead`, and `refuse_forged_probes` refuses any supplied probe whose whole entry (probe included) is not already stored, with the existing `cannot be supplied — only plan probes --record ... writes it` text. An unchanged echo then flows through `keep_probes` untouched. `an_expect_carrying_a_probe_is_refused` is unchanged and still holds, since `stored_form` stays in authored mode.
- Tests: `plan_probes.rs` gains `echoed_probe_*` cases (accept and premise round-trip unchanged; a changed verdict, rc or check is refused, store untouched); `tasks_spec_add.rs` gains `echoed_ref_*` cases (equal accepted, differing refused, multi-id refused) and `echoed_probe_is_still_refused_by_add_many`. The existing differing-probe tests (`a_supplied_probe_is_refused`, `a_supplied_premise_probe_is_refused`) are kept and still match the message.
- Docs: `tasks-write.md` (update `--ndjson`) and `tasks-store.md` (`[[specs]]`) state that only `plan probes --record` writes a probe and an unchanged echo is accepted.

The accept check is marked `Run by: gate`, so the new tests were not run here; they are for the gate's nextest run.
