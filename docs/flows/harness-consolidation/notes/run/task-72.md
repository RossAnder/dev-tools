Status: done — tomlctl::migrate_support exposes store writers, verifiers, the open-run probe, abandon and the stamp writer

```toml run-note
files_touched = ["tomlctl/src/migrate_support.rs", "tomlctl/src/lib.rs", "tomlctl/src/review/mod.rs"]

[[deviations]]
what = "Entry points take the root plus a slug (or a ReviewStoreAt flow/scope enum) rather than a raw store path, and derive the path from tomlctl's own names"
why = "The detail asks them to take the repo root explicitly; deriving the path validates the slug and scope so no write lands outside the store directories, and keeps xtask from spelling the new file names"
means = "detail: entry points taking the repo root"

[[deviations]]
what = "abandon_runs verifies plan.toml against its sidecar before writing when a sidecar exists, and closes every open row of one step (as plan run abandon does); xtask loops over open_runs to abandon each"
why = "Re-digesting a store whose sidecar disagrees would launder an integrity failure the migration reports as a blocker"
means = "detail: abandon one with a given reason"

[[deviations]]
what = "Abandoning does not refresh the implement progress feed that plan run abandon refreshes"
why = "The feed lives in the run directory the migration renames, and its compute path reads stores through the checked readers, which refuse an unstamped repo"
means = "reproduce run_abandon's effect through the plan schema"

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 72"
result = "pass"

[[checks]]
command = "rustfmt --edition 2024 --check < tomlctl/src/review/mod.rs"
result = "pass"
```

## What changed

- `tomlctl/src/migrate_support.rs` (new, `pub mod` in `lib.rs`): `write_tasks_store` and `write_review_store` parse a transformed `toml::Value` with the schema's `from_toml`, refuse it (tagged parse, nothing written) when the schema does, write `to_toml` of the parsed store through `write_toml_with_sidecar` under the store lock, and re-read it with `verify_integrity` plus a parse. `verify_tasks_store`, `verify_review_store`, `verify_plan_store` and a bare `verify_integrity` serve the blocker check and the final verify. `open_runs` reports a flow's unfinished `[[run]]` rows (none when there is no plan.toml); `abandon_runs` closes a step's open rows with `outcome = abandoned` and the reason, restamps `last_updated` and re-verifies; `write_layout_stamp` writes `.claude/layout.toml`. Path helpers `tasks_store_path`, `review_store_path`, `plan_store_path` are public. Nothing reads through `read_doc`/`read_toml`/`mutate_doc`, so none of it hits the layout refusal. No old layout name appears.
- `tomlctl/src/lib.rs`: the `pub mod migrate_support;` line and the header comment naming it.
- `tomlctl/src/review/mod.rs` (granted under request Q17, path p1 `granted`): `from_toml` and `to_toml` added to the existing `pub(crate) use store::{...}` line.
- Unit tests cover a tasks round trip, a review round trip at a flow and a scope, refused malformed values writing nothing, a tampered store failing verification, slug/scope escapes, open-run reporting, abandoning, refusal on a sidecar mismatch, and the stamp lifting the refusal.

Not provided: an unfinished-review-run probe; task 73 can read review stores itself or ask for one.
