Verdict: restructure — put row-file ownership and the flow's exempt paths in one module, `plan/claims.rs`, and the git status and check-ignore reads in `plan/worktree.rs`, and route lane-check, commit-paths, drift, gate narrowing, holders and a pre-flight tree check through them. Groups 2 to 4 stay as local extensions.

```toml sources
read_at = "c09a0935436e42e0ed84c676ba90ab4d31d8b027"
dirty = []

[[source]]
path = "tomlctl/src/plan/lane.rs"
line = 490
claim = "lane_paths builds the lane as a BTreeSet<String> of normalised row-file entries, and out_of_lane tests it by set membership (line 453)"

[[source]]
path = "tomlctl/src/plan/lane.rs"
line = 455
claim = "out_of_lane finds a path's holder rows by exact normal_path equality against each row's files"

[[source]]
path = "tomlctl/src/plan/lane.rs"
line = 439
claim = "lane-check reads the tree through drift::uncommitted_files, which drops all of docs/flows/<slug>/"

[[source]]
path = "tomlctl/src/plan/lane.rs"
line = 41
claim = "BACKLOG_STORE, INPUTS_STORE and SIDECAR_SUFFIX are declared here and again in commit_paths.rs"

[[source]]
path = "tomlctl/src/plan/commit_paths.rs"
line = 90
claim = "Work::of matches changed paths against a set of row-file entries by exact membership, and reports every entry with no exact hit as unmatched"

[[source]]
path = "tomlctl/src/plan/commit_paths.rs"
line = 122
claim = "FlowScope already defines the flow's own dirs as .claude/flows/<slug>/ and docs/flows/<slug>/notes/run/, which is the narrower skip lane-check needs"

[[source]]
path = "tomlctl/src/plan/commit_paths.rs"
line = 173
claim = "ignore_rules (git check-ignore) is private to commit_paths, and run report would need it to build its ignored-path rows"

[[source]]
path = "tomlctl/src/plan/drift.rs"
line = 234
claim = "uncommitted_files hard-codes skipping both whole flow directories; git_status and status_entries are shared from here by lane and commit_paths"

[[source]]
path = "tomlctl/src/plan/drift.rs"
line = 292
claim = "own_work, names and affected_tasks match row files against changed paths by exact set membership"

[[source]]
path = "tomlctl/src/plan/emit.rs"
line = 209
claim = "whitespace_round narrows a gate round when every milestone row-file entry's on-disk digest matches the stored tree entry"

[[source]]
path = "tomlctl/src/plan/run_gate.rs"
line = 692
claim = "whitespace_digest returns DELETED for a path it cannot read as a file, which includes a directory, so a folder entry digests the same before and after any edit beneath it"

[[source]]
path = "tomlctl/src/plan/run_gate.rs"
line = 665
claim = "milestone_files feeds the gate tree with row-file entries unexpanded"

[[source]]
path = "tomlctl/src/plan/emit.rs"
line = 498
claim = "dispatched_files and the reproduce `edited` test (line 608) match row files exactly"

[[source]]
path = "tomlctl/src/plan/holders.rs"
line = 59
claim = "under() already implements the segment-boundary prefix test; holder() at line 110 still compares fold_key equality only"

[[source]]
path = "tomlctl/src/generated.rs"
line = 149
claim = "canonical_path drops empty segments so `packages/` and `packages` share one form; path_key folds case"

[[source]]
path = "tomlctl/src/tasks/schema.rs"
line = 789
claim = "normal_path keeps a trailing slash, so a naive entry + \"/\" prefix test fails on `packages/`"

[[source]]
path = "tomlctl/src/plan/check.rs"
line = 1222
claim = "file_chain_findings detects shared files between needs-linked rows by exact normal_path membership"

[[source]]
path = "claude/workflows/implement-v2-milestone.js"
line = 276
claim = "the pool's canStart/start/release use a Set of fileKey and exact has(), so a folder and a file beneath it are not seen as overlapping"

[[source]]
path = "claude/skills/implement-v2-engine/references/run-milestone.md"
line = 27
claim = "the pre-flight clean-tree check is a by-hand comparison of drift --uncommitted output against tasks list files and the exemption list"

[[source]]
path = ".claude/backlog.toml"
line = 15553
claim = "B-2e07a310: a folder entry put 1,353 changed files out of lane and dropped them from commit-paths --for work"

[[source]]
path = ".claude/backlog.toml"
line = 14143
claim = "B-b86f492c: lane-check inherits drift's docs/flows/<slug>/ skip"

[[source]]
path = "tomlctl/src/plan/gate_blocks.rs"
line = 41
claim = "parse skips any line that opens neither a pass line nor a block; the refusal is local to this loop"

[[source]]
path = "tomlctl/src/plan/run_report.rs"
line = 38
claim = "run report only pushes a Report; replace-not-append and built rows are local edits to this leaf"

[[source]]
path = "tomlctl/src/agents/audit.rs"
line = 39
claim = "agents::audit::rows is pub(crate) and returns the audit rows run report would build from"

[[source]]
path = "tomlctl/src/tasks/show.rs"
line = 63
claim = "show already maps a field to the --with part that prints it, so widening --with from --select/--get is local"
```

