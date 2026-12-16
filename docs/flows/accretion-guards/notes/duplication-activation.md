Verdict: `duplication` is a signal-less `candidate` (claude/skills/review-lenses/lenses/duplication.md:8) that runs only if budget allows and is never owed a waiver; `always_at` cannot fix that because it matches one depth exactly (tomlctl/src/review/cells/mod.rs:456). The least change is one prose edit: add `--lens +duplication` beside `+intent-fidelity` in claude/skills/review-engine/references/compose.md:33. It shares intent-fidelity's whole-scope cell at no extra cost, but tomlctl does not enforce it, since a `--lens` add owes no waiver (mod.rs:382). A flow-bound review sees base = the parent of the oldest unreviewed stamp and a scope of the stamped files. Earlier copies sit below base and are reachable only through a whole-tree search.

```toml sources
read_at = "76465e0182cb1294b5fc4b540be6ea4a6997d39a"
dirty = []

[[source]]
path = "claude/skills/review-lenses/lenses/duplication.md"
line = 8
claim = "duplication is activation = candidate, slice = whole-scope, with no apply_when, so no signal ever matches it"

[[source]]
path = "claude/skills/review-lenses/lenses/duplication.md"
line = 41
claim = "Does not flag: copies outside the scope that the change did not add to"

[[source]]
path = "tomlctl/src/review/cells/mod.rs"
line = 456
claim = "always_at fires only when it equals the run's depth, never at that depth and above"

[[source]]
path = "tomlctl/src/review/cells/mod.rs"
line = 485
claim = "a pick is accountable (owes a cell or a waiver) unless it is a Candidate with zero signal hits"

[[source]]
path = "tomlctl/src/review/cells/mod.rs"
line = 382
claim = "coverage_accounting (digest, plan append, run finish) calls pick_lenses with no forced lenses, so a --lens + add is not accountable"

[[source]]
path = "tomlctl/src/review/cells/propose.rs"
line = 434
claim = "Forced (--lens +id) judgement lenses rank right after floor lenses; AlwaysAt and unmatched candidates rank last (436)"

[[source]]
path = "tomlctl/src/review/cells/propose.rs"
line = 150
claim = "bundle merges a lens into an existing same-mode cell with an identical slice that has room (max 3 at standard, 2 at deep)"

[[source]]
path = "claude/skills/review-engine/references/compose.md"
line = 33
claim = "the flow-bound addition: --lens +intent-fidelity on every code run bound to a flow with plan.toml, unless the user passes -intent-fidelity"

[[source]]
path = "claude/skills/review-lenses/lenses/intent-fidelity.md"
line = 9
claim = "intent-fidelity is whole-scope, so a forced duplication bundles into the same cell"

[[source]]
path = "claude/skills/review-lenses/SKILL.md"
line = 116
claim = "candidate tier: proposed as budget allows; only a candidate whose signals matched owes a waiver when it is cut"

[[source]]
path = "tomlctl/src/review/bounds.rs"
line = 239
claim = "flow-bounds base is the first parent of the oldest stamp left after --unreviewed removes the covered ones"

[[source]]
path = "tomlctl/src/review/runs.rs"
line = 256
claim = "--unreviewed drops the stamps finished runs cover; only the remaining stamps are recorded on the run (265)"

[[source]]
path = "claude/skills/review-engine/SKILL.md"
line = 102
claim = "a flow-bound run with stamps uses --flow-bounds; scope is the union of files the stamped commits touch; --unreviewed after an earlier finished run"

[[source]]
path = "claude/skills/implement-engine/references/checkpoint.md"
line = 64
claim = "a checkpoint review runs /review --flow <slug>, bounded to milestones no review has covered"

[[source]]
path = "claude/skills/review-method/SKILL.md"
line = 191
claim = "a judgement finding's file must lie inside the cell's slice; instances (line 77) lists the other sites"
```

## Answer

