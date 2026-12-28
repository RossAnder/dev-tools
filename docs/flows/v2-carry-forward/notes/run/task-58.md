Status: done — gates-config.md says a single quote in a file name is escaped and the check runs on that file

```toml run-note
files_touched = ["claude/skills/tomlctl/references/gates-config.md"]

[[reuse]]
need = "wording for how a quote in a file name is substituted"
found = "claude/skills/tomlctl/references/gates-config.md, the paragraph on {files} and {file}"
did = "extended"

[[tangential]]
kind = "debt"
area = "claude/skills/tomlctl/references/gates-config.md"
summary = "The section on the files and fix forms says each named file is single-quoted, but quote in tomlctl/src/plan/task_check.rs leaves a name made only of ASCII alphanumerics and _./-+@%:,= unquoted"
why = "A reader writing a files form could wrap a placeholder expecting quotes that are not there"
proposal = "Say that a name is single-quoted when it holds a character outside that set"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 58"
result = "pass"
```

## What changed

`claude/skills/tomlctl/references/gates-config.md`: the sentence saying a file whose name holds `'` is never substituted and its check is reported unrun now says the quote is escaped and the check runs on that file, matching `quote` and `fill` in `tomlctl/src/plan/task_check.rs`. No other text changed.
