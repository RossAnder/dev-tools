Status: done — `permanently-green` now takes its severity from the Vacuous entry rule of falsifiability

```toml run-note
files_touched = ["claude/skills/review-lenses/checks/two-control-probe.md"]

[[provides]]
symbol = "Fence or finding mapping"
path = "claude/skills/review-lenses/checks/two-control-probe.md"
use = "severity of each probe verdict"
changed = "permanently-green is critical or major by the Vacuous entry rule, no longer always critical"

[[reuse]]
need = "severity of an accept check that cannot see its task's change"
found = "claude/skills/review-lenses/checks/falsifiability.md Vacuous entry"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 189"
result = "pass"
```

## What changed

`claude/skills/review-lenses/checks/two-control-probe.md`: the `permanently-green` line links to the Vacuous entry rule of `falsifiability.md` for its severity, as the `vacuous` line does. It still names the binding assertion and keeps the rule for a verdict reached by reading. `unsatisfiable`, `broken` and `guard-alone` stay `critical`.

The `vacuous` line and the split in the `plan-executor` lens were already in the working tree before this task's edit. The other listed files needed no edit.

The row was marked `in-progress` after the edit rather than before it.
