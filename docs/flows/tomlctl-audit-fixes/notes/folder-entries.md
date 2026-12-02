Verdict: Eight sites match a row's `files` against changed or other rows' paths, every one by exact string or key (lane.rs:453/461, commit_paths.rs:100, drift.rs:307-308, the Workflow's `held` set at implement-v2-milestone.js:278, graph.rs:354, holders.rs:110, check.rs:1228). Treat an entry ending in `/` as a directory and match it by prefix through one shared helper. Have `plan check` flag a bare entry that is a directory on disk, and refuse root-wide entries and entries that cover flow directories. Narrow lane-check's `docs/flows/<slug>/` skip (drift.rs:235-239) to `notes/run/` only when no `elaborate:` run overlaps the run window.

## Answer

**Recognise a folder by a trailing `/`, not by a filesystem stat at match time.** A stat cannot see a directory that a task deletes whole. It cannot see one that a task creates and that is not on disk yet. And the milestone Workflow cannot stat at all, because it matches on the strings launch-args hands it. The codebase already reads a trailing `/` as "a directory entry" in `case_collision::split` (case_collision.rs:118-124). The v1 rollback protocol uses a trailing `/` or `test -d` (flow-contract-apply-rollback-protocol/SKILL.md:22). `plan check` is the one place where the stat belongs: it should flag a bare entry that names an existing directory, such as reportdesignkit's `packages`, and tell the author to write `packages/`.

**One helper, one prefix rule.** Put a function next to `normal_path` (tasks/schema.rs:789), along the lines of `entry_holds(entry, path)`. It returns true when the normalised strings are equal, or when the entry ends in `/` and the path starts with it. The tree already has three hand-rolled versions of this prefix test: `holders::under` (holders.rs:59), `view::bind_names` (view.rs:658-664) and `FlowScope::holds` (commit_paths.rs:147-150).

Read the marker from the raw entry before folding. `fold_key` → `generated::canonical_path` drops empty segments, so `fold_key("packages/")` is `packages` (generated.rs:150-156), and the trailing slash is gone. Keep each site's existing case rule: `normal_path` sites stay case-sensitive, while `fold_key` sites and the Workflow's `fileKey` stay case-folded.

**Per site:**

| Site | Today | Change |
|---|---|---|
| `lane-check` `out_of_lane` (lane.rs:451-463) | `lane.contains(path)`, holders by `==` | Lane membership and holders go through the helper. `lane_paths` stays a set of entries. |
| `commit-paths --for work` `Work::of` (commit_paths.rs:98-107) | `files.contains(normal_path(path))` | The helper. A dir entry counts as `hit` when any changed path is under it. `--for flow` subtracts `work.paths`, so this is safe only if `plan check` refuses an entry that covers a flow directory (below). |
| Pre-flight clean-tree check (run-milestone.md:29-47) | Prose: the orchestrator compares `plan drift --uncommitted` lines byte for byte with started rows' `files` | Restate the rule as "equals an entry, or lies under an entry ending in `/`". The pre-flight inherits drift's flow-dir skip as well (run-milestone.md:47). |
| `plan drift` `affected_tasks` / `own_work` / `names` (drift.rs:292-337) | `names(set, file)` asks "is this entry in the path set" | Ask instead "does any path in the set lie under this entry". The `own` exemption also has to become per path: a dirty path is exempt when some own entry holds it. Testing the row's entry against the own set is no longer enough. |
| Launch-args disjointness: the Workflow pool (implement-v2-milestone.js:266-283, 311) | `held` is a `Set` of exact `fileKey`s | Two keys conflict when they are equal or one is a `/`-ended prefix of the other. `Launch::build` (emit.rs:718-835) does no disjointness check of its own and passes `files` through verbatim. |
| `plan check`: `dag/unreachable-claim` via `Graph::overlap_pairs` (tasks/graph.rs:340-359), `file_chain_findings` (check.rs:1223-1230), request collisions `holders::holder` (holders.rs:110, 125) and `request.rs:98` | Exact set intersection, or `fold_key ==` | Overlap through the helper. Add a check (new class) that flags a bare entry naming a directory on disk, and refuses an entry that is empty, `./`, an ancestor of `.claude/` or of `docs/flows/<slug>/`, or the flow directory itself. |

**The `docs/flows/<slug>/` skip (B-b86f492c).** `lane-check` gets its paths from `uncommitted_files` (lane.rs:439). That function drops both flow directories before any row matching happens (drift.rs:234-240, 282-287). A worker's out-of-lane edit to `brief.md`, `design/*.md` or `notes/*.md` is therefore never reported, even though no worker may ever be granted a path there (`holders::forbidden`, holders.rs:49-54).

Narrowing the skip to `notes/run/` alone is not enough. An elaboration in a second session legitimately writes `brief.md`, `design/*.md`, `notes/<lens>.md` and `notes/cold-read-<id>.md` while `/implement-v2` runs (plan-v2-engine/references/elaborate.md:3, 70, 82, 259), and those writes would then turn `clean` false.

Recommended shape:
- Give `lane-check` its own status read, or give `uncommitted_files` a skip parameter, with the skip `.claude/flows/<slug>/` + `docs/flows/<slug>/notes/run/`.
- Exempt the rest of `docs/flows/<slug>/` only while an `elaborate:<id>` run in `plan.toml` overlaps the implement run's window. Better still, report those paths in a separate informing list, like `other_flows`, rather than silently.
- Leave `plan drift`'s own skip unchanged. Decision D3 of `implement-v2-run-hardening` (user-confirmed) keeps it because lane-check relied on it.

Choosing between "flag always", "exempt while elaborating" and "inform only" is a call for the planner or the user.

## Findings

- **Library/API or file**: tomlctl/src/plan/lane.rs:451-463 `out_of_lane`
- **Source**: file read at HEAD c09a0935
- **Evidence-grade**: high
- **Finding**: Lane membership and the holder lookup are exact-match, so a directory entry owns none of the changed files under it (B-2e07a310). Match through a shared prefix helper.
- **Details**: `.filter(|path| !lane.contains(path.as_str()) && !lane.contains(&normal_path(path)))` at line 453. Holders use `normal_path(file) == normal_path(path)` at line 461. `lane_paths` (lines 490-506) builds a `BTreeSet<String>` of normalised entries, which the fix can keep as long as membership goes through the helper.
- **Counter**: If `plan check` instead refused every directory entry, forcing plans to enumerate files, no matcher would need to change. The cost is that a 1,353-file rename (the reportdesignkit evidence on B-2e07a310) could not be planned as one row.
- **Instances**: lane.rs:453, lane.rs:461; sweep `rg '\.files' tomlctl/src/plan` and `rg 'normal_path\(file\) ==|\.contains\(&normal_path'`; complete for lane.rs.
- **Impact on plan / report**: core change of the folder-entry milestone.

- **Library/API or file**: tomlctl/src/plan/commit_paths.rs:98-107 `Work::of`
- **Source**: file read at HEAD c09a0935
- **Evidence-grade**: high
- **Finding**: `--for work` stages only exact matches and lists a directory entry under `unmatched`. A milestone commit staged by this verb would drop every file under a directory entry. Match by prefix.
- **Details**: `.filter(|path| files.contains(&normal_path(path)))` at line 100, and `unmatched` = entries not in `hit` (lines 103-107). `FlowScope::holds` at lines 147-150 already uses `starts_with(dir)`. `--for flow` subtracts `work.paths` (line 69), so a directory entry covering `docs/flows/<slug>/notes/run/` would move run notes into the work commit unless `plan check` refuses such entries.
- **Counter**: If `finish.md` staged the work commit from something other than `--for work --get paths` (finish.md:57 says it does not), this site would not matter.
- **Instances**: commit_paths.rs:100, :103-107; complete.
- **Impact on plan / report**: same milestone. The task needs the flow-dir refusal in `plan check` to land with it or before it.

- **Library/API or file**: tomlctl/src/plan/drift.rs:234-240, 282-287 `uncommitted_files` / `parse_status`
- **Source**: file read at HEAD c09a0935; `.claude/flows/implement-v2-run-hardening/plan.toml` decision D3
- **Evidence-grade**: high
- **Finding**: lane-check reuses the drift status read, which skips all of `docs/flows/<slug>/`, so a worker edit there outside `notes/run/` never surfaces (B-b86f492c). Give lane-check its own narrower skip. `needs-plan`, because the concurrent-elaboration exemption is a design call.
- **Details**: `skip = [".claude/flows/{slug}/", "docs/flows/{slug}/"]` at lines 235-238, applied by `starts_with` at line 285. The callers are drift.rs:46 and lane.rs:439. D3 reads "leave `plan drift`'s skip of the flow directories as it is … drift's skip is relied on by lane-check". `parse_status` already takes `skip` as a parameter. The pre-flight prose (run-milestone.md:47) and drain.md:71 both promise that paths under `docs/flows/<slug>/` are "never listed", so both docs change too.
- **Counter**: Suppose elaboration were refused while a run is open. Then narrowing to `notes/run/` alone would be safe. But elaborate.md:3 says it "may run while `/implement-v2` runs another milestone of the same flow in a second session".
- **Instances**: drift.rs:235-238 (the skip), lane.rs:439 (inherits it), run-milestone.md:47 and drain.md:71 (prose promising it); sweep `rg 'docs/flows/\{slug\}/|docs/flows/<slug>/' tomlctl/src claude/skills/implement-v2-engine`; complete for the code, incomplete (≥2) for prose.
- **Impact on plan / report**: one task in `lane.rs` + `drift.rs`, plus the two prose edits, after a decision on the elaboration window.

- **Library/API or file**: tomlctl/src/plan/drift.rs:292-337 `own_work`, `names`, `affected_tasks`
- **Source**: file read at HEAD c09a0935
- **Evidence-grade**: high
- **Finding**: `plan drift` decides whether a row is affected by asking whether each of its entries is in the changed set, so a directory entry is never affected. The fix inverts the test to per path, including the `own` exemption.
- **Details**: `names(paths, file)` = `paths.contains(file) || paths.contains(&normal_path(file))` (line 307-308). `open` filters with `names(paths, file) && !names(&own, file)` (line 336). With directory entries, the exemption has to be "the dirty path p lies under some own entry", and `files`/`uncommitted` in the output should then name the dirty paths, not only the entry.
- **Counter**: Whoever reads `affected[].uncommitted` might need only the entry and not the paths. drain.md:57 and :295-298 use those lines to move `agent` onto rows, so they need the paths.
- **Instances**: drift.rs:307, :327, :336, and `affected_decisions` drift.rs:159-171 (a decision bind compared to changed files; `view::bind_names` already treats a path bind as a directory prefix, which drift does not); complete.
- **Impact on plan / report**: same milestone, its own task in `drift.rs`.

- **Library/API or file**: claude/workflows/implement-v2-milestone.js:161, 266-283, 311 `fileKey` / `held` / `canStart`
- **Source**: file read at HEAD c09a0935
- **Evidence-grade**: high
- **Finding**: The rolling pool's disjointness test is exact-key `Set` membership, so a row holding `packages/` can run beside a row holding `packages/a.ts`. Test overlap by prefix in either direction.
- **Details**: `!t.files.some((f) => held.has(fileKey(f)))` at line 278. `fileKey` lower-cases and folds `\` and keeps a trailing `/`, so the marker survives into the script. `compiles` (line 269) matches `.rs`/`Cargo.toml` by suffix, so a directory entry of Rust code is not counted against `max_compile_parallel` either. `Launch::build` (emit.rs:718-835) passes `row.files` through unchanged, with no overlap check of its own.
- **Counter**: If `plan check` guaranteed that overlapping entries always sit on a `needs` path (gates order them), no two could ever be in flight together. But `dag/unreachable-claim` is a warning, not an error (drain.md:291), so it guarantees nothing.
- **Instances**: implement-v2-milestone.js:278, :283, :311 (one `held` set); also `tasks/graph.rs:354` `overlap_pairs`, `check.rs:1228` `file_chain_findings`, `holders.rs:110` and `:125` `holder`, `request.rs:98` (held keys); sweep `rg 'held\.has|intersection\(|fold_key\(f|theirs\.contains'`; complete.
- **Impact on plan / report**: a JS edit, which trips the `cli::dispatch::tests` Workflow-script gate, plus the overlap sites in `plan check`.

- **Library/API or file**: tomlctl/src/plan/emit.rs:211-243 `whitespace_round`; tomlctl/src/plan/run_gate.rs:664-692 `milestone_files` / `tree` / `whitespace_digest`
- **Source**: file read at HEAD c09a0935
- **Evidence-grade**: medium (code reading; not exercised)
- **Finding**: The gate's whitespace carry digests each `files` entry with `fs::read`. A directory reads as `DELETED` in both rounds and looks unchanged, so `gate-list --after-round` can carry a passing command although files under a directory entry changed. Expand directory entries to their files, or refuse to carry when any entry is a directory.
- **Details**: `whitespace_digest` returns `(DELETED, DELETED)` on any read error (run_gate.rs:705), and `fs::read` on a directory errors. `whitespace_round` then sees `raw == entry.raw` for that path (emit.rs:239-240).
- **Counter**: The carry needs every entry unchanged. If the milestone also holds a file entry whose change is not whitespace, the carry already fails. The defect bites only when the edits behind the gate failure sit under directory entries alone.
- **Instances**: run_gate.rs:670-684, emit.rs:226-240; complete.
- **Impact on plan / report**: one more task in the same milestone, or a question for the planner. Outside the six named sites, but a `files`-against-changed-tree match all the same.

- **Library/API or file**: tomlctl/src/plan/check/case_collision.rs:118-124 `split`; tomlctl/src/generated.rs:150-168 `canonical_path` / `path_key`
- **Source**: file read at HEAD c09a0935
- **Evidence-grade**: high
- **Finding**: A trailing `/` is already the repo's directory-entry marker in one place. But `fold_key` strips it, so a helper used at `fold_key` sites must read the marker before folding.
- **Details**: `split` returns `None` "for a directory entry" when `file.ends_with('/')`. `canonical_path` filters empty segments, so `canonical_path("./")` is `""` (generated.rs:221) and `"packages/"` folds to `"packages"`. An empty entry, `./` or `.`, would therefore become a prefix of every path once prefix matching exists, which is why `plan check` must refuse it.
- **Counter**: Suppose the planner chooses filesystem recognition (`is_dir` at match time) over the marker. Then this marker point is moot, but deleted or not-yet-created directories and the Workflow's stat-free match break.
- **Instances**: holders.rs:24, :110, :125; request.rs:98, :101, :182, :245 (all `fold_key`); complete.
- **Impact on plan / report**: settles the recognition rule, and puts the shared helper in `tasks/schema.rs`.

Outside this lens, one line each: `generated::touched`/`missing_outputs` (check/generated_outputs.rs:41-43, emit.rs:363) compare generator inputs with `files` exactly. `plan emit reproduce-units` compares row files with dispatched files by `contains` (emit.rs:606-608). Neither matches against the working tree.

Coverage: read lane.rs:340-510, 1050-1076; commit_paths.rs (full); drift.rs:1-400; holders.rs:1-135; emit.rs:85-243, 350-362, 490-612, 700-835; check.rs:505-600, 1095-1244; case_collision.rs:25-165; graph.rs:330-360; schema.rs:787-791; generated.rs:150-168; run_gate.rs:664-707; view.rs:640-670; implement-v2-milestone.js:155-314; run-milestone.md:20-54; drain.md:50-74, 290-301; elaborate.md (grep); the rollback-protocol and plan-new directory-entry rules; backlog B-2e07a310 and B-b86f492c; run-hardening D3 and notes/commit-paths.md. Ruled out: `Launch::build`, which has no overlap check of its own (it only drops `no-files` rows), and `parse_tasks` `plan/files-malformed`, which is the v1 markdown import, not v2's store path. No build or test was run; the claims are code readings.

```toml sources
read_at = "c09a0935436e42e0ed84c676ba90ab4d31d8b027"
dirty = []

[[source]]
path = "tomlctl/src/plan/lane.rs"
line = 453
claim = "lane membership and holders are exact-match; lane-check reads uncommitted_files at line 439"

[[source]]
path = "tomlctl/src/plan/commit_paths.rs"
line = 100
claim = "Work::of matches by files.contains; FlowScope::holds at 147-150 already prefix-matches"

[[source]]
path = "tomlctl/src/plan/drift.rs"
line = 235
claim = "uncommitted_files skips .claude/flows/<slug>/ and docs/flows/<slug>/; names/own_work/affected_tasks at 292-337 are exact"

[[source]]
path = "claude/workflows/implement-v2-milestone.js"
line = 278
claim = "the rolling pool's disjointness is exact fileKey Set membership"

[[source]]
path = "tomlctl/src/tasks/graph.rs"
line = 354
claim = "overlap_pairs uses exact set intersection"

[[source]]
path = "tomlctl/src/plan/check.rs"
line = 1228
claim = "file_chain_findings compares files exactly"

[[source]]
path = "tomlctl/src/plan/holders.rs"
line = 110
claim = "request holder lookup compares fold_key exactly; under() at 59 is a prefix helper; forbidden() refuses docs/flows/<slug>/ grants"

[[source]]
path = "tomlctl/src/plan/view.rs"
line = 658
claim = "bind_names already treats a path bind as a directory prefix"

[[source]]
path = "tomlctl/src/plan/check/case_collision.rs"
line = 122
claim = "a trailing slash already marks a directory entry"

[[source]]
path = "tomlctl/src/generated.rs"
line = 150
claim = "canonical_path/path_key drop empty segments, stripping a trailing slash"

[[source]]
path = "tomlctl/src/tasks/schema.rs"
line = 789
claim = "normal_path folds backslashes and a leading ./ and keeps a trailing slash"

[[source]]
path = "tomlctl/src/plan/emit.rs"
line = 239
claim = "whitespace_round compares per-entry digests; a directory reads DELETED both rounds"

[[source]]
path = "tomlctl/src/plan/run_gate.rs"
line = 705
claim = "whitespace_digest returns DELETED on any read error"

[[source]]
path = "claude/skills/implement-v2-engine/references/run-milestone.md"
line = 47
claim = "pre-flight clean-tree check is prose over plan drift output and never lists flow-dir paths"

[[source]]
path = "claude/skills/implement-v2-engine/references/drain.md"
line = 71
claim = "lane-check documented as never listing docs/flows/<slug>/ paths"

[[source]]
path = "claude/skills/plan-v2-engine/references/elaborate.md"
line = 3
claim = "elaboration may run in a second session during implement-v2 and writes brief, design and notes under docs/flows/<slug>/"

[[source]]
path = "claude/skills/flow-contract-apply-rollback-protocol/SKILL.md"
line = 22
claim = "v1 precedent: a directory entry is a path ending in / or one where test -d succeeds"

[[source]]
path = ".claude/flows/implement-v2-run-hardening/plan.toml"
line = 69
claim = "decision D3 keeps plan drift's flow-dir skip because lane-check relies on it"
```
