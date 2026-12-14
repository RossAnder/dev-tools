Status: done — the review tests use the plain names, review store v3, tasks schema 8 with milestones, and stamped sandboxes; with task 108's seed fix in place, the task check passes

```toml run-note
files_touched = [
  "tomlctl/tests/review_add.rs",
  "tomlctl/tests/review_anchor.rs",
  "tomlctl/tests/review_apply.rs",
  "tomlctl/tests/review_ceiling.rs",
  "tomlctl/tests/review_cells.rs",
  "tomlctl/tests/review_cover.rs",
  "tomlctl/tests/review_digest.rs",
  "tomlctl/tests/review_finish.rs",
  "tomlctl/tests/review_harness.rs",
  "tomlctl/tests/review_plan_records.rs",
  "tomlctl/tests/review_query.rs",
  "tomlctl/tests/review_reconcile.rs",
  "tomlctl/tests/review_replay.rs",
  "tomlctl/tests/fixtures/review_replay/u3/tracked.txt",
  "tomlctl/tests/fixtures/review_replay/u3/run.toml",
  "tomlctl/tests/fixtures/review_replay/u5/tracked.txt",
]

[[deviations]]
what = "In the u3 replay fixture, the v2 command files take their plain names (claude/commands/implement.md, optimise.md, review-plan.md, review.md, plan.md, apply.md), and the four v1 command lines that already held implement.md, optimise.md, review-plan.md and review.md are dropped"
why = "Renaming them without the drop would list the same path twice. The tracked-count assertion would then fail, and the snapshot would describe a tree that cannot exist. The v1 files are cut in the renamed tree anyway"
means = "survey-1 section 0 rename map"

[[deviations]]
what = "In the u3 fixture, the historical slug review-v2-first-run-repairs becomes review-first-run-repairs. Three lumina paths with checkpoint in their names (an ADR, a migration and a test) are renamed to milestone. Other historical v2 slugs, such as v2-apply and review-system-v2, are kept"
why = "The accept check rejects review-v2 and checkpoint anywhere in the fixture. These are anonymised fixture paths, not real flow slugs, so README D18 does not apply. Routing reads extensions and directories, so each file keeps its kind"
means = "survey-1 section 0 rename map"

[[deviations]]
what = "Both replay fixtures now track .claude/layout.toml, and Replay::of re-stamps the sandbox after it writes the empty tracked files"
why = "The stamped sandbox adds the stamp to git, which broke the every-path-is-tracked count. The replay also seeds a review store, so the repository must be stamped. Without the re-stamp, the loop's empty write would overwrite the stamp"
means = "stamp every temp repo that seeds flow data"

[[deviations]]
what = "Store paths built with join now go through the tests/common helpers (scope_review_store_path, flow_review_store_path, flow_tasks_path, flow_dir, TASKS_SCHEMA_VERSION, and tomlctl::layout for the runs dir and the lens dir). Four relative-path string constants keep their literal form under the plain names, because they are also stored values or CLI arguments: STORE, REVIEW_STORE, PROPOSE_OUT and REPORT"
why = "REVIEW_STORE is written into [[finding_links]].store, and PROPOSE_OUT and REPORT are passed to the CLI and compared as relative paths. A helper returns an absolute PathBuf, which would change what those tests assert"
means = "through tests/common's helpers where a test builds a path"

[[deviations]]
what = "review_cover's seed_flow parameter v2 is renamed with_plan, and two test functions drop _v2_ from their names"
why = "The outcome says these tests name no old name. This renames identifiers only and changes no assertion"
means = ""

[[tangential]]
kind = "debt"
area = "tomlctl/src/io.rs"
summary = "SCHEMA_SEEDED_FLOW_FILES and SCHEMA_SEEDED_LEDGER_DIRS still list the v1 stores (execution-record.toml, review-ledger.toml, optimise-findings.toml, plan-review-findings.toml and the reviews, optimise-findings and plan-review-findings dirs)"
why = "Those stores are cut. The list should name only the stores that remain, each with its own required version"

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 97"
result = "pass"
```

## What changed

This is the second attempt. The first attempt's edits were still in the tree, and this run kept them unchanged. That attempt failed because `plan open` seeded the tasks store at `schema_version = 1`. Task 108 has since changed `tomlctl/src/io.rs` to seed it at `tasks::schema::SCHEMA_VERSION`. With that fix in place, the task check passed on its first call (16 checks, none failed), with no further edits. The 28 `review_apply` and `review_plan_records` failures are gone, and the accept grep passes.

Every edit changes names, seeded shapes or stamps only. No assertion's meaning changed.

- `review_add.rs`, `review_anchor.rs`, `review_ceiling.rs`, `review_cover.rs`, `review_digest.rs`, `review_finish.rs`, `review_harness.rs`, `review_query.rs`: the scope store path is `scope_review_store_path` (`.claude/review/t.toml`). Seeded review stores are at `schema_version = 3`. Run rows and `--command` use `review` or `review-plan`. The temp catalogue directory is `review-lenses`.
- `review_query.rs`: method reference paths name `skills/review-method/`, and the lens dir is `skills/review-lenses`. The pack path is `.review-runs/...`. The flow-mode store is `flow_review_store_path`.
- `review_cells.rs`, `review_digest.rs`: `.review-runs/` paths, and the symlink tests link `tomlctl::layout::REVIEW_RUNS_DIR`. The plan-executor test seeds its tasks store at `TASKS_SCHEMA_VERSION` with a `milestone` key.
- `review_apply.rs`, `review_plan_records.rs`: the store const is `.../review.toml`. The tasks add-many records carry `milestone = "A"`. The review store is at version 3, with `review-plan`.
- `review_reconcile.rs`: the tasks store is at schema 8 with no `[policy]`. `[[checkpoints]]` becomes `[[milestones]]`, with `milestone = "A"` on each row. The review store is at version 3 under `.claude/review/t.toml`.
- `review_replay.rs` and the fixtures: the live catalogue comes from `claude/skills/<LENS_SKILL_DIR>`. The store is at version 3 under the scope helper, and the sandbox is re-stamped after the fixture files are written. In `u3/tracked.txt` and `u3/run.toml`, the engine, method and lens dirs, the commands, the Workflows, the link scripts and the per-flow `review.toml` take their plain names, as the deviations above describe.
