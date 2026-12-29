Verdict: Nine duplicates; four already differ: the clippy command (.claude/gates.toml:34, scripts/gate-stamp.sh:36), the paths the lane check never lists (tomlctl/src/plan/lane.rs:517), how many checks a review cell holds, and which milestone states count as finished

```toml sources
read_at = "528b2a1019279b03df732d1b48d4319add0f2d18"
dirty = [".claude/gates.toml", "claude/skills/implement-engine/references/drain.md", "claude/skills/implement-engine/references/run-milestone.md", "claude/skills/tomlctl/references/plan-engine.md", "claude/skills/tomlctl/references/plan-run.md", "tomlctl/README.md", "tomlctl/src/cli/types/shared.rs", "tomlctl/src/gate/base.rs", "tomlctl/src/git_stdin.rs", "tomlctl/src/plan/lane.rs", "tomlctl/src/plan/task_check.rs", "tomlctl/src/review/catalogue.rs", "tomlctl/src/review/cells/mod.rs", "tomlctl/src/review/runs.rs", "tomlctl/src/review/survey.rs", "tomlctl/tests/plan_emit.rs"]

[[source]]
path = ".claude/gates.toml"
line = 34
claim = "The worker's clippy form covers every target"

[[source]]
path = "scripts/gate-stamp.sh"
line = 36
claim = "The gate's and the hook's clippy step leaves test targets out"

[[source]]
path = "tomlctl/src/plan/lane.rs"
line = 517
claim = "The lane check skips three folders, the run folder among them"

[[source]]
path = "claude/skills/tomlctl/references/plan-engine.md"
line = 396
claim = "Names all three folders as never listed"

[[source]]
path = "claude/skills/implement-engine/references/drain.md"
line = 96
claim = "Names two of the three folders as never listed"

[[source]]
path = "claude/skills/implement-engine/references/run-milestone.md"
line = 51
claim = "Names two of the three folders as never listed"

[[source]]
path = "tomlctl/src/review/catalogue.rs"
line = 539
claim = "The most checks per cell, with the most lenses per cell at line 542"

[[source]]
path = "tomlctl/src/review/fields.rs"
line = 599
claim = "The field table caps a cell's concerns at a bare 3"

[[source]]
path = "claude/agents/review-finder.md"
line = 27
claim = "Tells the finder its cell holds one check"

[[source]]
path = "claude/agents/review-finder-cf.md"
line = 27
claim = "Tells the context-free finder its cell holds one check"

[[source]]
path = "claude/skills/review-engine/references/compose.md"
line = 57
claim = "Says a check cannot be bundled with anything"

[[source]]
path = "claude/skills/tomlctl/references/review.md"
line = 228
claim = "Says a cell may hold several check entries"

[[source]]
path = "tomlctl/src/git_stdin.rs"
line = 227
claim = "ignored_of splits a NUL-separated path list itself"

[[source]]
path = "tomlctl/src/gate/base.rs"
line = 382
claim = "nul_split is a helper that does the same split"

[[source]]
path = "tomlctl/src/review/runs.rs"
line = 611
claim = "The same split, inline"

[[source]]
path = "tomlctl/src/review/survey.rs"
line = 570
claim = "The same split, inline"

[[source]]
path = "tomlctl/src/review/bounds.rs"
line = 271
claim = "The same split, inline"

[[source]]
path = "tomlctl/src/review/cells/mod.rs"
line = 95
claim = "The same split, inline"

[[source]]
path = "tomlctl/src/flow/tracking.rs"
line = 379
claim = "The same split, inline"

[[source]]
path = "tomlctl/src/plan/task_check.rs"
line = 837
claim = "The same split, inline"

[[source]]
path = "tomlctl/tests/plan_emit.rs"
line = 622
claim = "The new test writes out the preflight call that lane_preflight makes at line 816"

[[source]]
path = "tomlctl/src/tasks/milestones.rs"
line = 57
claim = "A milestone is finished when done, empty or dropped"

[[source]]
path = "claude/skills/tomlctl/references/plan-run.md"
line = 163
claim = "Names the three finished states, corrected by this change"

[[source]]
path = "claude/skills/tomlctl/references/plan-engine.md"
line = 142
claim = "The schedule's state table names the three finished states"

[[source]]
path = "claude/skills/plan-engine/references/elaborate.md"
line = 302
claim = "Leaves dropped out of the states whose files are not excluded"

[[source]]
path = "tomlctl/README.md"
line = 462
claim = "Restates what review apply refuses, and at line 135 what --strict-integrity does"

[[source]]
path = "claude/skills/tomlctl/references/review-dispositions.md"
line = 37
claim = "The full account of what review apply refuses"

[[source]]
path = "tomlctl/src/cli/types/shared.rs"
line = 188
claim = "The help text of --strict-integrity"

[[source]]
path = "claude/skills/tomlctl/references/flow.md"
line = 78
claim = "The full account of --strict-integrity"
```

