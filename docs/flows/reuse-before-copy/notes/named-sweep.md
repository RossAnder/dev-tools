Verdict: Add a copies-only form of `/review <folder>` and hand its findings to `/apply` unchanged; it needs prose edits in four existing files and no new agent, verb, store or workflow, since the 200-file limit (claude/skills/review-engine/SKILL.md:97) is prose that `tomlctl` does not enforce.

```toml sources
read_at = "c22b7f47b59019b67466149b1f442633452c02d8"
dirty = ["docs/flows/reuse-before-copy/brief.md"]

[[source]]
path = "claude/skills/review-engine/SKILL.md"
line = 97
claim = "The 200-file refusal, and the rule that the first matching case picks a run's bounds"

[[source]]
path = "claude/skills/review-engine/SKILL.md"
line = 98
claim = "A flow-bound run with commit stamps is measured by --flow-bounds, before any path argument is considered"

[[source]]
path = "claude/skills/review-engine/SKILL.md"
line = 83
claim = "Stage 0 resolves a flow from the scope's paths"

[[source]]
path = "claude/skills/review-engine/SKILL.md"
line = 202
claim = "Triage is a user gate"

[[source]]
path = "claude/skills/review-engine/references/compose.md"
line = 85
claim = "Never drop a floor lens; the ceiling needs the user's word to pass"

[[source]]
path = "claude/commands/review.md"
line = 39
claim = "correctness and ripple are the code floor and are never dropped"

[[source]]
path = "claude/skills/review-lenses/lenses/duplication.md"
line = 17
claim = "The lens asks what the change writes down again"

[[source]]
path = "claude/skills/review-lenses/lenses/duplication.md"
line = 29
claim = "The rule of three for copies"

[[source]]
path = "tomlctl/src/review/runs.rs"
line = 646
claim = "changed_lines falls back to the scope's tracked line count when the diff is empty"

[[source]]
path = "tomlctl/src/review/cells/mod.rs"
line = 90
claim = "The cell ceiling: one per 100 lines, floor 3, capped by depth"

[[source]]
path = "tomlctl/src/review/cells/mod.rs"
line = 372
claim = "Every matched concern needs a cell or a waiver"

[[source]]
path = "claude/skills/apply-engine/SKILL.md"
line = 67
claim = "How apply picks the flow that receives the fixes"

[[source]]
path = "claude/skills/tomlctl/references/review-apply.md"
line = 23
claim = "What review schedule selects, and how it groups findings by shared files"

[[source]]
path = "claude/skills/implement-engine/references/duplicate-check.md"
line = 19
claim = "The one-agent alternative as it exists today"

[[source]]
path = "claude/workflows/plan-investigate.js"
line = 17
claim = "The investigator fan-out takes at most six lenses"

[[source]]
path = "docs/flows/reuse-before-copy/brief.md"
claim = "S7, S8 and S9, and the user's picks"
```

## Answer

- **Use the review and apply engines.** In a scratch clone, installed `tomlctl` took `tomlctl/**` (416 files) and `glimpse/**` as one scope, accepted cells holding only the `duplication` lens, and turned a verified base64 finding into a previewed fix task with its three files. No Rust change was needed.
- **Four prose edits make it work:**
  1. `review-engine/SKILL.md`: one steering flag for a copies-only run. A named folder then wins over the bound flow's commits, and the 200-file refusal does not apply.
  2. `references/compose.md`: hand-write `duplication` cells, one per subfolder, and waive every other concern. No proposal.
  3. `commands/review.md`: the argument hint, and an exemption from the `correctness` and `ripple` floor.
  4. `lenses/duplication.md`: with no diff, judge the copies already in the slice, and say whether two are enough.
- **`/apply` needs no edit.** It opens a new flow for a flow-less review, or adds a milestone to an approved one.
- **A survey agent is the larger addition.** It looks smaller (one dispatch), but needs its own reference, an entry point, a flow to hold its rows, splitting for large folders, and its own checking of findings.
- **Not settled: quality and cost.** No copies-only run has been made. Try one on `tomlctl/src/plan` (55 files) before building on it.

