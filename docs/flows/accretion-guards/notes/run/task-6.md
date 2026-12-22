Status: done — `apply_when.flow_at` makes a lens owed a cell or a waiver on a flow-bound code run at its depth and above

```toml run-note
files_touched = [
  "tomlctl/src/review/catalogue.rs",
  "tomlctl/src/review/cells/mod.rs",
  "tomlctl/src/review/cells/propose.rs",
  "tomlctl/src/review/cells/append.rs",
  "tomlctl/src/review/runs.rs",
  "tomlctl/src/review/digest.rs",
  "tomlctl/tests/review_propose_admission.rs",
  "tomlctl/tests/review_finish.rs",
  "claude/skills/review-lenses/SKILL.md",
  "claude/skills/tomlctl/references/review.md",
]

[[deviations]]
what = "An experimental lens is not picked by flow_at; only the project config or --lens +id picks it"
why = "The review-lenses skill says experimental status makes any entry opt-in whatever its activation says. A declared opt-in lens that is stable is picked, which intent-fidelity needs. The alternative, letting flow_at win over experimental too, would force an unproven lens onto every flow review."
means = ""

[[deviations]]
what = "A flow-bound lens is treated as a matched one at the ceiling: its slices merge down before it is cut, and nothing repeats while it stays cut"
why = "The spec settles its order and accountability but not the ceiling. The alternative, cutting it as an unmatched candidate is cut, would lose an owed lens that could still have fitted."
means = ""

[[tangential]]
kind = "debt"
area = "docs/design/review-system.md"
summary = "The design doc's lens field list and activation tiers name min_depth and always_at but not flow_at"
why = "The doc describes the apply_when keys in two places and now omits one; it is outside this task's files"
proposal = "Add flow_at to the apply_when list in the entry-type table, the selection order and the activation tiers paragraph; a later task of this milestone already edits the file"

[[checks]]
command = "tomlctl plan task-check --slug accretion-guards --task 6"
result = "pass"
```

## What changed

- `catalogue.rs`: `flow_at` joins `APPLY_WHEN_KEYS` and `ApplyWhen`, is parsed as a depth word, and is printed by `review catalogue` (`null` when unset). One unit test covers printing and a refused word.
- `cells/mod.rs`: `flow_bound(target)` answers whether the store is a flow's and that flow holds `plan.toml`, using the existing `store_slug` and `flow_plan`. `pick_lenses` and `coverage_accounting` take the answer as a parameter. The new tier `FlowBound` sits between `Forced` and `Signal`; a lens takes the earliest tier that picks it, so a floor or forced lens keeps its place. The key acts on the `code` family only. `min_depth`, a project `disable` and the rule that a lens with no scope file of its kinds is unmatched still apply.
- `cells/propose.rs`: the judgement sort ranks flow-bound lenses after forced and before signal-matched ones. `signal_matched` is now `matched`, since it covers flow-bound lenses too.
- `cells/append.rs`, `runs.rs`, `digest.rs`: each works out `flow_bound` once and passes it down.
- `review-lenses/SKILL.md` and `references/review.md`: the key is documented in the `apply_when` table, the activation section, the catalogue output and the repeat-pass rule.

The new integration tests cover the proposal order and accountability at quick, standard and deep, a flow without a plan, a flow-less store, an opt-in and an experimental lens, the accounting `review plan --ndjson` and `review digest` print, and the refusal and waiver at `run finish`.

The dispatch listed `catalogue.rs`, the review-lenses skill and `docs/design/review-system.md` as sibling files. The first two are also this task's own; their other holder, task 8, was pending and needs this task, so they were edited here.

No existing test outside the `flow_at` selection was run; the milestone gate covers them.
