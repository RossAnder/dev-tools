Status: done — all sixteen modules are on the plain names, the stamp and schema 8, and the task check now passes now that a freshly opened flow's tasks.toml is seeded at version 8

```toml run-note
files_touched = [
    "tomlctl/tests/agent_contract.rs",
    "tomlctl/tests/agents_record.rs",
    "tomlctl/tests/backlog_reconcile.rs",
    "tomlctl/tests/flow_active.rs",
    "tomlctl/tests/flow_doctor.rs",
    "tomlctl/tests/flow_list.rs",
    "tomlctl/tests/flow_resolve.rs",
    "tomlctl/tests/flow_tracking.rs",
    "tomlctl/tests/flow_tracking_e2e.rs",
    "tomlctl/tests/inputs.rs",
]

[[deviations]]
what = "Each file's own root constructor (make_root / fresh_root) gets one common::stamp_layout call. The tempdir roots are not swapped for common::sandbox()"
why = "sandbox() also canonicalises the root, writes a .gitignore and copies a git template. Any of these could change what the flow_list, flow_resolve, flow_doctor and flow_active assertions see. A stamp alone changes only what the refusal needs"
means = "stamp every temp repo these tests seed with flow data"

[[deviations]]
what = "backlog_reconcile.rs: tasks_toml loses its slug parameter and plan_path key. It now builds on common::tasks_store_head(&[\"A\"]), and each row carries milestone = \"A\""
why = "plan_path is a key that schema 8 strips, and the slug was used only for it"
means = "move any seeded tasks store to schema_version 8 with [[milestones]] and the milestone key"

[[deviations]]
what = "flow_doctor.rs: the slugs v1-flow and v2-flow became planless-flow and planned-flow. flow_tracking.rs gains one assertion that the local-mode exclude block holds /.claude/layout.toml"
why = "The slugs named the old generations, not anything the test asserts. The action asks for the exclude-block pattern explicitly"
means = "only names, seeded shapes and stamps"

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 102"
result = "pass"
```

## What changed

This is a restart. The first attempt's edits were still in the tree and are kept unchanged. That attempt failed only because `plan open` seeded a new flow's tasks.toml at `schema_version = 1`. That defect is now fixed in the code under test: `io::seed_doc_for` seeds tasks.toml at `tasks::schema::SCHEMA_VERSION`, and task 108 is done. With the fix in place, the task check passes all 19 checks, including both `flow_tracking_e2e` tests and the rg accept check.

- `agent_contract.rs`: the two `tasks add-many` tests stamp their tempdir, and `EMPTY_TASKS` is at schema_version 8. The stdin-sentinel test uses `common::scope_review_store_path` (`.claude/review/t.toml`) with the stamp, review store version 3 and `command = "review"`.
- `agents_record.rs`: `flow()` seeds `common::tasks_store_head(&[])`, and the dispatch ledger line names `review.toml`.
- `backlog_reconcile.rs`: the seeded tasks stores use the schema-8 shape (see the deviations above).
- `flow_list.rs`, `flow_resolve.rs`, `flow_doctor.rs`, `flow_active.rs`: each root constructor writes the layout stamp. In `flow_doctor.rs`, `EMPTY_STORE` is at version 8, the tampered-store test reuses it, and the slugs are renamed.
- `flow_tracking_e2e.rs`: the run dirs are `.implement-runs/` and `.review-runs/`, the task record uses `milestone = "A"`, the catalogue dir comes from `tomlctl::layout::LENS_SKILL_DIR`, the test passes `--command review`, and the written-path list names `review.toml`.
- `flow_tracking.rs`: one added assertion that the local exclude block holds `/.claude/layout.toml`.
- `inputs.rs`: the refused question's author is `implement`.
- `agents_audit`, `backlog_edit`, `backlog_read`, `backlog_write`, `store_guard` and `integrity_guards` needed no change: none of them seeds flow data in an unstamped root or names an old name.
