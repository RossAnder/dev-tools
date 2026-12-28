Status: done — the pre-flight table requires the new features for `implement` and `plan`

```toml run-note
files_touched = ["claude/skills/flow-preflight/SKILL.md"]

[[provides]]
symbol = "Rows"
path = "claude/skills/flow-preflight/SKILL.md"
use = "the capabilities each flow engine requires of the installed tomlctl before it runs"
changed = "implement and apply now require the seven new features, and plan requires owner_symbol; an older binary stops at pre-flight"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 17"
result = "pass"
```

## What changed

`claude/skills/flow-preflight/SKILL.md`: the `implement` row's capability list gained `owner_symbol`, `run_note_owns`, `plan_view_planned`, `request_accept_check`, `minted_precedent`, `duplicates_own` and `milestone_size`. The `plan` row gained `owner_symbol`. The `apply` row reads the `implement` row, so it needed no edit.

Each of the seven names appears once in `tomlctl/src/cli/types/mod.rs`. An installed `tomlctl` older than these features now stops an engine at pre-flight until `cargo xtask install tomlctl` is run.