## What the change does to the code as it stands

Group 1's folder rule is one predicate: an entry owns a path when the path equals it or lies beneath it on a `/` boundary. Today there is no such predicate. Each consumer holds row files as a `BTreeSet<String>` or a `Vec` and tests membership or equality. Every one of them has to change from a lookup to a prefix scan:

1. **lane-check** (`tomlctl/src/plan/lane.rs:490-518`, `:451-470`). `lane_paths` returns a set, and `out_of_lane` filters with `lane.contains(path)` and finds holders by `normal_path(file) == normal_path(path)`. Both miss every file under a folder, which is B-2e07a310's 1,353 paths. The lane also mixes entries that are prefixes (row files) with entries that are exact (the backlog, inputs and review stores, and their `.sha256` sidecars at `:441-448`). Once folders are allowed, a set cannot hold both kinds.
2. **commit-paths --for work** (`tomlctl/src/plan/commit_paths.rs:90-109`). `Work::of` keeps a changed path only when `files.contains(normal_path(path))`, and reports as `unmatched` every entry with no exact hit. A folder entry has to keep every changed path beneath it, and it counts as matched when any path under it changed.
3. **plan drift** (`tomlctl/src/plan/drift.rs:292-367`). `own_work` is a set, `names()` is a membership test, and `affected_tasks` filters `row.files` by `names(changed, file)`. A folder entry is never "affected", and an uncommitted file beneath a started row's folder is counted as someone else's edit.
4. **The pre-flight clean-tree check** (`claude/skills/implement-v2-engine/references/run-milestone.md:27-48`). This is prose: the orchestrator lines up `plan drift --uncommitted` output against `tasks list` files by hand. With folder entries that means prefix-matching hundreds of paths by hand, which in practice is the throwaway script the intent forbids.
5. **The milestone Workflow pool** (`claude/workflows/implement-v2-milestone.js:271-311`). `held` is a `Set` of `fileKey`, and `canStart` tests `held.has(fileKey(f))`, so a task holding `packages` and a task holding `packages/a.ts` run at once.

Three more consumers follow the same pattern, though the intent does not name them:

6. **Gate narrowing**, which is a correctness bug rather than a missed match. `run_gate.rs:665-690` digests each row-file entry as-is. `whitespace_digest` (`run_gate.rs:692-711`) returns `DELETED` for any path `fs::read` cannot read, and a directory is such a path. `whitespace_round` (`emit.rs:209-241`) then finds `DELETED == DELETED` for a folder entry and narrows. As a result, `plan emit gate-list --after-round r` carries round r's passed commands forward as passed even when every file under the folder has changed since. That is a command counted as passed against a tree it never ran on, which is within the intent's "never records a failed gate as passed".
7. **Request holders** (`holders.rs:110`, `:125`). These compare by `fold_key` equality, so a request for `packages/x.ts` does not see the row that holds `packages`. The right test, `under()`, already exists in the same file at `holders.rs:59-62`.
8. **The reproduce `edited` test and plan check**. The `edited` test in `emit.rs:608` and `dispatched_files` in `emit.rs:498-526` match exactly, and so does `file_chain_findings` in `check.rs:1222-1229`.

