Status: done — elaborate.md commits lens notes, covers the checks silent while deferred, dry-runs base declarations and surfaces one-way doors before the flip

```toml run-note
files_touched = ["claude/skills/plan-engine/references/elaborate.md"]

[[reuse]]
need = "settle a check warning and dry-run a milestone's base declarations"
found = "claude/skills/plan-engine/references/prove.md sections 4a and 4d"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 71"
result = "pass"
```

## What changed

`claude/skills/plan-engine/references/elaborate.md`:

- Opening: the parenthesis says several checks stay silent while the milestone is deferred, and points at sections 4a and 5.
- Section 4a: each row's `files` is read against `.claude/generated.toml`, where the project has one.
- Section 4d: a deferred milestone's base links, copies and overlays are dry-run by prove.md's **Base declarations** paragraph.
- Section 5: the **Before the flip** step opens the section; every warning of the second check is settled before the commit. The sentence giving the reason for the second check now names all the checks that were silent, not `plan/accept-no-check` alone.
- Section 6: the commit list holds the investigator lens notes of this elaboration.
