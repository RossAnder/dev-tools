Status: done — Step 5 allows newlines in quoted values, detection.md lists the missing commitlint names, and log inference no longer yields `custom`

```toml run-note
files_touched = ["claude/skills/commit-conventions/SKILL.md", "claude/skills/commit-conventions/references/detection.md"]

[[provides]]
symbol = "Step 5: Execute the commit"
path = "claude/skills/commit-conventions/SKILL.md"
use = "pass a commit message to git, with a wrapped body and several footers"
changed = "a single-quoted -m value may hold newlines; all footers go in the last -m, one per line"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 231"
result = "pass"
```

## What changed

- `claude/skills/commit-conventions/SKILL.md`: Step 2 gives the log inference set as `{conventional-commits, gitmoji, plain}`. Step 5 allows newlines inside a single-quoted value, says where the body wraps and where footers go, and shows an example with two footers. The ban on heredocs, here-strings and `-F` stays.
- `claude/skills/commit-conventions/references/detection.md`: section 2.1 headings add `.commitlintrc` with no extension and `.commitlintrc.{js,cjs,mjs,ts,cts,mts}`; section 5 says three dialects.