**How the decision is made.** `pick_lenses` (mod.rs:441-498) puts each lens in one of five tiers: Floor, Forced (`--lens +id` or an enabled opt-in), Signal, AlwaysAt and Candidate. `always_at` counts only on an exact depth match (`== Some(run.depth)`, mod.rs:456), so `always_at = "standard"` would leave `duplication` out at deep. The proposal admits Floor first, then Forced, then signal-matched lenses, then AlwaysAt and plain candidates (propose.rs:431-437). It cuts the rest at the ceiling with reason `ceiling`.

**Which omissions need a waiver.** A pick owes a cell or a waiver unless it is a Candidate with zero signal hits (mod.rs:485). The waiver check that `digest`, the `review plan` append and `run finish` read is `coverage_accounting`, which calls `pick_lenses` with `forced = &[]` (mod.rs:382). That has two consequences:

- `duplication` has no `apply_when.signals`, so it is never matched and never owed a waiver. Today it runs only when the ceiling has room.
- Lenses added through `--lens +id`, including the compose.md:33 `+intent-fidelity`, are not enforced at finish either.

**The least change.** Extend compose.md:33 so that `--lens +duplication` is also added on flow-bound code runs at `standard` and `deep` (add `--lens +duplication` there, or a sibling bullet), with the same `-duplication` user override. This is one prose edit with no code change. `duplication` would then rank as Forced, ahead of every signal-matched lens. Both it and intent-fidelity are whole-scope judgement lenses, so `bundle` puts them in one cell: the cost is zero extra cells whenever intent-fidelity is already there.

What this change does not give you: if the orchestrator drops the lens later, no waiver is demanded. Making the waiver binding needs a code change, `needs-plan`:
- either a flow-bound tier in `pick_lenses` and `coverage_accounting`, which would need the run to know it is flow-bound, for example from its `stamps`;
- or making `always_at` mean "this depth and above" (catalogue.rs:1820, mod.rs:456), which would also change the documented `always_at = "deep"` semantics. Even then it would apply to flow-less runs too.

**What base and scope the review sees.** A flow-bound run with stamps uses `--flow-bounds`:
- base is the first parent of the oldest stamp (bounds.rs:239);
- head is the newest stamp, or HEAD when there are follow-up commits;
- scope is the files the stamped commits touch.

After any finished code run, the review and its checkpoint form pass `--unreviewed` (runs.rs:256; checkpoint.md:64). The run then holds only the new stamps, so copies from earlier milestones sit below base and outside scope. Earlier copies can still be counted. They exist in the HEAD tree, and the lens's first probe searches the whole tree for every added value. A new in-scope copy "adds to" them, so duplication.md:41 does not exclude it, and the finding anchors in scope with the earlier copies as `instances`. However, the run does not record which earlier copies the same flow made. If that origin matters, the composer would have to put the flow's earlier stamped files into the cell's `question`.

## Findings

- **Library/API or file**: tomlctl/src/review/cells/mod.rs:456 `pick_lenses`
- **Source**: file read at HEAD 76465e0; `let always = lens.apply_when.always_at == Some(run.depth);`
- **Evidence-grade**: high
- **Finding**: `always_at` is an exact-depth match, so it cannot express "standard and above". On its own it is not the right lever.
- **Details**: The catalogue parses it as a single `Depth` word (catalogue.rs:1820). review-lenses/SKILL.md:115 documents `always_at = "deep"` as "proposes it at deep", which is consistent with equality. Setting `always_at = "standard"` on duplication.md would add AlwaysAt at standard only, owed a waiver, on every code run, flow-bound or not.
- **Counter**: A Depth comparison elsewhere (for example in `bind_cell`) that widens always_at; none was found in the always_at sweep, which hit only catalogue.rs and cells/mod.rs.
- **Impact on plan / report**: Do not use `always_at` alone. Changing it to "at or above" is a code change to tomlctl/src/review/cells/mod.rs and catalogue.rs plus a doc change, `needs-plan`.

