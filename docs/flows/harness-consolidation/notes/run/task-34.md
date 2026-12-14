Status: done — commit-conventions carve-out keyed on ENGINE-AUTOCOMMIT: <engine>; /commit drops the execution-record warning and its flow resolve

```toml run-note
files_touched = ["claude/skills/commit-conventions/SKILL.md", "claude/skills/commit-conventions/references/generation-runbook.md", "claude/commands/commit.md"]

[[deviations]]
what = "Named the engines generically (the flow engines; plan, implement or apply) rather than by command name"
why = "Command names change at the rename milestone; the generic wording stays true before and after it, and keeps the accept check's ban on `/implement` Phase 2 text"
means = ""

[[deviations]]
what = "Added a Step 4 checklist line: the message contains no ENGINE-AUTOCOMMIT: line"
why = "D18 says the skill never writes the marker into the message; the checklist is where the skill self-validates the drafted message"
means = ""

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 34"
result = "pass"
```

## What changed

- `claude/skills/commit-conventions/SKILL.md`: the description and the When-to-apply trigger now name the flow engines' milestone, flow-store and approval commits. The `/implement` sentinel carve-out is now an "Engine carve-out (marker contract)": it detects `ENGINE-AUTOCOMMIT: <engine>` (`plan`, `implement`, `apply`) in the surrounding invocation context, skips the split offer, and says the marker is never written into the message. The Step 4 checklist refers to the engine marker and checks that the message does not carry it.
- `claude/skills/commit-conventions/references/generation-runbook.md`: the multi-commit example now reads "the implement engine commits twice per milestone". Line 14's "`/commit` or `/implement`" is unchanged, as survey-1 recommends.
- `claude/commands/commit.md`: removed the Phase 1 `flow resolve` block, the Phase 4 active-flow warning and the Notes bullet about the execution record. The Phase 2 note now says not to state the `ENGINE-AUTOCOMMIT:` marker. The phase headings are unchanged.