```toml duplicates
[[duplicate]]
what = "the workspace clippy command"
copies = [".claude/gates.toml:34", "scripts/gate-stamp.sh:36"]
home = "scripts/gate-stamp.sh"
class = "differs"
shipped = true
older = true
own = true

[[duplicate]]
what = "which folders the lane check never lists"
copies = ["tomlctl/src/plan/lane.rs:517", "claude/skills/tomlctl/references/plan-engine.md:396", "claude/skills/implement-engine/references/drain.md:96", "claude/skills/implement-engine/references/run-milestone.md:51"]
home = "claude/skills/tomlctl/references/plan-engine.md"
class = "differs"
shipped = true
older = true
own = true

[[duplicate]]
what = "how many checks one review cell may hold"
copies = ["tomlctl/src/review/catalogue.rs:539", "claude/skills/tomlctl/references/review.md:228", "claude/skills/review-engine/references/compose.md:57", "claude/agents/review-finder.md:27", "claude/agents/review-finder-cf.md:27"]
home = "tomlctl/src/review/catalogue.rs"
class = "differs"
shipped = true
older = true
own = true

[[duplicate]]
what = "which milestone states count as finished"
copies = ["tomlctl/src/tasks/milestones.rs:58", "claude/skills/tomlctl/references/plan-engine.md:142", "claude/skills/tomlctl/references/plan-run.md:163", "claude/skills/plan-engine/references/elaborate.md:302"]
home = "claude/skills/tomlctl/references/plan-engine.md"
class = "differs"
shipped = true
older = true
own = true

[[duplicate]]
what = "the most concerns a review cell may hold, as a number in code"
copies = ["tomlctl/src/review/catalogue.rs:539", "tomlctl/src/review/catalogue.rs:543", "tomlctl/src/review/fields.rs:599"]
home = "tomlctl/src/review/catalogue.rs"
class = "rule-twice"
shipped = true
older = true
own = true

[[duplicate]]
what = "splitting git's NUL-separated path list into strings"
copies = ["tomlctl/src/git_stdin.rs:227", "tomlctl/src/gate/base.rs:382", "tomlctl/src/review/runs.rs:610", "tomlctl/src/review/survey.rs:569", "tomlctl/src/review/bounds.rs:270", "tomlctl/src/review/cells/mod.rs:94", "tomlctl/src/flow/tracking.rs:378", "tomlctl/src/plan/task_check.rs:836"]
home = "tomlctl/src/git_stdin.rs"
class = "passed-over"
shipped = true
older = true
own = true

[[duplicate]]
what = "the test call of the lane check with --preflight"
copies = ["tomlctl/tests/plan_emit.rs:622", "tomlctl/tests/plan_emit.rs:816"]
home = "tomlctl/tests/plan_emit.rs"
class = "other"
shipped = false
older = true
own = true

[[duplicate]]
what = "what review apply refuses"
copies = ["tomlctl/README.md:462", "claude/skills/tomlctl/references/review-dispositions.md:37"]
home = "claude/skills/tomlctl/references/review-dispositions.md"
class = "other"
shipped = false
older = true
own = true

[[duplicate]]
what = "what --strict-integrity does"
copies = ["tomlctl/src/cli/types/shared.rs:188", "tomlctl/README.md:135", "claude/skills/tomlctl/references/flow.md:78"]
home = "claude/skills/tomlctl/references/flow.md"
class = "other"
shipped = false
older = true
own = true
```

## Answer

1. Clippy command: the new `.claude/gates.toml` copy is better, since it covers tests. The home is `scripts/gate-stamp.sh`, which should gain `--all-targets`.
2. Folders the lane check never lists: `plan-engine.md` is right. `drain.md` and `run-milestone.md` leave out the run folder and should link to it.
3. Checks per cell: `catalogue.rs` is right with up to three. `compose.md` and both finder agents say one.
4. Finished states: `plan-engine.md` is right. `elaborate.md:302` leaves out `dropped`.
5. Concerns per cell: `catalogue.rs` is better, being named; the bare 3 in `fields.rs` should read it.
6. Splitting git's path list: `nul_split` is the better copy, being named and taking raw bytes. It belongs in `git_stdin.rs`.
7. Preflight test call: the older helper `lane_preflight` is better.
8. `review apply` refusals: `review-dispositions.md` is better, being complete.
9. `--strict-integrity`: `flow.md` is better, since it gives the reason. The help text has to stand alone, so only the README line can go.

