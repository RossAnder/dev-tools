Status: done — plan.md now names the two forms that read no flow, the reading verbs, the `plan surface` writer of tasks.toml and the missing Contents links

```toml run-note
files_touched = ["claude/skills/tomlctl/references/plan.md"]

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 75"
result = "pass"
```

## What changed

`claude/skills/tomlctl/references/plan.md`:

- The `--slug` sentence excepts `plan critique score` and `plan emit surface-args --pair`.
- The read-bundle list adds `next`, `surface list`, `critique open` and `read`, `page`, `duplicates`, `progress` and `request list`. It also adds `task-check`, whose `--help` lists both read flags.
- The `tasks.toml` row's writers include `plan surface`.
- Contents gains entries for `surface`, `page`, `critique`, `duplicates`, `request`, and `progress` with `drain`.
- The opening paragraph names `plan-progress.md`.

The three findings still held against the code after the two tasks this one waited on. The accept check `review reproduce-status` is run by the gate.
