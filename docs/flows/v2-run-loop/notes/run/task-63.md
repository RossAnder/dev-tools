Status: done — patch_milestone now prunes gate_reruns and gate_locks to the surviving gates when gates are replaced or cleared

```toml run-note
files_touched = ["tomlctl/src/plan/milestone.rs"]

[[checks]]
command = "cargo clippy --manifest-path tomlctl/Cargo.toml"
result = "pass"

[[checks]]
command = "rustfmt --edition 2024 --check < tomlctl/src/plan/milestone.rs"
result = "pass"
```

## What changed

`tomlctl/src/plan/milestone.rs`: in `patch_milestone`, when `patch.gates` is set and no explicit `gate_reruns` / `gate_locks` are given, entries whose gate is no longer in `spec.gates` are dropped, and a change entry is pushed when the list shrinks. `gate_probes` was left alone (the finding's optional part). The accept check is the gate's and was not run.
