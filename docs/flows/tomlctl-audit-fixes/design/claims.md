# Claims and worktree

## Ownership rule

`tomlctl/src/plan/claims.rs` is pure: no git, no filesystem.

- `pub(crate) fn owns(entry: &str, path: &str) -> bool`: both sides are canonicalised first (backslashes to `/`, a leading `./` dropped, repeated and trailing `/` dropped, matching `generated::canonical_path`). True when the canonical forms are equal, or when the path's canonical form starts with the entry's followed by `/`. So `packages`, `packages/` and `./packages` all own `packages/a/b.ts`, and `src/a.rs` owns only itself. An empty canonical entry owns nothing.
- Case: `owns` compares case-sensitively. `pub(crate) fn owns_folded(entry, path)` applies the same rule after lower-casing both, for the sites that fold case today (`holders`, `request`).
- `pub(crate) fn overlaps(a, b) -> bool` is `owns(a, b) || owns(b, a)`, for disjointness between rows.
- `pub(crate) struct Claims` is built from `(row id, entry)` pairs plus exact-only paths (the backlog, inputs and review stores and their `.sha256` sidecars). `holds(path) -> bool`, `holders(path) -> Vec<u32>` (ascending, deduplicated) and `hit_entries(paths) -> BTreeSet<String>` (the row entries owning at least one of the paths).
- `pub(crate) struct FlowPaths` from a slug: `store_dir` (`.claude/flows/<slug>/`), `docs_dir` (`docs/flows/<slug>/`), `run_notes_dir` (`docs/flows/<slug>/notes/run/`), and the exempt store paths with sidecars. `lane.rs`, `commit_paths.rs`, `drift.rs` and `holders.rs` read the field they mean from it instead of their own constants.

## Worktree reads

`tomlctl/src/plan/worktree.rs` holds the git reads that `drift.rs` and `commit_paths.rs` define today, moved unchanged in behaviour:

- `git_status`, `status_entries` and `uncommitted(root, skip: &[String]) -> BTreeSet<String>`, the skip-parameterised form of `drift::uncommitted_files`. `plan drift` keeps passing both flow directories as before (decision D3 of `implement-v2-run-hardening` stands for drift).
- `ignore_rules` and `parse_check_ignore`, moved from `commit_paths.rs`, so `plan run report` can reuse them.

## Lane skip

`plan emit lane-check` reads the tree with the skip `[store_dir, run_notes_dir]`. A changed path under `docs_dir` outside `run_notes_dir`:

- is out of lane like any other, unless
- a plan session overlaps (an `elaborate:<id>` or `review` run row in `plan.toml`, or a plan-family run in the flow's review store, where `/review-plan-v2` records its runs) the implement run's window (it started before the implement run finished and did not finish before the implement run started); then it is listed under a new `elaborating` key, which does not make `clean` false.

`--preflight` builds the lane without a run: every row whose agent is `plan-worker-lite` or `plan-worker-deep` and that has no commit, plus unapplied grants, as the second arm of `lane_paths` does today, and prints `ok`, `out_of_lane`, `other_flows`, `elaborating` and `clean`, leaving out `run_id`, `store_writes` and `digest`. With no run window, a changed path under `docs_dir` outside `run_notes_dir` goes under `elaborating` while a plan session is open (started, not finished), and is out of lane otherwise.
