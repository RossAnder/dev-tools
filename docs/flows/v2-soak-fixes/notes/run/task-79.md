Status: done — rewrote the agents audit --pattern help to list all default pattern classes

```toml run-note
files_touched = ["tomlctl/src/cli/types/cmd.rs"]

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 79"
result = "pass"
```

## What changed
tomlctl/src/cli/types/cmd.rs: the doc comment on the Audit `--pattern` arg now lists builds and suite runs, bun/node evals of scripts/ files, kills by image name, and git index changes, in four lines.
