Status: done — plan-store.md now says stamp 8 also applies to a request carrying a writes item

```toml run-note
files_touched = ["claude/skills/tomlctl/references/plan-store.md"]

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "not-run"
```

## What changed

plan-store.md line 218: the stamp sentence now reads "...with `scope = "narrow"` or a `[[request]]` with a `writes` item."

The dispatch test check did not compile. The errors were in tomlctl/src/gate/run.rs (`os::CONTAINER` not found), which a sibling task is editing. I recorded it and did not repair it. The edit is documentation only.
