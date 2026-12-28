Status: done — an agent holding both skills is told which one rules, checkers may refute what the skill allows, and scratch is no longer named after the lens

```toml run-note
files_touched = [
  "claude/skills/research-methods/SKILL.md",
  "claude/skills/research-methods/references/codebase-review.md",
  "claude/skills/review-method/SKILL.md",
  "claude/skills/review-method/references/verifying.md",
]

[[provides]]
symbol = "Method"
path = "claude/skills/review-method/SKILL.md"
use = "says which of review-method and research-methods rules on a review finding"
changed = "names the points where the research-methods bar and its steps 6 and 7 give way"

[[reuse]]
need = "the rule on what a checker may refute"
found = "claude/skills/review-method/SKILL.md Verdicts table"
did = "followed"

[[reuse]]
need = "the rule on naming a scratch folder"
found = "the scratch rule in each agent body"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 163"
result = "pass"
```

## What changed

- `claude/skills/research-methods/SKILL.md`: The bar opens with one line sending an agent that also holds `review-method` there for kinds, severities, documented choices, prior findings and the coverage note. The bar itself is unchanged for every other agent.
- `claude/skills/review-method/SKILL.md`: the Method section says everything else about a review finding is that page's, and lists the points where the two skills differ.
- `claude/skills/review-method/references/verifying.md`: the last section is now `checker — refuted` and also allows a `cleanup` row on a mechanical lens, which matches the check in `tomlctl/src/review/verdict.rs`. The opening lists `path#id` among the citation forms. A search of the skills, agents, commands, scripts and tomlctl sources found no other use of the old heading.
- `claude/skills/research-methods/references/codebase-review.md`: scratch goes in the agent's own subdirectory, named as its own rules say. A review agent reads the store only as `review-method` says; the listing commands are for any other agent given no other way to read it.

The research agents and the plan investigator still name scratch after their lens in their own bodies. The finding relies on that rule, so it stays.
