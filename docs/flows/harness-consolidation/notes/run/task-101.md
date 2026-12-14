Status: done — the tasks and gate test families seed schema 8 stores with merged milestones and plain run-dir names, and the unread fixtures are deleted

```toml run-note
files_touched = [
    "tomlctl/tests/tasks_audit.rs",
    "tomlctl/tests/tasks_finding_links.rs",
    "tomlctl/tests/tasks_graph.rs",
    "tomlctl/tests/tasks_read.rs",
    "tomlctl/tests/tasks_snapshot.rs",
    "tomlctl/tests/tasks_spec_add.rs",
    "tomlctl/tests/tasks_write.rs",
    "tomlctl/tests/gate_replay.rs",
    "tomlctl/tests/gate_run_list.rs",
    "tomlctl/tests/fixtures/gate_replay/tasks.toml",
    "tomlctl/tests/fixtures/tasks/house-plan.md",
    "tomlctl/tests/fixtures/tasks/house-plan.rendered.md",
    "tomlctl/tests/fixtures/tasks/house-plan-sections.md",
    "tomlctl/tests/fixtures/tasks/house-plan.tasks.toml",
    "tomlctl/tests/fixtures/render/context.toml",
    "tomlctl/tests/fixtures/render/execution-record.toml",
    "tomlctl/tests/fixtures/render/PROGRESS-LOG.md",
    "tomlctl/tests/fixtures/render/render-fixture-plan.md",
    "tomlctl/tests/fixtures/context.toml",
    "tomlctl/tests/fixtures/ledger.toml",
]

[[deviations]]
what = "Three tests that only exercised cut v1 features were deleted or trimmed: tasks_read's a_stamped_row_shows_the_plan_values_its_patch_replaced and tasks_write's a_removal_reports_the_import_override_fields_it_pruned (both [[import_overrides]]) were deleted. The plan/orphan-row expectation was dropped from four tasks_graph check assertions, because last_import_refs and that class no longer exist in the source"
why = "The schema 8 reader drops import_overrides and last_import_refs, and no code raises plan/orphan-row any more. A test of a cut feature cannot pass, and no renamed form of it exists. Every other assertion in those tests is kept"
means = "change no assertion's meaning; only names, seeded shapes and stamps"

[[deviations]]
what = "Assertions on the stored schema_version (2, 3, 4 or 1 for the old v1/v2 marks) now expect common::TASKS_SCHEMA_VERSION. Tests named for a version bump or the v1/v2 mark were renamed to say the version is kept, for example accept_look_states_round_trip_at_the_store_version and a_plain_batch_writes_no_side_tables"
why = "The store has one version, 8, and to_toml always writes it. The old per-feature version ladder is gone, so the only true assertion left is that the version is the single supported one"
means = "change no assertion's meaning; only names, seeded shapes and stamps"

[[deviations]]
what = "Fields that no longer exist were swapped for live ones of the same kind: deps_note set on an audited row becomes detail; the accepted-fields message check looks for coupling instead of deps_note; the --template body field is {detail} instead of {acceptance}; the snapshot's unread-file test writes the flow review store instead of execution-record.toml; a_plain_batch_writes_no_side_tables no longer lists milestones, since the seeded store now holds one; the remove envelope loses pruned_override_fields"
why = "Each assertion keeps its point (an audited prose field, the accepted-set listing, a body field in a template, a file the snapshot does not fingerprint, no empty side table written), and the old field is cut from the schema, the CLI or the envelope"
means = "change no assertion's meaning; only names, seeded shapes and stamps"

[[deviations]]
what = "In list_fields_and_the_milestone_are_audited the expected trail order moved milestone between files and needs"
why = "The change list is sorted by field name (update.rs sorts changed), so the renamed field sorts differently. The set of entries is unchanged"
means = ""

[[deviations]]
what = "tasks_snapshot's merged fixture puts milestone A's gates and gate_probes on the [[milestones]] row that also carries its rationale, through a full_store() builder, instead of appending a second [[milestones]] A table"
why = "The merged shape holds one row per milestone id. Appending a second A row would duplicate the id"
means = "move seeded tasks stores to schema_version 8 with [[milestones]]"

[[tangential]]
kind = "debt"
area = "tomlctl/.gitattributes"
summary = "It still pins tests/fixtures/render/* and tests/fixtures/tasks/* to LF for the golden tests, but both fixture directories are now deleted"
why = "Dead attributes lines describing golden tests that no longer exist. They should go with the next edit to that file"

[[tangential]]
kind = "debt"
area = "tomlctl/tests/fixtures/review_replay/u3/tracked.txt"
summary = "The u3 replay snapshot still lists tests/fixtures/context.toml, ledger.toml, render/* and tasks/house-plan*, which this task deleted"
why = "It is an invented-tree fixture, so nothing fails. But it now describes files the real tree no longer has, which a later refresh of the fixture should drop"

[[tangential]]
kind = "debt"
area = "tomlctl/src/tasks/store.rs"
summary = "is_v2_flow and its doc comment still name the v2 flow concept, and tasks_audit's plan.toml tests still exercise it, now under 'planned flow' names"
why = "Every flow is now a plan flow, so the predicate's name and doc are an old name the code rows did not rename"

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 101"
result = "pass"
```

## What changed

Every edit changes names, seeded shapes or stamps, apart from the deviations above.

- `tasks_graph.rs`, `tasks_read.rs`, `tasks_snapshot.rs`, `tasks_audit.rs`, `tasks_finding_links.rs`, `tasks_spec_add.rs`, `tasks_write.rs`: each seeded store is now `schema_version = 8`. Each one drops `plan_path`, `last_import_refs`, `[policy]`, `deps_note` and `acceptance`, turns `[[checkpoints]]` into `[[milestones]]`, and uses the `milestone` row key. `--checkpoint` becomes `--milestone` in `closure`, `add` and `update`, and the closure output key is `milestone`. The snapshot group list is read as `milestone_groups`, and the removal trail and summary key order read `milestone`. Finding-link stores point at `.claude/review/<scope>.toml`. Test names and helpers that said v1, v2 or checkpoint were renamed: `mark_v2` became `mark_planned`, and `v2_store` / `V2_TABLES` became `full_store` / `SIDE_TABLES`.
- `gate_replay.rs`: the runs dir is `.implement-runs/gate-replay`. The sandbox `.gitignore` takes its name from `tomlctl::layout::IMPLEMENT_RUNS_DIR`, and the rows helper filters on `milestone`.
- `gate_run_list.rs`: the seeded store is at `TASKS_SCHEMA_VERSION`, with `milestones` and `milestone`. The flow dir comes from `common::flow_dir`. The run dir and build lock sit under `layout::IMPLEMENT_RUNS_DIR`.
- `fixtures/gate_replay/tasks.toml`: now schema 8. Each `[[checkpoints]]` rationale moved onto the `[[milestones]]` row with the same id, and rows use `milestone`.
- Deleted `fixtures/tasks/`, `fixtures/render/`, `fixtures/context.toml` and `fixtures/ledger.toml`. No test or source file reads them: I searched `tomlctl/tests`, `tomlctl/src`, `glimpse` and `xtask` for their names.

Every sandbox here comes from `common::sandbox()`, which writes the layout stamp. The `gate_run_list` `setup()` tempdirs stay unstamped, because they seed no flow store.

The task check passed in full on its first run: format on all nine files, workspace clippy, the accept grep, and the narrow nextest run over the nine modules (c12). The accept grep still names `tomlctl/tests/fixtures/tasks`, which this task deleted. `rg` reports the missing path, and the negated check still passes.
