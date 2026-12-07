Status: done — the gate procedure says how a run with a judged hold reads before its held run, and how to record when every command is held

```toml run-note
files_touched = ["claude/skills/implement-v2-engine/references/gate.md"]

[[deviations]]
what = "The all-held case writes the held rows into the next directory rather than naming a fixed directory number"
why = "The first gate-list call of the round may already have written a directory with no commands, and the verb refuses a directory that already holds files"
means = "the detail's suggestion to record the held directory as the round's run"

[[checks]]
command = "tomlctl plan task-check --slug v2-verify-early --task 35"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"
```

## What changed

`claude/skills/implement-v2-engine/references/gate.md`. Only the Held commands bullet and one paragraph of step 3 changed.

- **Held commands.** The first run passes when every command its directory held passed, which you read from the runner's own result: it exits 0, and its compact object lists no `fail`, `timeout` or `not_run` command. A command named with `--hold` is still owed by the record (`list::owed_commands` calls `gate_sets` with no hold), so `RunDir::unrun` stores it as `not_run` with the summary `not run: held out of this run`. `round_outcome` then makes the run `fail`, and `gate_passed` stays false until the held run is merged with `--rerun`. The bullet says this is no failure to send to the fix rounds. Plan-marked `held` rows are kept apart from this: `gate_sets` puts them under `held`, not `commands`, so they are not owed and leave no such row.
- **All commands held.** When `commands` is empty, `target_round` refuses `--rerun` with "`--rerun` needs a recorded gate run ... record the round without `--rerun` first". So the procedure now writes the held rows into the next directory with `--held`, runs it, and records it without `--rerun`. That record passes `check_complete`, because the held directory names every owed command. Extra rows, such as plan-marked held commands, are appended and never refused. Before this change the text said to record this case with `--rerun`, which the verb refuses.
- **Step 3, `--rerun` paragraph.** The merge replaces the `not_run` row of each command held by `--hold`, and the gate passes when the merged run passes. The paragraph also points the empty-`commands` case back to the bullet.
