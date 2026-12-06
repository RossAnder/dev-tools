Status: done — a granted writes item may now target the three declared project configs despite a sidecar, and the copy refreshes that sidecar

```toml run-note
files_touched = [
  "tomlctl/src/plan/holders.rs",
  "tomlctl/src/plan/request.rs",
  "tomlctl/tests/plan_request.rs",
  "claude/skills/tomlctl/references/plan-request.md",
]

[[deviations]]
what = "Did not run the detail's `cargo nextest run ... -E 'test(/^plan_request::writes_/)'`; the three new integration tests are unrun"
why = "The accept check is `Run by: gate` with `Writes build: yes`, and the worker procedure forbids running gate checks that build the shared `it` binary while siblings edit the tree; the milestone gate runs them"
means = "Detail: before returning run the plan_request::writes_ nextest filter"

[[deviations]]
what = "The copy rewrites the sidecar from the staged bytes with `io::write_sidecar_for`, after `integrity::refuse_crlf_stamp`, rather than calling `integrity::refresh_sidecar` on the written file"
why = "The bytes are already in hand, and checking CRLF in `stage_write` refuses the batch before any target is written; the sidecar's prior bytes are kept so a failed batch restores it too"
means = "the integrity helper the other writers use"

[[checks]]
command = "rustfmt --edition 2024 --check tomlctl/src/plan/holders.rs tomlctl/tests/plan_request.rs; rustfmt --edition 2024 --check < tomlctl/src/plan/request.rs"
result = "pass"

[[checks]]
command = "cargo clippy --manifest-path tomlctl/Cargo.toml --all-targets"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- plan::holders plan::request"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-tests=fail -E 'test(/^plan_request::writes_declared_config_/)'"
result = "not-run"
```

## What changed

- `tomlctl/src/plan/holders.rs`: a `DECLARED_CONFIGS` const beside `TOMLCTL_STORES` lists `.claude/ui-capture.toml`, `.claude/generated.toml` and `.claude/gates.toml`. `unwritable` skips the sidecar-beside-it clause only when the folded key is one of those three; a target that is itself a `.sha256`, a store path, and every other sidecar-carrying file stay refused.
- `tomlctl/src/plan/request.rs`: `StagedWrite` keeps the target's sidecar prior bytes. `stage_write` reads them and, when a sidecar exists, refuses CRLF `.toml` content before any write. `apply_staged` writes each target then its sidecar (only when one existed), and on failure restores every touched target and sidecar, the failing one included.
- `tomlctl/tests/plan_request.rs`: `writes_declared_config_with_a_sidecar_is_granted_and_its_sidecar_refreshed` (all three, sidecar checked against a SHA-256 computed in the test), `writes_declared_config_without_a_sidecar_gains_none`, `writes_declared_config_leaves_every_other_sidecar_carrying_target_refused` (a review-v2 ledger with a sidecar, `.claude/gates.toml.sha256`, a flow store, the backlog).
- `claude/skills/tomlctl/references/plan-request.md`: rule 3 names the three exceptions, and the copy paragraph says the sidecar is rewritten when present.

The clippy warning in `tomlctl/src/io.rs` predates this task and names no file it holds. The new integration tests compile under clippy `--all-targets` but were not run; the gate's full nextest run covers them.
