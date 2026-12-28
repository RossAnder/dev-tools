Status: done — the README row and both worker bodies now say the listed owners are picked by words

```toml run-note
files_touched = ["tomlctl/README.md", "claude/agents/plan-worker-lite.md", "claude/agents/plan-worker-deep.md"]

[[reuse]]
need = "the rule for which owners the worker view lists"
found = "claude/skills/tomlctl/references/plan.md, plan view"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 54"
result = "pass"
```

## What changed

- `tomlctl/README.md`: the `plan_view_usable` row reads "the recorded owners closest to it in words".
- `claude/agents/plan-worker-lite.md` and `claude/agents/plan-worker-deep.md`: step 2 of the shared
  procedure block reads "the modules that own a concern your files touch or your task's words come
  close to", the same words in each.

The wording was compared with the rule in `plan.md`, `plan view`, which stays the one home of the
rule and was not edited. The gate's reproduce check was not run here, since it belongs to the gate.