| | Review and apply | Survey agent and note |
|---|---|---|
| New files | 0 | 1 reference (today's near-equivalent, `duplicate-check.md`, is 85 lines) |
| Edited files | 4 | at least 2: a command and its engine |
| New agents, verbs, workflows | 0 | 0 up to six slices; more needs `plan-investigate.js` changed |
| Independent check of each finding | yes, a verifier | no, the orchestrator reads the code itself |
| Remembers dismissed copies on a rerun | yes, the store | no |
| Counted with later review findings (S7) | yes, by lens | no |
| Works with no flow open | yes | no |

## Findings

- **Library/API or file**: claude/skills/review-engine/SKILL.md:97, "Bounds and scope"
- **Source**: `rg -n '200'` over `tomlctl/src/review/{runs,fields,bounds,survey}.rs` and `cells/*.rs` finds only text-length caps; `review run start` in a scratch clone with `scope = ["tomlctl/**"]` returned `ok`, `changed_lines: 265059`
- **Evidence-grade**: high
- **Finding**: The 200-file limit is an instruction to the orchestrator, not a check, so lifting it for a copies-only run is one clause.
- **Details**: It also applies per glob, so subfolder globs already pass: `tomlctl/src/plan` holds 55 files, `review` 36, `tasks` 21 and `glimpse/src` 68. All of `tomlctl/src` holds 242.
- **Counter**: Wrong if a check outside `tomlctl/src/review` refuses a wide scope; the scratch run met none.
- **Impact on plan / report**: No `tomlctl` task is needed for the limit.

- **Library/API or file**: claude/skills/review-engine/SKILL.md:83 and :98, stages 0 and 1
- **Source**: `tomlctl flow resolve --path 'tomlctl/src/plan/**' --branch main` printed `resolved: true, slug: ui-design-path, source: active-latest`; that flow's rows carry commit stamps
- **Evidence-grade**: high
- **Finding**: Naming a folder today can review something else: the active flow gets bound, and its commits then set the scope instead of the folder.
- **Details**: Line 97 says to choose by the first case that holds, and line 98, the stamped-flow case, comes before the path cases at 99 and 100. The copies-only form must say that the folder is the scope, with `base` at `HEAD`. It should also bind a flow only when `--flow` is given; otherwise the fixes join whichever flow was active last.
- **Counter**: An orchestrator may honour the user's path despite the written order; the text does not tell it to.
- **Impact on plan / report**: This is a second obstacle beside the 200-file limit, and the more serious one for S9.

- **Library/API or file**: tomlctl/src/review/cells/mod.rs:90 `ceiling` and :372 `coverage_accounting`
- **Source**: scratch-clone runs of `review plan --propose --lens +duplication` and `review plan --ndjson`
- **Evidence-grade**: high
- **Finding**: The default proposal is the wrong map for this job, while a hand-written duplication-only map is accepted and costs one waiver file.
- **Details**: At `standard`, both `tomlctl/src/plan/**` and `tomlctl/**` were proposed 15 cells and an estimated 35 agents, with `duplication` in a single cell over the whole folder, shared with two other lenses. Four hand-written duplication cells were accepted at `quick`. `run finish` then refused until six concerns were waived (`correctness`, `ripple`, `doc-consolidation`, `test-pruning`, `hygiene`, `test-gaps`), and passed once they were. The ceilings are 6, 16 and 32 cells by depth.
- **Counter**: Wrong if the user wants the other lenses too; the brief's non-goals leave them out.
- **Impact on plan / report**: Expect about two agents per slice (a finder and a verifier batch), plus the survey and baseline agents. An `--only` option in `tomlctl` could replace the waivers later; it is not needed now.

- **Library/API or file**: claude/skills/review-lenses/lenses/duplication.md:17, :27-29 and :51
- **Source**: the file, read in full
- **Evidence-grade**: medium
- **Finding**: The lens is worded for a change, so on unchanged code its main question has no subject, and its rule of three would pass over known pairs.
- **Details**: The question and first two probes ask what "the change" adds. Line 51 excludes only copies outside the scope, so copies inside a named folder are not barred. Line 29 reports two copies only when they encode one fact that must change together, which leaves the two base64 functions (glimpse/src/clipboard.rs:125, tomlctl/src/plan/page.rs:1251) arguable. The duplicate check accepts two.
- **Counter**: A finder may read "the change" as the whole slice when the diff is empty; a trial run would show it.
- **Impact on plan / report**: One added probe for a run with no diff. Its threshold should match the three tests the plan adopts from B-152f2d5c, stated once and pointed to.

- **Library/API or file**: claude/skills/apply-engine/SKILL.md:67 and claude/skills/tomlctl/references/review-apply.md:23-26, `review schedule`
- **Source**: in the scratch clone, `review schedule --all --scope <scope> --dry-run` on one confirmed finding printed one `would-mint` task with files `glimpse/src/clipboard.rs`, `tomlctl/src/plan/page.rs` and `tomlctl/src/convert.rs`
- **Evidence-grade**: high
- **Finding**: The step from findings to cleanup tasks already exists and fits.
- **Details**: It groups findings that share files into one task of up to ten, orders overlapping tasks, and records the `owner` when the fix lands. Before verification the same call scheduled nothing. Limits: `/apply` stops when a file to be edited has uncommitted changes, refuses `effort = large`, and `--all` holds back test removals and cleanups verified only as plausible.
- **Counter**: The preview was run and a real mint was not; the documented dry run uses the same selection and grouping.
- **Impact on plan / report**: No apply-side task for S9.

- **Library/API or file**: claude/skills/implement-engine/references/duplicate-check.md:19 and claude/workflows/plan-investigate.js:17, :100
- **Source**: both files
- **Evidence-grade**: medium
- **Finding**: The one-agent survey fits a milestone's files, not a named folder with nothing else running.
- **Details**: Its note goes under `docs/flows/<slug>/` and its rows into that flow's `tasks.toml`, so with no approved flow there is nowhere to put either. `tomlctl/src` is 167,509 lines, too much for one agent to read; the existing fan-out allows six lenses. Row minting, the owner note and the accept grep could be reused from `duplicate-check.md`.
- **Counter**: If named sweeps were only ever run inside an open flow on small folders, this route would be about as cheap.
- **Impact on plan / report**: Keep the agent for the per-milestone check. The larger round of S8 starts by itself, while a review's triage is a user gate (SKILL.md:202), so S8 cannot use this path whole. It could reuse the same cells and `review schedule` with explicit ids; that choice belongs with the join-pool lens.

Coverage: read in full `duplicate-check.md`, `cleanup.md`, `lenses/duplication.md`, `methods/sweep.md`, `review-sweeper.md` and `apply-engine/SKILL.md`; read in part `review-engine/SKILL.md`, `compose.md`, `commands/review.md`, `commands/apply.md`, `review-finder.md`, `review-apply.md`, `runs.rs`, `cells/mod.rs`, `cells/slicing.rs`, `cells/append.rs`, `schedule.rs`, `plan-investigate.js` and the brief. Checks: five review runs in a scratch clone at the commit above, since removed; no review agent was launched. Past use of the lens in this repository, by `review stats --all`: 4 cells in 3 runs, 18 findings, none refuted, all on changed code. Ruled out: a new sweep mode sized by file count (the existing ceiling already reaches its cap on a folder), and `review-sweeper` for the cells (it writes only what a grep proves, and `duplication` is a judgement lens).
