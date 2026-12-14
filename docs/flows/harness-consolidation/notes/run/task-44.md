Status: done — both implement agents read as standalone, ad hoc agents; their four exclusive shared blocks are rewritten in parity and the forbidden-ops hash is repinned

```toml run-note
files_touched = [
  "claude/agents/implement-deep.md",
  "claude/agents/implement-lite.md",
  "tomlctl/src/cli/dispatch/tests/blocks.rs",
  "claude/skills/backlog-capture/SKILL.md",
]

[[deviations]]
what = "Replaced 'orchestrator' with 'caller' throughout both agents' bodies and blocks, defined once in each opening as 'a person, or an orchestrator acting for one'"
why = "The outcome says a person or an ad hoc orchestrator picks and briefs the agent. 'Caller' covers both, where 'orchestrator' implied a flow carrier. The other option, keeping 'orchestrator', reads as if a harness must be present."
means = "survey-2 wording, which uses 'the caller' in some lines and leaves others alone"

[[deviations]]
what = "Changed the stash-required example id from R7 to F7, and 'parallel-batch sibling' to 'another agent'"
why = "R7 is a v1 review-ledger id and 'batch' is v1 dispatch vocabulary. F<n> is the v2 finding id the tag-form text now names."
means = "survey-2 :77-89 (keep the stash-required escape)"

[[deviations]]
what = "In backlog-capture SKILL.md, changed the Cross-cut surfaces sentence to say implement-deep tells the agent 'the caller reassigns those'"
why = "It quoted implement-deep's wording, which now says caller. The cheap-in-file removal itself follows the task action exactly."
means = "task action (cheap-in-file removal only)"

[[tangential]]
kind = "debt"
area = "claude/skills/backlog-capture/SKILL.md"
summary = "The cheap-fix routing list still cites flow-contract-apply-constraints' FILE-BUDGET header and 'this run's verification'. Both are v1 apply-flow vocabulary, and milestone C deletes that skill."
why = "After the v1 skills are deleted, the skill points at a contract that no longer exists"

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 44"
result = "pass"
```

## What changed

- `claude/agents/implement-deep.md`: the description is now an ad hoc trigger: judgement work, cross-file, outcome-level or security-sensitive, inside a named file set. The opening now says the caller hands over items (a change request, a finding or a task) together with a `files[]` set. Ids are whatever the caller gave. Removed: the in-run answer to cross-cut and stash-required, the `file_notes`/`new_files`/`deleted_files` sentence (now generic "marked new / marked deleted"), the FILE-BUDGET header, the `details`/`Action` field names, and the Cluster output header (now `## <ids> — applied N items`).
- `claude/agents/implement-lite.md`: the same changes, plus these. The description is now an ad hoc trigger. The vet promise is now "the caller may inspect". The spec fetch is now "the request carries it or names the command". The public-API skip no longer depends on where the change came from. `[vet-recommended]` is kept as a flag for the caller to inspect.
- Shared blocks, byte-identical in both agents (verify-shared-blocks.sh reports OK):
  - `implementer-verification`: `Acceptance` is now "the request".
  - `forbidden-working-tree-ops`: the recovery-protocol and rollback wording is removed. The store rule is now "never write a flow store (`tasks.toml`, `plan.toml`, a review store, `backlog.toml`) through any `tomlctl` write verb; read verbs are yours". `import-plan` and the execution record are gone.
  - `backlog-candidates`: the `cheap-in-file` fifth field and its paragraph are removed.
  - `implementer-report-lines`: "the caller collects it", and the rollback reference is now "a caller undoing your work".
  - `tomlctl-for-agents` and `file-edits` are untouched, as the constraint requires.
- `tomlctl/src/cli/dispatch/tests/blocks.rs`: the `forbidden-working-tree-ops` pin is now `0fd7581308d8b62928508abf17527d24080ec8318b47a441f926c243311548ac`. I computed it the way the shell verifier does (sha256 of the lines between the markers, CR stripped, each line ending in a newline). Before the edit I confirmed the method by reproducing the old pin.
- `claude/skills/backlog-capture/SKILL.md`: removed the `[ | cheap-in-file]` suffix on the TANGENTIAL line, the paragraph defining the field, and the two "A `cheap-in-file` line is a fix candidate" policy paragraphs. `rg cheap-in-file` finds nothing there.

The task check passed all 5 checks: format, the dispatch-tests narrow run, the shared-block lint, accept 0 and accept 1.
