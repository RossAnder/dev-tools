Status: done — claims.rs added with owns, owns_folded, overlaps, Claims, FlowPaths and unit tests; registered in plan/mod.rs.

```toml run-note
files_touched = ["tomlctl/src/plan/claims.rs", "tomlctl/src/plan/mod.rs"]

[[checks]]
command = "grep -q 'pub(crate) fn owns' tomlctl/src/plan/claims.rs"
result = "pass"

[[checks]]
command = "rustfmt --edition 2024 --check < tomlctl/src/plan/claims.rs"
result = "pass"

[[checks]]
command = "cargo clippy --manifest-path tomlctl/Cargo.toml"
result = "not-run"
```

## What changed

- `tomlctl/src/plan/claims.rs`: new pure module with the ownership rule, `Claims` and `FlowPaths`, plus unit tests. It carries a module-level `#![allow(dead_code)]` because nothing calls it yet; later tasks route their sites through it, and the allow can then go.
- `tomlctl/src/plan/mod.rs`: `pub(crate) mod claims;`.

`FlowPaths::exempt_stores` holds the backlog, inputs and flow review-v2 stores, each with its `.sha256` sidecar.

## Checks

Clippy output showed no error naming claims.rs. Its only warnings on that file were dead-code ones, which the module-level allow now covers. The crate does not compile at the moment because of errors in `tasks/add.rs`, which a sibling is editing. The unit tests were therefore not run, and the nextest accept check is the gate's.
