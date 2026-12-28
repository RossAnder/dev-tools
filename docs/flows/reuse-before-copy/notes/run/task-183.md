Status: done — a textless dismiss, park or resolve pick is applied, the triage actions are listed once, and a flaky test is filed under its path

```toml run-note
files_touched = ["claude/skills/backlog-capture/SKILL.md", "claude/commands/backlog.md", "claude/agents/verification.md"]

[[reuse]]
need = "what a pick without typed text records as its reason"
found = "claude/skills/dialogue/SKILL.md rule on reasons"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 183"
result = "pass"
```

## What changed

- `claude/commands/backlog.md`: the drain's Answers bullet applies a dismiss, park or resolve picked without `text`, recording the reason the question's prompt gave that pick, or else the picked option; `text` overrides it. The decline for a `promote` with no valid target stays. The empty-answer rule's `prompt` now says what reason each pick would record. The option labels are unchanged.
- `claude/skills/backlog-capture/SKILL.md`: the list of glimpse's triage actions under Who writes now includes take and park; the `status` paragraph refers to the triage actions without repeating the list.
- `claude/agents/verification.md`: the `TANGENTIAL:` line for a flaky test puts the test's path (else the crate or package) in the area field and the test id in the summary, in both the template and the example.
