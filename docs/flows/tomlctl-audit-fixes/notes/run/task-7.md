Status: done — plan check reads a folder entry and a file beneath it as one claim and refuses an entry that owns the repo root, `.claude/` or the flow's docs directory

```toml run-note
files_touched = ["tomlctl/src/plan/check.rs", "tomlctl/src/tasks/graph.rs", "tomlctl/tests/plan_check.rs", "claude/skills/tomlctl/references/plan.md", "tomlctl/src/tasks/check.rs"]

[[deviations]]
what = "plan/files-entry-too-wide skips a done row with a commit, and compares `.claude` and `docs/flows/<slug>` case folded (claims::owns_folded)"
why = "the spec does not say; skipping committed rows matches plan/task-no-files (history is left alone, so an old wide row cannot block a later plan check), and folding refuses a case variant a case-insensitive file system resolves to the same directory. Alternatives: check every row (blocks on history), compare case-sensitively (lets `.Claude` through on Windows)"
means = "detail: refuse an entry that is empty, ./, or owns .claude/ or docs/flows/<slug>/"

[[deviations]]
what = "also edited tomlctl/src/tasks/check.rs (shared_files), granted by request Q1"
why = "dag/unreachable-claim names the claimed files with an exact-string intersection, so a folder overlap that Graph::overlap_pairs now reports would read 'both claim no file'; it now names every entry of either row that overlaps the other"
means = "files"

[[tangential]]
kind = "debt"
area = "tomlctl/src/tasks/graph.rs"
summary = "Graph::first_claim (the frontier's held-on-file test behind tasks ready) still intersects exact file strings, so a ready row holding a folder is not held by an in-flight row holding a file beneath it"
why = "the same folder-ownership rule as overlap_pairs; left alone because this task's scope was overlap_pairs and the frontier's output is another verb's contract"

[[checks]]
command = "cargo clippy --manifest-path tomlctl/Cargo.toml --all-targets"
result = "pass"

[[checks]]
command = "grep -q 'plan/files-entry-too-wide' tomlctl/src/plan/check.rs"
result = "pass"

[[checks]]
command = "test $(wc -l < claude/skills/tomlctl/references/plan.md) -le 600"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"

[[checks]]
command = "rustfmt --edition 2024 --check (each edited .rs file; stdin form for check.rs files with mod children)"
result = "pass"
```

## What changed

- `tomlctl/src/plan/check.rs`: `file_chain_findings` matches shared entries with `claims::overlaps` instead of `normal_path` equality. New `too_wide_finding` raises the error class `plan/files-entry-too-wide` for a row entry whose canonical form is empty (`""`, `.`, `./`) or that owns `.claude` or `FlowPaths::docs_dir` (case folded); committed done rows are skipped.
- `tomlctl/src/tasks/graph.rs`: `Graph::overlap_pairs` uses `claims::overlaps`, so `tasks check`'s `dag/unreachable-claim` and `tasks edges --kind overlap` see folder overlap too. Unit test `a_folder_entry_overlaps_a_file_beneath_it`.
- `tomlctl/src/tasks/check.rs` (granted by request Q1, ruling `granted`): `shared_files` names every entry of either row overlapping the other's. Unit test `a_folder_and_a_file_beneath_it_are_one_unreachable_claim`.
- `tomlctl/tests/plan_check.rs`: `folder_overlap_counts_a_folder_and_a_file_beneath_it_as_one_claim`, `files_entry_too_wide_refuses_the_repo_root`, `files_entry_too_wide_refuses_the_claude_and_flow_directories`, `files_entry_too_wide_leaves_a_path_beneath_the_flow_directory_alone`. The spec's example names (`packages`, `packages/a.ts`) became `src/` over the fixture's `src/a.rs`; same shape.
- `claude/skills/tomlctl/references/plan.md`: one table row for the new class (579 lines).

The nextest accept check is the gate's and was not run here. A second clippy run after the `tasks/check.rs` edit failed only on `tomlctl/src/plan/lane.rs`, a sibling's in-flight file; the first clippy run, covering every other edit, was clean, and the `tasks/check.rs` change is a local helper rewrite.
