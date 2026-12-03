Status: done — question-guard plugin built, validated and tested (9 pass); marketplace entry added

```toml run-note
files_touched = [
  "claude/plugins/question-guard/.claude-plugin/plugin.json",
  "claude/plugins/question-guard/hooks/hooks.json",
  "claude/plugins/question-guard/hooks/register.ts",
  "claude/plugins/question-guard/hooks/register.test.ts",
  "claude/plugins/question-guard/README.md",
  "claude/plugins/.claude-plugin/marketplace.json",
]

[[deviations]]
what = "The tests stand up their own versioned in-memory store through store.get/store.set hooks instead of the kit's mock.store"
why = "The test's $ has no store noun (validate: TS2339 'store' does not exist on type 'Engine'), so a mock.store could not be read back to assert the per-rule counts"
means = "follow the plugin-authoring types and test kit"

[[deviations]]
what = "Added a README.md inside the plugin folder (install line, store keys, checks)"
why = "claude plugin validate's directory profile flags a missing README (README_TRIVIAL) and the README carries the user-scope install line D25 names; it changes no behaviour"
means = ""

[[deviations]]
what = "Ran claude plugin validate and claude plugin test although both accept checks are Run by: gate"
why = "validate is the plugin's compile/type check, and the detail asks the run note to record whether a five-option call reaches the hook, which only the test run shows; neither touches the cargo build lock"
means = ""

[[tangential]]
kind = "question"
area = "claude/plugins/question-guard"
summary = "Under claude plugin test, $.tool.check with a five-option AskUserQuestion input reaches the hook (no schema validation in the kit); whether a live session rejects such input before tool.check is still unobserved"
why = "If the engine rejects it first, the option-count rule's >4 branch never fires live and its denial count stays 0 regardless of behaviour, which matters when the trial is judged"

[[checks]]
command = "claude plugin validate claude/plugins/question-guard"
result = "pass"

[[checks]]
command = "claude plugin test claude/plugins/question-guard"
result = "pass"

[[checks]]
command = "claude plugin validate claude/plugins"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "fail"
```

## What changed

- `claude/plugins/question-guard/.claude-plugin/plugin.json`: manifest, name `question-guard`, version 0.1.0.
- `claude/plugins/question-guard/hooks/hooks.json`: `{ "modules": ["./register.ts"] }`.
- `claude/plugins/question-guard/hooks/register.ts`: a `tool.check` hook on `{ tool: 'AskUserQuestion' }`. `breaches(input)` finds every broken rule: `option-count` when any question has fewer than 2 or more than 4 options; `asks-to-type` when a label or description matches `\b(tell me|type your|type it)\b` case-insensitively, or a label opens with the whole word `specify` or `describe`. A call with no breach returns `next(e)`; the number of questions is never judged. On a breach it increments `denials.<rule>` in `$.store` once per rule broken (versioned compare-and-set, three tries, every store error swallowed) and returns `{ decision: 'deny', reason }` with the first breach's one-line fix, count before typing. Registered with `.catch(() => ({ decision: 'deny', reason }))` so a failed guard does not fail open. Reason texts: `Question '<header>' has N option(s): give 2 to 4, adding a leave-it option such as 'Not now', or ask it in plain chat.`, `Question '<header>' has N options: give 2 to 4, merging or dropping the rest, or split it into two questions.`, and `Option '<label>' asks the user to type: drop it and add 'or pick Other and tell me' to the question.`
- `claude/plugins/question-guard/hooks/register.test.ts`: 9 tests. A conforming four-question call passes, with nothing counted. An option described as "the finding does not specify a round" passes, and typing words that ask nothing of the user also pass ("Keep the type itemised", "the items describe each type"). One option is denied and counted. Five options are denied and counted. Each typing phrase is denied with the exact fix text and counted 5 times. A call breaking both rules counts each rule once. A store that refuses still denies the call. Another tool is left alone.
- `claude/plugins/question-guard/README.md`: what it guards, `claude plugin install question-guard@dev-tools-local --scope user`, the store keys, the uninstall line and the checks.
- `claude/plugins/.claude-plugin/marketplace.json`: second entry `{ name: "question-guard", source: "./question-guard", description }` beside lumina's. `claude plugin validate claude/plugins` passes.

## Five-option call: denied by the hook

Under `claude plugin test`, `$.tool.check({ tool: 'AskUserQuestion', input })` with a five-option question reached the hook and came back `deny` with the option-count reason; the kit did not reject it before the hook. The tool's input schema documents "Must have 2-4 options". Whether a live session validates input before `tool.check` is not observed here (see the tangential entry).

## Checks

- `claude plugin validate claude/plugins/question-guard`: passed. It warns about a missing `author` and icon, as lumina's manifest does. Its hooks line reads `gating hook with .catch: tool.check{tool=AskUserQuestion}`, calls `$.store.get, $.store.set`.
- `claude plugin test claude/plugins/question-guard`: 9 pass, 0 fail.
- `cargo test ... cli::dispatch::tests`: run because a `claude/**/*.md` file (the plugin README) was added. It failed to compile with E0063: `MilestoneSpec` is missing `base_copies`, `base_links`, `gate_locks` at `tomlctl/src/plan/lane.rs`. That comes from a sibling's in-flight edit of `tomlctl/src/tasks/schema.rs`, a file this task does not hold, so the dispatch tests did not run. The gate's run covers the README.

The plugin is not installed; installing it at the end of milestone B is the plan's step, not this task's.
