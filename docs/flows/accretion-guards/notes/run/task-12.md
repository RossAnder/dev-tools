Status: done — the flow-preflight skill holds the seven checks once and one row per engine

```toml run-note
files_touched = ["claude/skills/flow-preflight/SKILL.md"]

[[tangential]]
kind = "question"
area = "claude/commands/apply.md"
summary = "The apply pre-flight does not check that the commit hooks are set, while the implement pre-flight does"
why = "Apply's milestones are committed by the same engine, so in a clone without core.hooksPath those commits skip the hook silently"
proposal = "Add check 7 to the apply row of the flow-preflight skill"

[[checks]]
command = "tomlctl plan task-check --slug accretion-guards --task 12"
result = "pass"
```

## What changed

`claude/skills/flow-preflight/SKILL.md` (new): the checks in run order, what each prints on failure
with one rule that a failure stops the command, and the table of eight rows.

- Each row lists the check numbers its engine runs today, so no engine gains or loses one.
- The table has a **Names of** column for a row that builds on another: `apply` on `implement`, and
  `optimise` and `review-plan` on `review`. `optimise` has no names of its own, so its last cell is
  a dash. The last cell otherwise holds only comma-separated names in one code span, which a test
  can parse without meeting an engine name.
- `review-plan` repeats none of the `review` row's names, only the four that plan-flow.md alone holds.
- The harness note at the end keeps the fallback `/backlog` and `backlog-clear` need where there is
  no skill tool.

I compared the rows with the lists at HEAD: the only differences are the names this flow adds, and
every name in the table is in the working tree's `tomlctl/src/cli/types/mod.rs`. The installed
binary may lack the newest ones until the milestone gate installs it.
