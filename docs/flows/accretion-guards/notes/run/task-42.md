Status: done — the worker view's description now names the Generators and Owners lists

```toml run-note
files_touched = ["claude/skills/tomlctl/references/plan.md"]

[[checks]]
command = "tomlctl plan task-check --slug accretion-guards --task 42"
result = "pass"
```

## What changed

`claude/skills/tomlctl/references/plan.md`: the `worker` entry under `plan view` gained one sentence saying the view prints a Generators list and an Owners list under the row's files, each left out when empty, with links to `generated.md` and `owners.md`. Checked against `task_block`, `generator_lines`, `owner_lines` and `bullets` in `tomlctl/src/plan/view.rs`, and both link headings exist.
