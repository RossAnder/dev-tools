Status: done — the drain and re-entry steps name `plan drain`, and the engine names the progress feed

```toml run-note
files_touched = ["claude/skills/implement-v2-engine/references/drain.md", "claude/skills/implement-v2-engine/references/reentry.md", "claude/skills/implement-v2-engine/SKILL.md"]

[[deviations]]
what = "A drained milestone runs drain steps 1 to 5a and step 6's replan as usual, but relaunches nothing and runs no gate, going straight to finish.md step 8's report"
why = "The action says relaunch nothing and report the held rows; skipping the gate too keeps a paused milestone from committing in the session the user paused. The same shape the drain already uses for a missing worker agent type"
means = "detail (no means given)"

[[deviations]]
what = "The drain request is written with --by user; a same-session resume clears it with --clear and relaunches from run-milestone step 3"
why = "The verb defaults --by to orchestrator, but the pause comes from the user; the same-session resume case is not named in the action but would otherwise leave every relaunched worker returning drain: true"
means = "detail (no means given)"

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 40"
result = "pass"
```

## What changed

- `references/drain.md`: a new section "The user asks to pause", ahead of step 1. It writes the request with `tomlctl plan drain --slug <slug> --request --by user`, confirms it with the no-flag form, tells the user about `progress.json` (`state: draining`) and `tomlctl plan progress`, and waits for the drained index. After that index arrives, the milestone is drained and replanned as usual, but nothing is relaunched and no gate runs. The report names the held rows. Step 2 now gives the index's `drained: true` key and a `held` row in the status table. The section takes the index shape from task 41's action, which the sibling worker is writing. Both `result.json` references now read `task-result.json`, the name `tomlctl/src/plan/task_check.rs` writes. The escalation cut is 2000 characters.
- `references/reentry.md`: a new paragraph "A drain request". Before the next launch it reads the request with `tomlctl plan drain --slug <slug>` and clears it with `--clear`.
- `SKILL.md`: the step table's Drain and replan row names the drain request. The Re-entry section says to clear the request before the next launch, and one line names `progress.json` and `plan progress` as the feed a display polls.

The installed `tomlctl` predates the `plan drain` and `plan progress` verbs. I read their `--help` from `target/debug/tomlctl.exe`. The no-flag `plan drain` output shape `{requested, requested_at, by}` comes from running that binary.
