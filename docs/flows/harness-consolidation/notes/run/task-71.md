Status: done — the review store is written and required at version 3, and the review modules and help strings use the plain names

```toml run-note
files_touched = [
  "tomlctl/src/review/store.rs",
  "tomlctl/src/review/fields.rs",
  "tomlctl/src/review/stats.rs",
  "tomlctl/src/review/runs.rs",
  "tomlctl/src/review/digest.rs",
  "tomlctl/src/review/query.rs",
  "tomlctl/src/review/catalogue.rs",
  "tomlctl/src/review/catalogue_cmd.rs",
  "tomlctl/src/review/mod.rs",
  "tomlctl/src/review/bounds.rs",
  "tomlctl/src/review/apply.rs",
  "tomlctl/src/cli/types/review.rs",
  "tomlctl/src/cli/types/shared.rs",
  "tomlctl/src/review/escalation.rs",
  "tomlctl/src/review/settle.rs",
  "tomlctl/src/plan/store.rs",
  "tomlctl/src/review/tier.rs",
]

[[deviations]]
what = "review/store.rs writes its own refusal message, in the same words as tasks/schema.rs's unmigrated(), instead of using tomlctl::layout's UNMIGRATED_MESSAGE"
why = "layout's message says the .claude/layout.toml stamp is missing, which is the wrong reason for a store at an old version in a stamped repo. The tasks store made the same choice. Both messages name cargo xtask migrate"
means = "detail: refused with tomlctl::layout's refusal message naming cargo xtask migrate"

[[deviations]]
what = "A store with no schema_version is refused the same way as one at an older version"
why = "this matches the tasks store's required version. Every store the old binary wrote carries the key, so only fixtures and hand-made files lack it"
means = ""

[[deviations]]
what = "mutate_minting seeds a missing store at SCHEMA_VERSION by overriding the version in the shared io::schema_seed"
why = "schema_seed stamps version 1, which from_toml now refuses, so the first review write would otherwise fail on its own seed"
means = ""

[[deviations]]
what = "The run start --command help is built at runtime from layout::REVIEW_COMMANDS.join(\"|\"), and the flag still accepts any value"
why = "a value_parser over REVIEW_COMMANDS would reject command names that skill docs still show, and command_lint would fail until those docs are rewritten"
means = ""

[[deviations]]
what = "The tasks fixtures in apply.rs and tier.rs are set to schema_version 8, alongside the review fixtures' move to 3"
why = "the tasks store now requires version 8, so these review tests would otherwise fail on their tasks fixture"
means = ""

[[tangential]]
kind = "debt"
area = "tomlctl/src/review"
summary = "Prose such as 'a v2 flow' (meaning a flow with plan.toml) remains in the review/mod.rs verb help, apply.rs, add.rs, tier.rs, query.rs and fields.rs, and add::v2_plan keeps its name"
why = "it is not an old layout name, but with v1 gone the 'v2' qualifier no longer means anything"

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 71"
result = "pass"
```

## What changed

- `review/store.rs`: `SCHEMA_VERSION = 3` is written on every store and is the only version read. An older or missing version is refused with a message naming `cargo xtask migrate`, and a newer one still says to upgrade tomlctl. `holds_v2_rows` and `BASE_SCHEMA_VERSION` are removed. `Store::default` uses 3, and a new store is seeded at 3. The new test `only_the_required_version_reads_and_every_store_writes_it` replaces the version-two test. The fixtures are at 3 and use `STORE_FILE`, `SCOPE_DIR` and `RUNS_DIR`. The doc comments give the plain paths.
- `review/query.rs`: the worked-example paths are built under `layout::METHOD_SKILL_DIR`.
- `review/runs.rs`: the `--command` help comes from `layout::REVIEW_COMMANDS`, and the `--builtin` help says `review-lenses`.
- `review/stats.rs`, `digest.rs`, `catalogue_cmd.rs`, `catalogue.rs`, `mod.rs`, `bounds.rs`, `fields.rs`, `cli/types/review.rs`, `cli/types/shared.rs`: the help strings and doc comments give the plain names. The `stats` and `fields` fixtures are at version 3, and the `stats` label uses `REVIEW_STORE_FILE`.
- `review/apply.rs`: the review fixture is at 3 and is written to `REVIEW_STORE_FILE`. The tasks fixture is at 8.
- `review/escalation.rs`, `review/settle.rs`, `plan/store.rs`: one review fixture each is moved to `schema_version = 3`.
- `review/tier.rs`: the tasks fixture is at 8. The parsed review fixture in `stamp_freezes_a_tier_and_skips_an_unreadable_store` now opens with `schema_version = 3`. The plan fixture's `schema_version = 1` is the plan store's version and is unchanged.

This run continued an earlier attempt that failed on fixtures in files it did not hold. The replan added `tier.rs` to this task. Tasks 69 and 70 had already moved the fixtures in `reproduce.rs` and `reconcile.rs` to 3. With the `tier.rs` fixture fixed, the task check passes all 22 checks.
