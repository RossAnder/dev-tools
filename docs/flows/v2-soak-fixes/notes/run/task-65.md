Status: done — cargo workspace_root now parses Cargo.toml and accepts an ancestor only when it owns the member

```toml run-note
files_touched = ["tomlctl/src/gate/runner/cargo.rs", "tomlctl/src/gate/runner/mod.rs"]

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 65"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- gate::runner::tests::path_scope"
result = "pass"
```

## What changed
- cargo.rs: `workspace_root` parses each candidate Cargo.toml as TOML (handles `[workspace] # comment` and dotted headers), accepts the dir when it is the member itself, or when `workspace.members` globs match the member and no `workspace.exclude` entry covers it; otherwise it keeps climbing and the caller falls back to the member's own dir.
- mod.rs: new test `path_scope_gives_an_excluded_cargo_member_its_own_root`.

The row status was not set via tomlctl before the work; it is set to done at the end.
