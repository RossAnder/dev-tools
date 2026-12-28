Status: done — a gate probe may read over the network, and the drain judges every audited segment a default pattern or gate command matches

```toml run-note
files_touched = ["claude/skills/implement-engine/references/run-milestone.md", "claude/skills/implement-engine/references/drain.md"]

[[provides]]
symbol = "Gate probes"
path = "claude/skills/implement-engine/references/run-milestone.md"
use = "what a stored gate probe may do when it is read at the pick"
changed = "a probe that only reads over the network is run, where it was refused before"

[[provides]]
symbol = "What the run's agents ran"
path = "claude/skills/implement-engine/references/drain.md"
use = "how each command the agents audit reports is judged allowed or a breach"
changed = "every segment matching a default pattern is judged; index changes, kills by name and evaluated scripts/ imports are always breaches"

[[reuse]]
need = "the list of commands an agents audit reports"
found = "claude/skills/tomlctl/references/agents.md, the --pattern row of the flag table"
did = "called"

[[reuse]]
need = "what a gate probe may do"
found = "claude/skills/implement-engine/references/run-milestone.md, Gate probes"
did = "extended"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 179"
result = "pass"
```

## What changed

- `run-milestone.md`, "Gate probes": states the probe's own rule. A line that only reads is a probe, a network read included; a line that writes or builds is not, and the gate itself is never one. The premise rule in step 3 is unchanged.
- `drain.md`, "What the run's agents ran":
  - The partial list of reported commands is replaced by a link to the default patterns in `agents.md`.
  - Every segment that matches a default pattern or holds a gate command is judged. A segment that only quotes such a command, such as a `grep` for it, stays neither allowed nor a breach, as the page already said of reading segments and as `agents.md` implies by calling a row a lead.
  - The `cli::dispatch::tests` bullet is gone from the allow list; the bullet on a worker's own narrow test covers it.
  - A git command that changes the index, a kill by name and an evaluated import of a file under `scripts/` are always breaches, whatever check they match.