The flow's own directories are defined in three places that disagree: drift skips all of `docs/flows/<slug>/` (`drift.rs:234-240`), commit-paths scopes to `.claude/flows/<slug>/` plus `docs/flows/<slug>/notes/run/` (`commit_paths.rs:123-126`), and holders forbids all of `docs/flows/<slug>/` (`holders.rs:49-54`). Lane-check gets drift's wide skip because it calls `uncommitted_files` (`lane.rs:24`, `:439`). That is B-b86f492c, and the intent's "out of lane under docs/flows/<slug>/ outside notes/run/" fix is exactly to give lane-check commit-paths' definition instead of drift's. The exempt-store constants are also declared twice, at `lane.rs:41-43` and `commit_paths.rs:25-27`.

Normalisation differs between sites too, and a folder rule makes that difference matter. `normal_path` (`tasks/schema.rs:789`) keeps a trailing slash, so `packages/` + `/` never prefixes anything. `canonical_path` (`generated.rs:149`) does not keep it. Lane and commit-paths compare case-sensitively, while holders and the Workflow fold case.

## Drafted structure

**`tomlctl/src/plan/claims.rs`** (new, pure, no git): the one ownership rule.
- `fn owns(entry: &str, path: &str) -> bool`: compares the two in canonical form, true when they are equal or when the path continues past the entry with `/`. Generalise it from `holders::under`, with case handling decided once here, not per site.
- `fn overlaps(a, b) -> bool`: `owns(a,b) || owns(b,a)`, for disjointness.
- `struct Claims` built from `(owner row id, entry)` pairs, plus exact-only entries for the exempt stores. It provides `holds(path)`, `holders(path) -> Vec<u32>`, and `hit_entries(paths)` so commit-paths can compute `unmatched`.
- `struct FlowPaths::of(slug, tasks)`: the flow's store dir, its run-notes dir, its docs dir, and the backlog, inputs and linked review stores with sidecars. These replace the duplicated constants and the three disagreeing dir lists. `forbidden()` in holders, `FlowScope` in commit-paths, the lane skip and the drift skip each read the field they mean.

**`tomlctl/src/plan/worktree.rs`** (new, moved code): `git_status`, `status_entries` and a skip-parameterised `uncommitted` move here from `drift.rs:234-288`, and `ignore_rules`/`parse_check_ignore` from `commit_paths.rs:163-233`. Lane-check, commit-paths and drift already read them across sibling modules. `plan run report` will also need `ignore_rules` for its ignored-path rows, and `commit_paths` should not become a library for another leaf.

