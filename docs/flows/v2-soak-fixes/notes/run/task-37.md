Status: done — gate.md now covers resuming a stopped or timed-out run, watching progress.json, and a written stop-to-fix procedure

```toml run-note
files_touched = ["claude/skills/implement-v2-engine/references/gate.md"]

[[deviations]]
what = "The overrun watch is a bash loop over `tomlctl json get --raw` reads of progress.json, run as a Monitor, printing one line the first time each command overruns"
why = "No jq; tomlctl json get reads a dotted path from a JSON file (probed: `current.overrun` exits 1 when `current` is null, so the loop checks `current` first). Alternatives: poll from the orchestrator turn by turn (costs turns, misses overruns between turns), or read the whole file each poll (more output). The loop is the cheapest watch that fires once per command"
means = ""

[[deviations]]
what = "Stop to fix names `TaskStop` with the launch's `taskId` for stopping the runner"
why = "That is how reentry.md and the plan-v2 references already stop a live background run; the action said only 'stop the background runner task'"
means = ""

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 37"
result = "pass"
```

## What changed

`claude/skills/implement-v2-engine/references/gate.md`:

- Step 2 gets an "Its progress" paragraph. It describes `<D>/progress.json`, adds a `Monitor` loop that reports when a command runs past 1.5 x `expected_s`, and says how to answer a user's "how is the gate going" from `current` and `counts`, giving the current command, its elapsed and expected times, and finished of total.
- Step 3: the sentence saying rounds come from the `gate <id> round` reasons now says rounds are counted from the recorded `[[gate_round]]` rows (D11). It also says an unrecorded run adds no row and spends no round.
- "A `timeout`": when no other command failed, the rerun is `gate run-list --run-dir <D2> --resume <D>`. It also states what gets credited, as in the tomlctl gate reference's "Resume", and that any code change cancels the credit.
- "A stopped runner": now matches the runner's write-as-it-goes files. The stopped run stays unrecorded (D8), and the next run is a resume with `--resume`.
- New "Stop to fix" section, in four steps: stop the task with `TaskStop`, reap on POSIX, leave the run unrecorded, mint the fix row through `tasks add-many` with reason `gate <id> stopped: <why>` outside the round count, then after the fix rerun the same list with `--resume` under the same round.

gate-fix.md's round-count command still counts by reason prefix. Changing it is the sibling task's job (D11 binds gate-fix.md and task 38), so gate.md now points at gate-fix.md for the gate_round count.
