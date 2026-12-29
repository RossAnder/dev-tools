Status: done — approval commits a plan's gates.toml entries, and its secret scan covers both flow halves and Linux and macOS home paths

```toml run-note
files_touched = ["claude/skills/plan-engine/references/approve.md", "claude/skills/plan-engine/references/write-and-prove.md"]

[[reuse]]
need = "committing a project config written during planning with the plan's first commit"
found = "claude/skills/plan-engine/references/approve.md step 4 handling of design-session files"
did = "followed"

[[tangential]]
kind = "question"
area = "claude/skills/plan-engine/references/elaborate.md"
summary = "The commit list in elaborate.md section 6 does not name .claude/gates.toml"
why = "If an elaboration writes a confirmed gate entry, the edit would be left uncommitted"

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 70"
result = "pass"

[[checks]]
command = "the new scan pattern run with grep -nE over four sample lines: C:, /home, /Users and a <user> placeholder"
result = "pass"
```

## What changed

- `approve.md`: step 2 scans everything step 4 commits, `.claude/flows/<slug>/` and `.claude/gates.toml` included, and the pattern matches `/home/<name>/` and `/Users/<name>/` but not a `<user>` placeholder. Step 4 checks, reviews and stages `.claude/gates.toml` in the first commit when Design wrote entries, and leaves it uncommitted in a `local` clone. Step 7 names it there among the files still to commit.
- `write-and-prove.md`: section 1 says approval's first commit stages the file.
