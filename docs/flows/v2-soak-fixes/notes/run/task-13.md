Status: done — plan check now reports plan/spec-git-index

```toml run-note
files_touched = ["tomlctl/src/plan/check.rs", "tomlctl/src/plan/check/git_index.rs", "claude/skills/tomlctl/references/plan.md"]

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 13"
result = "pass"
```

## What changed
The work was already in place from an earlier attempt; I verified it and ran the task check (5 pass).

- `tomlctl/src/plan/check/git_index.rs`: new finding `plan/spec-git-index` (warning). It scans action, detail, means and accept checks for git rm, add, mv, stage, commit and restore --staged. Git reads are ignored. It has two unit tests named `spec_git_index_*`.
- `tomlctl/src/plan/check.rs`: declares the module and calls it in `findings`.
- `claude/skills/tomlctl/references/plan.md`: class table row added. A separate `task-result.json` wording edit in the same file belongs to another task.
