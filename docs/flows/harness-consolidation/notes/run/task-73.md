Status: done — cargo xtask migrate <folder> discovers flow-using repos, classifies them and prints the per-repo report, writing nothing

```toml run-note
files_touched = ["xtask/src/main.rs", "xtask/Cargo.toml", "xtask/src/migrate/mod.rs", "xtask/src/migrate/discover.rs", "xtask/src/migrate/classify.rs", "xtask/src/migrate/report.rs", "Cargo.lock"]

[[deviations]]
what = "--apply is parsed (with --abandon-open-runs, which requires it) but returns an error saying it is not available in this build"
why = "The apply step is the next task's; parsing the flags now fixes the CLI shape it fills in, and refusing keeps the report-only build from pretending to migrate"
means = "detail: --apply --abandon-open-runs"

[[deviations]]
what = "Two blockers beyond the four the detail names: a rename whose target already exists (a review store, the scope dir, or a clashing entry inside a run dir that already exists), and [[checkpoints]] ids with no [[milestones]] row to merge into; a layout stamp of another version and an unreadable store also block"
why = "Each is a case where the apply step would have to guess or overwrite; blocking is the safe default and easy to relax. A run dir whose new name already exists but holds no clashing entry is reported as a merge, not a blocker"
means = "detail: blockers"

[[deviations]]
what = "Integrity is checked only for stores that carry a sidecar (v2 flow *.toml, scope review stores, backlog, inputs, active-flow); discarded files are skipped"
why = "A store without a sidecar has nothing to verify against; tomlctl's verify_integrity would fail it as missing, blocking repos over files the migration rewrites with fresh sidecars anyway"
means = "detail: an integrity failure"

[[deviations]]
what = "Input records aimed at a v1 ledger (review, optimise, plan-review) and the plansDirectory settings keys are reported in the discard set; settings.json is detected by text match on the key names"
why = "The migration inventory lists both in the discard; xtask has no JSON parser and the detail limits new deps to tomlctl and toml"
means = "detail: discard set"

[[deviations]]
what = "Authored values the D3 strip drops are listed under 'drops authored values' only for non-blank strings and non-empty arrays"
why = "phase_depth and heading_depth integers are importer-derived structure and flooded the dev-tools report with hundreds of lines; the inventory's one real loss is a deps_note string"
means = ""

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 73"
result = "pass"

[[checks]]
command = "./target/debug/xtask migrate /home/ross/Dev/dev-tools"
result = "pass"
```

## What changed

- `xtask/Cargo.toml`: `tomlctl` (path) and `toml` dependencies, `tempfile` as a dev-dependency. `Cargo.lock`: refreshed with `cargo update --workspace --offline`, which only added those three to xtask's entry.
- `xtask/src/main.rs`: a `migrate` task dispatching to `migrate::run`, its usage appended to the usage text, and one header line.
- `xtask/src/migrate/mod.rs`: the old-to-new name map (review store file, scope dir, run dirs, review commands, v1 ledgers, v1 flow files, stripped tasks keys and row fields, checkpoint names, export fields, exclude-block markers, settings keys), each new name taken from `tomlctl::layout`; argument parsing; `run`, which discovers, classifies and prints.
- `xtask/src/migrate/discover.rs`: walks the folder for work trees whose `.git` is a directory and that hold `.claude/flows/`, never entering a found work tree, a symlink, a hidden, `target` or `node_modules` directory; linked worktrees are reported apart.
- `xtask/src/migrate/classify.rs`: `RepoPlan` with `Discard`, `Rename`, `Rewrite` and `Blocker` types for the apply step to consume. A stamped repo is `migrated` and left alone. Flows are v2 iff they hold `plan.toml`. Discards: v1 flow dirs, each v1 flow's `plan_path` and its `.premerge.md`/`.revised.md` siblings (a path escaping the repo is kept and noted), the rest of `docs/plans/` listed as kept, repo-level v1 ledgers, registry entries naming no v2 flow, plan-directory settings, v1-ledger input records, execution records and progress logs in v2 flows. Renames and rewrites: review stores, the scope dir, run dirs (merge when the target exists), the local-mode exclude block, review command and export fields, tasks finding-link paths, the checkpoint merge, the row key rename and the stripped keys. Blockers: open plan runs (via `migrate_support::open_runs`; cleared by `--abandon-open-runs`), unfinished review runs (`finished` missing or empty), dirty or untracked paths it would touch (`git status --porcelain -z` with literal pathspecs), integrity failures (`migrate_support::verify_integrity`), rename clashes, unmatched checkpoints, a foreign stamp version, unreadable stores.
- `xtask/src/migrate/report.rs`: the text report, per repo state (ready, blocked, already migrated), then the counts.

21 unit tests over temp git repos cover each rule; the task check ran them and passed. Run over dev-tools itself, the report shows it blocked by this milestone's open `implement:E` run and the uncommitted flow stores, as expected before the cutover, with no authored values lost.