Both reported places are real: items 1 and 5.

## Findings

- **Library/API or file**: `.claude/gates.toml:34`, `workspace-clippy` entry
- **Source**: `.claude/gates.toml:34`; `scripts/gate-stamp.sh:36`; `.githooks/pre-commit:91`
- **Evidence-grade**: high
- **Finding**: The worker's check lints test targets, while the milestone gate step and the commit hook do not; add `--all-targets` to `scripts/gate-stamp.sh:36`.
- **Details**: The entry's `match` is `gate-stamp.sh run workspace-clippy`, so its `files` form stands for that step yet now checks more than it. The script already prints a step's command with `gate-stamp.sh command <id>`, which could let the config read the command instead of repeating it. The hook starts this step only for `src/` files, manifests and the lockfile, so a commit of test files alone would still skip it.
- **Counter**: A recorded decision to keep test targets out of the gate step would make this deliberate; task 131's note instead reports it as a debt with this same fix.
- **Impact on plan / report**: one-word fix in `scripts/gate-stamp.sh`. Reading the command from the script is a further choice, since I did not check how the task check treats a command given by substitution.

- **Library/API or file**: `tomlctl/src/plan/lane.rs:517`, `tree_lane`
- **Source**: `lane.rs:517`; `plan-engine.md:396`; `drain.md:96`; `run-milestone.md:51`
- **Evidence-grade**: high
- **Finding**: This change made the lane check skip `.implement-runs/` and said so in `plan-engine.md`, but two engine pages still name only the other two folders.
- **Details**: The change removed from `drain.md` and `run-milestone.md` the sentences about dropping run-folder paths, and left their "never listed" sentences unchanged. `run-milestone.md:47` already links to `plan-engine.md` for the paths the verb never reads, so its own list can go. `drain.md` can link the same way.
- **Counter**: If those sentences were meant as examples only, nothing would be wrong; both read as complete lists.
- **Impact on plan / report**: prose fix in `drain.md` and `run-milestone.md`.

- **Library/API or file**: `tomlctl/src/review/catalogue.rs:539`, `CHECKS_PER_CELL`
- **Source**: `catalogue.rs:876`; `tomlctl/src/review/cells/propose.rs:815`; `review.md:228`; `compose.md:57`; `review-finder.md:27`; `review-finder-cf.md:27`
- **Evidence-grade**: high
- **Finding**: The code bundles up to three checks in a cell, while `compose.md` says a check cannot be bundled and both finder agents expect one check.
- **Details**: `bind_cell` accepts up to `CHECKS_PER_CELL` checks, and `add_check_cells` fills cells in batches of that size. `compose.md` is right only about bundling a check with a lens or a probe. Line 41 of each finder file does allow for a cell that composes three checks.
- **Counter**: If `review plan` refused two checks in one cell elsewhere, the prose would be right; `bind_cell` has no such refusal, but I did not run the verb.
- **Impact on plan / report**: prose fix in three files outside this change's file list. The two agent files may share a block, so edit them together.

- **Library/API or file**: `claude/skills/plan-engine/references/elaborate.md:302`, "The excludes"
- **Source**: `tomlctl/src/tasks/milestones.rs:57`; `plan-engine.md:142`; `plan-run.md:163`
- **Evidence-grade**: medium
- **Finding**: This change added `dropped` to the finished states in `plan-run.md`; `elaborate.md:302` still omits it.
- **Details**: The page excludes the files of every milestone whose state is none of `done`, `empty`, `deferred` and `elaborating`, so a dropped milestone's files are excluded too, and a change to them during the cold read goes unreported. A search for the phrase finds the three states named correctly at twelve further places, in `SKILL.md`, `checkpoint.md`, `run-milestone.md`, `finish.md` and `area-cleanup.md` of `implement-engine`, in `plan.md`, and in `elaborate.md:61` and `:68`, where line 61 speaks of `empty` alone.
- **Counter**: If a dropped milestone never keeps rows with files, the omission has no effect; I did not check that.
- **Impact on plan / report**: add `dropped` at `elaborate.md:302`. Naming the states elsewhere is harmless while they agree.

