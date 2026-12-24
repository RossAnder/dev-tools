# claude-code

## A skill with `context: fork` runs in the background unless `background` is false

`background` applies only with `context: fork` and defaults to true; `false` waits for the result in the turn that invoked the skill. An agent in a dynamic workflow waits for a forked skill even without it, since v2.1.295.

- url: https://code.claude.com/docs/en/skills.md
- how_verified: read in the page's raw Markdown
- fetched_at: 2026-12-24
- version: Claude Code 2.1.357
- from: ui-design-path task 23

## A forked skill's content is the subagent's prompt

The agent type gives the system prompt. `$ARGUMENTS` and `${CLAUDE_SKILL_DIR}` are substituted in the skill's content.

- url: https://code.claude.com/docs/en/skills.md
- how_verified: read through a page fetch that quoted the fields
- fetched_at: 2026-12-24
- from: ui-design-path task 23
