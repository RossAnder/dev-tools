Status: done — a taken-out task's edits are saved by save-patch.sh, and the gate and duplicate-check pages link to the cleanup page

```toml run-note
files_touched = [
  "claude/skills/implement-engine/references/area-cleanup.md",
  "claude/skills/implement-engine/references/gate.md",
  "claude/skills/implement-engine/references/duplicate-check.md",
]

[[reuse]]
need = "save the edits of a taken-out task as a patch that can be taken back"
found = "claude/skills/ui-capture/scripts/save-patch.sh"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 32"
result = "pass"
```

## What changed

- `area-cleanup.md`, section 6: one call to `save-patch.sh` replaces the hand-written patch and its proof; step 2 is conditioned on the script exiting 0.
- `gate.md`: the sentence on a second `timeout` now sends a cleanup milestone to section 6 of `area-cleanup.md`.
- `duplicate-check.md`: the mention of `area-cleanup.md` is a link.