- **Library/API or file**: tomlctl/src/review/cells/mod.rs:382 `coverage_accounting`
- **Source**: file read; `pick_lenses(&catalogue, run, &signals, &scope, &[])`, plus `accountable: tier != Tier::Candidate || hits > 0` at mod.rs:485
- **Evidence-grade**: high
- **Finding**: Neither a signal-less candidate nor a lens added through `--lens +id` owes a waiver at digest or run finish. A compose.md-only change makes duplication run but does not enforce it.
- **Details**: The doc comment at mod.rs:366-369 states that matching ignores the command-line `--lens` edits. The proposal's own `unselected` does list a cut Forced pick (propose.rs `leave_out` with `accountable` true), but that list is advisory output; it is not the finish gate.
- **Counter**: A second waiver gate that reads the run's recorded `--lens` flags. None is visible in runs.rs:972 or digest.rs:108, both of which call `coverage_accounting`.
- **Impact on plan / report**: Decide whether a prose rule is enough, as intent-fidelity has today, or whether to add a flow-bound tier that tomlctl enforces (`needs-plan`, touching cells/mod.rs, propose.rs and the review-lenses SKILL.md tier list).

- **Library/API or file**: claude/skills/review-engine/references/compose.md:33
- **Source**: file read; the `--lens +intent-fidelity` flow-bound bullet; propose.rs:434 (Forced rank 1) and propose.rs:150 (`bundle` on an identical same-mode slice)
- **Evidence-grade**: high
- **Finding**: Adding `--lens +duplication` under the same flow-bound condition, gated on depth ≠ quick, is the least change that makes it run on every flow-bound code review at standard and deep.
- **Details**: duplication.md:9 and intent-fidelity.md:9 are both `slice = "whole-scope"` judgement lenses, so the second one bundles into the first's cell; the per-cell maximum is 3 at standard and 2 at deep (mod.rs:74). tomlctl/tests/review_replay.rs:293 replays a proposal with `+intent-fidelity`, and it would need no change unless the plan wants duplication covered there.
- **Counter**: If a third forced whole-scope lens fills the cell at deep (maximum 2), duplication needs its own cell and competes for ceiling room. Forced still outranks every non-floor tier, though, so it is admitted unless the floor exhausts `jroom`.
- **Impact on plan / report**: One edit to compose.md. If it should be replayed, optionally add a `+duplication` arg in review_replay.rs.

- **Library/API or file**: tomlctl/src/review/bounds.rs:239 `compute`; tomlctl/src/review/runs.rs:256
- **Source**: file read; `resolve_rev(root, "base", &format!("{oldest}^"))`, and `--unreviewed` partitions out the covered stamps before `compute`
- **Evidence-grade**: high
- **Finding**: On a later flow-bound review, which checkpoints run with `--unreviewed`, base is the parent of the oldest unreviewed stamp and scope is only the files those stamps touch. Earlier same-flow copies are below base and outside scope.
- **Details**: runs.rs:265 records only the remaining `stamps` on the run. Finder findings must anchor inside the slice (review-method SKILL.md:191), and the earlier copies go in `instances` (at most 50 paths, SKILL.md:77). The lens's whole-tree probe sees them in the HEAD tree, but nothing in the run tells the finder which commits made them.
- **Counter**: A whole-flow run without `--unreviewed`, which the user can request (review-engine SKILL.md:102), puts every milestone's files in scope, so the earlier copies are in scope too.
- **Impact on plan / report**: Counting earlier copies needs no change to base or scope, only the existing whole-tree search. Attributing them to the flow needs a compose edit that writes the flow's earlier stamped files into the duplication cell's `question`, readable from `tomlctl tasks list --slug <slug> --select id,commit`.

Coverage: read in full compose.md, duplication.md, cells/mod.rs:330-536, propose.rs:90-180 and 340-640, and bounds.rs:150-280; read targeted sections of review-lenses SKILL.md:40-120, review-engine SKILL.md:100-118, runs.rs:245-295 and checkpoint.md. Ran an rg sweep for `always_at`, `intent-fidelity` and `apply_when` across claude/ and tomlctl/. Candidates ruled out: a project-layer `[override.duplication]` (it applies only in this repo, has the same equality semantics and is not flow-aware), and a new vocabulary signal (no flow-bound detector exists, so it would need code). Neither verdict depends on a build or a test run.
