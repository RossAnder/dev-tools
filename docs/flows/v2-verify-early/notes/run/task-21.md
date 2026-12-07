Status: done — the verification agent reads logs through tomlctl gate extract and fills reruns through tomlctl gate rerun; VSTest gains its rerun form

```toml run-note
files_touched = ["claude/agents/verification.md"]

[[deviations]]
what = "Step 3.4.2 writes the rerun template to <D>/cNr.form with a quoted heredoc and passes it as --form \"$(cat …)\", and gate rerun writes the filled command straight to <D>/cNr.sh; the rerun then runs through Step 1 without its own heredoc"
why = "A rerun template may hold quotes or $ that an inline --form '<template>' would break, and writing cNr.sh from the verb's output spares the agent copying a long filled command by hand. The alternative, printing the command and having the agent paste it into Step 1's heredoc, keeps Step 1 unchanged but adds a transcription step a haiku agent can get wrong"
means = ""

[[checks]]
command = "grep -q 'tomlctl gate extract' claude/agents/verification.md && grep -q 'tomlctl gate rerun' claude/agents/verification.md && ! grep -q 'EXTRACT_EOF' claude/agents/verification.md"
result = "pass"

[[checks]]
command = "test \"$(grep -rl 'fn escape_regex' tomlctl/src | wc -l)\" = 1 && ! grep -q 'EXTRACT_EOF' claude/agents/verification.md"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"

[[checks]]
command = "bash scripts/verify-shared-blocks.sh"
result = "fail"

[[checks]]
command = "tomlctl plan task-check --slug v2-verify-early --task 21"
result = "pass"
```

## What changed

`claude/agents/verification.md`:

- Step 0 no longer writes `extract.sh` or `ids_regex.sh`. `entry.sh`, which still appends each command's entry to `blocks.txt` in the same shape, calls `tomlctl gate extract --log` for the command's log and for a rerun's log, and reads the same `SUMMARY:` / `FAILED_COUNT:` / `FAILED_IDS:` / `--- tail ---` lines as before.
- Step 2 runs `tomlctl gate extract --log '<D>/cN.log'` and names the lines it prints and the `.ids` file it writes.
- Step 3.4.2 fills the `rerun:` template with `tomlctl gate rerun --form … --ids-file '<ids-file>'` (the required means: `--form`, never `--template`), writing `<D>/cNr.sh`; a `NO_RERUN` (an id holding `'`) skips the rerun, as the old "skip if an id contains `'`" did. The placeholder meanings are kept, and `{ids_filter:<property>}` is added in Input and here.
- The runner paragraph no longer says VSTest has no narrow form: it reruns with `--filter {ids_filter:FullyQualifiedName}`, the form `tomlctl/src/gate/runner/dotnet.rs` `default_rerun` builds and `claude/skills/tomlctl/references/gate.md` documents under `gate rerun`.
- One sentence says a v2 gate runs through `tomlctl gate run-list` and no longer dispatches this agent.

The Output section, the blocks format and the reply are unchanged. This file holds no shared block and needs no awk resolver block, so `scripts/shared-blocks.toml` was not needed.

Smoke test, run in the scratchpad on a made-up libtest log: `gate extract` printed the five lines and the tail and wrote `a::b` to the `.ids` file. The Step 3.4.2 snippet filled a template holding `{ids_regex}` and `{ids_filter:FullyQualifiedName}` and printed `FILLED`.

`bash scripts/verify-shared-blocks.sh` fails only on `plan-worker-procedure` drift between `claude/agents/plan-worker-deep.md` and `plan-worker-lite.md`. Both files are siblings' files and are being edited by other tasks, so this is their in-flight edit and not this task's.
