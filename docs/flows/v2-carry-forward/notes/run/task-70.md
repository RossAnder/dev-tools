Status: done — run-milestone.md now says a refused launch turns on the files as they are now

```toml run-note
files_touched = ["claude/skills/implement-engine/references/run-milestone.md"]

[[reuse]]
need = "the words for a refused premise verdict"
found = "tomlctl/src/plan/emit.rs refuse_stale_premises"
did = "followed"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 70"
result = "pass"
```

## What changed

`claude/skills/implement-engine/references/run-milestone.md`: the sentence on a refused `launch-args` call now says the premise carries no verdict recorded on the files as they are now, from a skipped premise run or a file edited since it, in place of a verdict at the current `HEAD`.