**Consumers after the move:**
- `lane.rs`: `lane_paths` returns `Claims`. `out_of_lane` uses `holds`/`holders`, and reads the tree with the skip `[store dir, notes/run dir]` from `FlowPaths`, which fixes B-b86f492c.
- `commit_paths.rs`: `Work::of` over `Claims`, and `FlowScope` becomes `FlowPaths`.
- `drift.rs`: `own_work` becomes a `Claims`, `names` becomes `holds`, and `affected_tasks` lists the entries hit.
- `run_gate.rs`/`emit.rs`: `milestone_files` expands a folder entry to the tracked and untracked files beneath it (one `git ls-files` over the folder entries), so both the stored tree and `whitespace_round` digest real files. The smaller alternative is that `whitespace_round` refuses to narrow when any entry is a directory on disk. Either one closes item 6.
- `holders.rs`, `emit.rs` reproduce `edited`/`dispatched_files`, and `check.rs` `file_chain_findings` use `overlaps`.
- **Pre-flight tree check:** a `--preflight` mode of `plan emit lane-check`, or a sibling leaf, that needs no run. It takes the lane as the started-uncommitted rows (already `lane_paths`' second arm, `lane.rs:491-494`) plus unapplied grants, and prints `out_of_lane` and `other_flows`. `run-milestone.md` step 1 then calls it instead of matching by hand. With `Claims` in place this is a thin leaf over `out_of_lane`. Without a verb, the skill has to describe prefix matching by hand.
- **The Workflow** keeps its own JS copy, because it runs in the Workflow runtime. `held` becomes a list of keys tested by segment-boundary overlap with the same canonical-and-fold rule `claims.rs` picks, pinned by a case in `claude/workflows/tests/`.

**Why this is a restructure, not an extension:** without the module, the same prefix test is hand-written at about nine Rust sites with three normalisation choices. The concrete first failure is `normal_path("packages/")`, which keeps its slash. The flow-directory definition also stays split, so that the B-b86f492c fix in lane-check would be a fourth list. With the module, the folder rule, the trailing-slash form and case handling are one function, and each consumer's edit is a type swap.

**What would refute this:** a reading in which only lane-check and commit-paths need the folder rule, with drift, the gate tree, holders and the pre-flight left exact. In that case two local `starts_with` edits suffice and the module is preference. The code above shows the gate tree (item 6) and drift (item 3) would actually misreport with a folder entry, so that reading does not hold unless plan check refuses folder entries outright. Refusing them is the backlog item's other fix option, and the intent rejects it by requiring folder ownership.

## Groups 2 to 4: no restructure

- Gate blocks refusal: `gate_blocks.rs:41-57` advances past any line that opens nothing. The refusal is a branch in that loop that names the line. The verification agent writing the file is a prompt change.
- `plan run report` replace and built rows: `run_report.rs:38-46` is a 145-line leaf that pushes one `Report`. To replace by milestone it retains first. Audit rows come from `agents::audit::rows` (`agents/audit.rs:39`, already `pub(crate)`), and ignored-path rows from `worktree::ignore_rules` once that has moved. That move is the only cross-module edit, and it is covered above.
- `tasks show --select/--get` widening `--with`: `tasks/show.rs:47-82` already maps a field to its part for the error message. The fix applies that mapping before `show`.
- `--new` on contract and handover set, handover reopen, advisory duplicate resolve, `capabilities --require`, `tasks update` spec-with-probe and `--dry-run`, the review head rule, the advisory field caps, `review schedule --constraint` and the Linux test fix: I found no module that forces an edit outside the leaf each one names. I read none of these in full beyond what is listed here, so this is the absence of a forced edit, not a proof that none exists.

## Coverage

Read in full: `tomlctl/src/plan/commit_paths.rs`, `tomlctl/src/plan/drift.rs`, `tomlctl/src/plan/run_report.rs`. Read in part: `tomlctl/src/plan/lane.rs` (1-560), `plan/emit.rs` (dispatch, `whitespace_round`, gate-list carry, `dispatched_files`, reproduce units), `plan/run_gate.rs` (tree and digest), `plan/holders.rs` (1-230), `plan/gate_blocks.rs` (1-80), `plan/check.rs` (`decision_finding`, UI checks, `file_chain_findings`), `plan/check/case_collision.rs` (`split`), `generated.rs` (path helpers), `tasks/schema.rs` (`normal_path`), `tasks/show.rs` (grep), `tasks/graph.rs` (`first_claim`), `agents/audit.rs` (head), `claude/workflows/implement-v2-milestone.js` (pool), `claude/skills/implement-v2-engine/references/run-milestone.md` step 1 and `drain.md`'s lane-check section, and the two backlog entries.

Alternatives ruled out:
- Putting `owns` into `tasks/schema.rs` beside `normal_path`. Every consumer is under `plan/` except `tasks/graph.rs`, and the flow-path half is plan-only.
- Precomputing a conflict matrix in `plan emit launch-args` so the Workflow carries no path rule. It adds an args-schema field and validation in exchange for a five-line JS change.
- Having `plan check` refuse folder entries. The intent requires folder ownership.
- Leaving the pre-flight as prose. It forces prefix matching by hand.

`tasks/graph.rs:422-431` (`first_claim`, an exact intersection) serves `tasks` scheduling, not the v2 pool. It can take `overlaps` cheaply but is not required by the future state.