- **Library/API or file**: `tomlctl/src/review/fields.rs:599`, `concerns` field
- **Source**: `fields.rs:599`; `fields.rs:1142`; `tomlctl/src/review/schema_out.rs:112`; `catalogue.rs:539` and `:542`
- **Evidence-grade**: high
- **Finding**: The field table's bare 3 has to equal the larger of the two limits in `catalogue.rs`, and nothing ties them together.
- **Details**: The table's cap is enforced on input and printed as `maxItems` in the JSON Schema, so raising either limit in `catalogue.rs` alone would still be refused at three. `items` takes a constant, so `fields.rs` can read one from `catalogue.rs`. `per_cell_max` is a plain function with its own literal 3, so it needs a named constant or to become `const`.
- **Counter**: A test that compares the two would lessen the risk; I searched for the limits' names under `tomlctl/src` and saw none.
- **Impact on plan / report**: small fix in `fields.rs` and `catalogue.rs`.

- **Library/API or file**: `tomlctl/src/git_stdin.rs:218`, `ignored_of`
- **Source**: `git_stdin.rs:227`; `tomlctl/src/gate/base.rs:382`
- **Evidence-grade**: high
- **Finding**: `ignored_of` writes out the split that `nul_split` already does; move `nul_split` to `git_stdin.rs` and call it from every site.
- **Details**: Before this change `gate/base.rs` used `nul_split` on this very output. All eight sites split on NUL, drop empty parts and decode lossily, so their results agree. `flow/tracking.rs` starts from text already decoded, so it needs a small adjustment.
- **Counter**: If a site needed borrowed text to avoid copying, the shared helper would cost it; each listed site already collects owned strings.
- **Instances**: `git_stdin.rs:ignored_of`, `gate/base.rs:nul_split`, `review/runs.rs:610`, `review/survey.rs:list_tracked`, `review/bounds.rs:270`, `review/cells/mod.rs:list_tracked`, `flow/tracking.rs:still_tracked`, `plan/task_check.rs:listed_under`; searched for splits on `'\0'` and on byte 0 under `tomlctl/src`; complete for that shape. `repo_files.rs:77` and `gate/run_list.rs:723` filter or hash as they split, so they are left out.
- **Impact on plan / report**: optional small cleanup; no behaviour changes.

- **Library/API or file**: `tomlctl/tests/plan_emit.rs:604`, `lane_check_leaves_out_the_run_folder`
- **Source**: `plan_emit.rs:622`; `plan_emit.rs:816`
- **Evidence-grade**: high
- **Finding**: The new test repeats the call `lane_preflight` makes; use `let out = lane_preflight(&root);`.
- **Details**: Both run `plan emit lane-check --preflight` for the same flow and milestone, require success and parse the output. The helper also asks for JSON errors, which a successful call does not print.
- **Counter**: None of the test's assertions reads error output; if one did, the two calls would not be equal.
- **Impact on plan / report**: test-only tidy-up.

- **Library/API or file**: `tomlctl/README.md:462` and `:135`
- **Source**: `README.md:462`; `review-dispositions.md:37`; `README.md:135`; `shared.rs:188`; `flow.md:78`
- **Evidence-grade**: high
- **Finding**: The README restates two behaviours that the reference pages own, and this change had to correct both; shorten each and link to its page.
- **Details**: The copies agree now. The README's refusal list is still shorter than the one in `review-dispositions.md`, which also names a missing target, a handover's `done` field and a proof that no longer holds.
- **Counter**: If the README is meant to be read without the skill's pages, the repetition is wanted; I found no statement of that.
- **Impact on plan / report**: prose only; safe to leave.

Coverage: read the whole diff of the 34 files, and the notes of tasks 125 to 131; git lists no untracked file among the 34. Read the surrounding code of each candidate rather than every file in full, and ran the owner list over all 34 files. Ruled out: the wording of the anchor and reproduce checks, now written and recognised only in `review/schedule.rs` within `tomlctl/src`; accept-entry lookup, where `plan/task_check.rs` indexes a spec it already holds and `glimpse` reads its own snapshot type; `stamp_tier`, `line_count` and the union-find calls, each with one version left; `gates_config.rs:241`, which asks a yes-or-no question through the shared `check_ignore`; the audit allowances in `drain.md`, which name the difference from the report's audit and link to it; the seeded file names in `write.md`, which describe `io.rs` for a reader. The dispatch-tests command is also in both `.claude/gates.toml` and `scripts/gate-stamp.sh`, but both copies agree and this change wrote neither. No build or test was run.
