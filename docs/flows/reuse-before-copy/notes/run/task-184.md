Status: done — the skill's Step 5 alone says how a message reaches git, in single quotes, and /commit points there

```toml run-note
files_touched = ["claude/commands/commit.md", "claude/skills/commit-conventions/SKILL.md", "claude/skills/commit-conventions/references/examples.md"]

[[deviations]]
what = "The commitlint line under Step 4 now single-quotes the draft and points at Step 5; no finding names that line"
why = "It double-quoted the message, the form Step 5 now forbids, so the page would have contradicted itself. Leaving it and only reporting it was the alternative"
means = ""

[[deviations]]
what = "Step 5 no longer claims to be portable to cmd"
why = "cmd does not treat single quotes as quoting, so the claim is false for the new form"
means = ""

[[provides]]
symbol = "Step 5: Execute the commit"
path = "claude/skills/commit-conventions/SKILL.md"
use = "how a commit message is passed to git, and how to quote it in bash and PowerShell"
changed = "each -m value goes in single quotes, never double; cmd is no longer covered"

[[reuse]]
need = "how a commit message is passed to git"
found = "claude/skills/commit-conventions/SKILL.md Step 5"
did = "extended"

[[tangential]]
kind = "debt"
area = "claude/skills/implement-engine/references/finish.md"
summary = "The engines' commit command templates still show a double-quoted `-m \"<message>\"`: finish.md:49 and 121, run-milestone.md:34, and plan-engine/references/elaborate.md:373"
why = "An agent that fills the template as printed lets bash run a name in backticks, which the commit-conventions skill's Step 5 now forbids"
proposal = "Write the templates with single quotes, `-m '<subject>'`, and leave the quoting rule to Step 5"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 184"
result = "pass"

[[sources]]
url = "https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_quoting_rules"
query = ""
claim = "In PowerShell a single-quoted string is passed verbatim, an apostrophe inside it is written doubled, and a curly quotation mark counts as a normal one"
how_verified = "read on the official page, not run: PowerShell is not installed on this machine"
fetched_at = 2026-12-28
version = "7.6"
```

## What changed

- `claude/commands/commit.md`: the heredoc, its two paragraphs and the `git commit -F -` option text are gone. On Approve, the commit is run as the skill's Step 5 says. The opening and Phase 2 now say that Step 5 is used, after the user's approval.
- `claude/skills/commit-conventions/SKILL.md`: Step 5 passes each `-m` value in single quotes, says what double quotes do to a backtick, `$` and `!`, and gives the apostrophe form for bash and for PowerShell. The custom regex key is `header_regex`. The checklist holds a scope to the list only when `require_scope = true`.
- `claude/skills/commit-conventions/references/examples.md`: the "wip" entry recommends neither `--no-verify` nor a stash.

The bash form was tried with `printf '%s\n'`: backticks, `$`, `!`, double quotes and an apostrophe all came through unchanged. The PowerShell form rests on the documentation alone. How PowerShell hands an embedded double quote on to git was not looked into, and Step 5 says nothing about it.
