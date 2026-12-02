# Direction

## Overarching

One rule decides which task owns a path, and every tomlctl site that matches a row's `files` against a path goes through it. Around that, each verb the audit found the orchestrator working around gets the missing flag or leaf, so a v2 run records the truth and the orchestrator never writes a store row or a throwaway script by hand.

What this optimises for: a record you can trust (no failed gate stored as a pass, no file silently dropped from a lane or a commit) and fewer orchestrator turns. What it gives up: a larger first milestone, and a module move inside `tomlctl/src/plan/` that later plans must build on.

Every task stays consistent with these expectations:

- **Refuse, never skip.** Input a verb cannot read is refused with the line or field it could not read. Nothing a verb receives is dropped without a word.
- **Additive output.** Existing output keys and shapes stay as they are; new information arrives as new keys, new flags or new leaves. A behaviour change that a caller could notice gets a capability feature name, registered by the last task of milestone A.
- **Plain error text.** A refusal says what was wrong and what to do, in one sentence, naming the flag or value.
- **No hand-matching left behind.** Where prose told the orchestrator to compare lists by hand, a verb now prints the answer, and milestone B points the prose at it.
- **Tests beside the code.** New tests go in the module's own `#[cfg(test)]` block or in the existing integration file a task names; no task adds a new file under `tomlctl/tests/`, because each new file needs a line in the shared `tomlctl/tests/it.rs`.
- **Docs in the same task.** A task that adds or changes a flag updates that verb's reference under `claude/skills/tomlctl/references/` in the same task, keeping each reference under its 600-line ceiling.

## Milestone A

All tomlctl work: the ownership module and its consumers, the gate-blocks refusal, the run verbs, the query fixes and the review verbs, then one task that registers every new capability, adds `capabilities --require` and bumps the version. Its external gate reinstalls tomlctl, so milestone B's text never names a verb the installed binary lacks.

Read the ownership rule as the base of the milestone: the consumer tasks swap their own membership or equality tests for `claims::owns` / `claims::overlaps` and the flow paths for `FlowPaths`, and change nothing else about what their verb reports. Shapes are in [claims.md](claims.md).

## Milestone B

The harness moves onto milestone A's verbs: the `verification` agent writes the blocks file through a helper, the implement-v2 engine's pre-flight, drain, report and finish steps call the new verbs, and finish.md stages and commits each commit-paths list through `--pathspec-from-file=-` rather than one argument per path, so a folder's thousand files fit, the apply-v2 and review-v2 engines use `review schedule --constraint` and the head rule the user chose, the plan-v2 engine passes `--new`, the milestone Workflow's pool tests folder overlap, and each carrier's pre-flight becomes one `tomlctl capabilities --require` call. Prose edits only say what to run and what it prints; they never restate a verb's flag table, which lives in the tomlctl references.
