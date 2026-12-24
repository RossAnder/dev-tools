Status: done — a blind critic, the questions it answers, and the forked skill a builder starts it with are in place; no live critic has been run yet

```toml run-note
files_touched = [
  "claude/agents/ui-critic.md",
  "claude/skills/ui-critique/SKILL.md",
  "claude/skills/ui-critique/references/judging.md",
  "scripts/shared-blocks.toml",
]

[[deviations]]
what = "the skill also sets `background: false`"
why = "the documentation says a forked skill runs in the background by default and with fewer tools; an agent in a Workflow waits either way, but a call from any other place would not"

[[deviations]]
what = "the agent body holds the procedure and the note's form, and the skill only points at them"
why = "the test-set and directions Workflows start the critic directly with one line of flags, so it has to work without the skill's text"

[[deviations]]
what = "the critic runs `tomlctl capture check` on each candidate to find breaks"
why = "a `break` has to carry a locator that check gives, and the critic may measure nothing by eye"

[[deviations]]
what = "a candidate is better overall by the job first; character decides between two that do the job about equally well, and under a placeholder arrangement and parts do"
why = "the spec asks both questions and does not say how they make one `better`; job first follows the plan's intent, and naming tidiness as no difference keeps it from favouring the safer page"

[[deviations]]
what = "no frontmatter hook bars key.toml and the stores"
why = "whether it fires there is unverified, and the task rests on the note's own honesty; `## Seen by mistake` is where the critic says so"

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 23"
result = "pass"

[[sources]]
url = "https://code.claude.com/docs/en/skills.md"
query = ""
claim = "`background` applies only with `context: fork`, defaults to true, and `false` waits for the result in the turn that invoked the skill; an agent in a dynamic workflow waits for a forked skill even without it, since v2.1.295"
how_verified = "read in the page's raw Markdown"
fetched_at = 2026-12-24
version = "2.1.357"

[[sources]]
url = "https://code.claude.com/docs/en/skills.md"
query = ""
claim = "a forked skill's content is the subagent's prompt and the agent type gives the system prompt; `$ARGUMENTS` and `${CLAUDE_SKILL_DIR}` are substituted in the skill's content"
how_verified = "read through a page fetch that quoted the fields"
fetched_at = 2026-12-24
version = ""
```

## What changed

- `claude/agents/ui-critic.md` (new): the assignment from `surface-args`, how to look, what never to open, and the note's
  block with every key the reader parses. Model and effort are those of `ui-inspector`.
- `claude/skills/ui-critique/references/judging.md` (new): the questions, in the order the task gives. It holds no example
  surface, so nothing in it can match a test pair.
- `claude/skills/ui-critique/SKILL.md` (new): opens by stopping any agent whose own instructions do not begin with
  "You are the UI critic", then hands the flags over.
- `scripts/shared-blocks.toml`: the critic carries `research-delivering`.

The rules on the block were taken from its reader in `tomlctl/src/plan/critique.rs`: `better` is the first of `order`, a
dull candidate has a `bolder` move, and a candidate judged alone leaves out `better` and `order`.

## Not checked

- No critic was started. How well it judges is for the test set to say.
- `surface-args` was tried on one test pair, which had no captures yet, so it was refused. The block's template parses as
  TOML; no filled note was put through `plan critique read`.
