Status: done — the seven facts read the same on the task's pages, in the README and in the help, and match the code

```toml run-note
files_touched = [
  "tomlctl/src/cli/types/shared.rs",
  "tomlctl/README.md",
  "claude/skills/tomlctl/references/plan-run.md",
  "claude/skills/tomlctl/references/write.md",
  "claude/skills/tomlctl/references/plan.md",
  "claude/skills/implement-engine/references/drain.md",
]

[[deviations]]
what = "The three `plan run` leaves missing from plan.md's refusal sentence were checked by reading the code, not by running them"
why = "They are store write verbs, which a worker does not run; each goes through `store::load_tasks` and `store::mutate`, and both call `require_plan_store`"
means = "test the three missing ones first"

[[reuse]]
need = "the right account of --strict-integrity"
found = "claude/skills/tomlctl/references/flow.md, Sidecar files"
did = "followed"

[[reuse]]
need = "the list of plan emit leaves"
found = "claude/skills/tomlctl/references/plan-engine.md, plan emit"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 126"
result = "pass"
```

## What changed

- `tomlctl/src/cli/types/shared.rs`: the `--strict-integrity` help says the flag matters only to `json set` and `json unset`, and that a failed sidecar on a TOML write is always an error. Checked against `json::refresh_sidecar_after_write` and the sidecar-first order of `io::write_toml_with_sidecar`.
- `tomlctl/README.md`: the same fact in the integrity flags. The `review_apply` row now says an advisory-tier row carrying `new` is taken under `--user-accepted`, and names question tier as refused, as `review/apply.rs` does.
- `plan-run.md`: condition (f) leaves out a `dropped` milestone, as `is_finished` in `tasks/milestones.rs` does.
- `write.md`: `--verify-integrity` is in the write bundle, with a link to flow.md for the integrity flags; `plan.toml` is among the seeded files in both places. `io::seeded_schema_version` seeds it at 1.
- `plan.md`: the lists of `plan run` and `plan emit` leaves are now the group's name and a link. The refusal sentence says every `plan run` leaf; `visual`, `look` and `duplicates` do refuse a flow with no `plan.toml`. The page is shorter.
- `drain.md`: says which three of its allowances the report's own audit does not know (`allowed_checks` in `plan/run_report.rs`), and that such a row is recorded a breach until an overriding row settles it. The file already held another task's uncommitted edit to the out-of-lane paragraph, left as it was.
