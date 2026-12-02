Status: done — commit-paths --for work now stages every changed file under a folder entry, reports it matched, and lists folder-only untracked files

```toml run-note
files_touched = ["tomlctl/src/plan/commit_paths.rs", "tomlctl/tests/plan_commit_paths.rs", "claude/skills/tomlctl/references/plan-engine.md"]

[[deviations]]
what = "Kept a small private struct (renamed FlowCommit) holding a Claims of the two flow dirs plus the exact store files, and the literal pathspecs, built from claims::FlowPaths"
why = "The flow commit still needs a holds test and a pathspec list; FlowPaths gives the directories and the backlog/inputs stores, and Claims gives the ownership test, so the struct only bundles the two products"
means = "replace FlowScope with claims::FlowPaths"

[[deviations]]
what = "Linked review stores get their sidecar name from crate::integrity::sidecar_path rather than a SIDECAR_SUFFIX constant"
why = "FlowPaths exposes the backlog and inputs stores with sidecars but no suffix constant for an arbitrary linked store, and claims.rs is outside this task's files; sidecar_path is the crate's one rule for the name"
means = "the duplicated constants come from FlowPaths"

[[checks]]
command = "cargo clippy --manifest-path tomlctl/Cargo.toml --all-targets"
result = "pass"

[[checks]]
command = "rustfmt --edition 2024 --check tomlctl/src/plan/commit_paths.rs tomlctl/tests/plan_commit_paths.rs"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"

[[checks]]
command = "grep -q 'folder entry' claude/skills/tomlctl/references/plan-engine.md"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^plan_commit_paths::folder_entry_/)'"
result = "not-run"
```

## What changed

- `tomlctl/src/plan/commit_paths.rs`: `Work::of` builds a `claims::Claims` from the milestone rows' `(id, normal_path(entry))` pairs; `paths` are the changed paths `Claims::holds`, `unmatched` the entries outside `Claims::hit_entries(paths)` (so a folder entry with any changed path beneath it is matched). The status read now keeps each entry's code, and `--for work` prints a new `untracked_by_folder` key: `??` paths in `paths` whose canonical form equals no entry. The flow scope reads `store_dir` and `run_notes_dir` from `FlowPaths`, takes the backlog and inputs stores with sidecars from `FlowPaths::exempt_stores` (dropping the flow's own review store, already under `store_dir`), adds linked review stores outside `store_dir` with their sidecars, and tests membership through `Claims`. The local `BACKLOG_STORE`, `INPUTS_STORE` and `SIDECAR_SUFFIX` constants are gone. The `--for flow` paths and pathspecs are the same set as before for plans without folder entries.
- `tomlctl/tests/plan_commit_paths.rs`: `folder_fixture` plus `folder_entry_owns_every_changed_file_beneath_it` (modified, deleted and new files under `packages` all in `paths`, `packagesX/` excluded, folder absent from `unmatched`) and `folder_entry_untracked_files_are_listed_for_a_look` (an untracked file under the folder in `untracked_by_folder`, an untracked file named exactly by an entry not).
- `claude/skills/tomlctl/references/plan-engine.md`: the commit-paths section says a folder entry owns the files beneath it, and documents `untracked_by_folder`.

The folder_entry_ nextest check is marked Run by: gate and was not run here.
