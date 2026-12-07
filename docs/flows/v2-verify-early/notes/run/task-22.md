Status: done — the implement engine's gate is now three orchestrator calls through the list runner, with pre-gate rounds, base skips and the reused base tree

```toml run-note
files_touched = [
  "claude/skills/implement-v2-engine/references/gate.md",
  "claude/skills/implement-v2-engine/references/gate-fix.md",
  "claude/skills/implement-v2-engine/SKILL.md",
  "claude/skills/implement-v2-engine/references/finish.md",
  "claude/skills/implement-v2-engine/references/visual.md",
  "claude/skills/implement-v2-engine/references/replan.md",
]

[[deviations]]
what = "Dropped the judgement that turned a whole-command base rerun which never reached its tests into a hand-written skip line"
why = "The task says the orchestrator writes no blocks file by hand, and the base list's blocks.txt answers the failing commands one for one; there is no tool path left for that judgement, so a provisioning failure at base now records as a base result"
means = "detail: the base rerun is four calls and the orchestrator writes no blocks file"

[[deviations]]
what = "A timeout is rerun by writing the same list again with a larger --timeout-s into the next directory and recording it as a new run of the round, not by rerunning the one command and merging with --rerun"
why = "gate-list has no flag that writes one command alone, and --hold/--held would also pull in the plan's external rows; a new full run satisfies the record's completeness check. --timeout-s reaches only a command whose gates.toml entry sets no timeout_s, which the text says"
means = "none stated; the old procedure redispatched the one command with a larger timeout:"

[[deviations]]
what = "The flaky-test backlog candidate's kind, area, summary and why are built by the orchestrator from the runner's flaky outcomes (or result.json), since no agent writes a TANGENTIAL line any more"
why = "finish.md step 8 needed the four fields backlog check takes; the runner prints only id, source, summary, failed_ids, paths and tail"
means = "detail: its flaky-test step reads the flaky outcomes of the gate result"

[[tangential]]
kind = "bug"
area = "tomlctl/src/plan/gate/record.rs"
summary = "plan run gate refuses a full round whose later tier the list runner left not_run, or that omits a --hold command"
why = "check_complete compares the staged rows with owed_commands (every full-list command), but blocks.rs turns the runner's `not_run:` line into no row and a --hold command is never in the first directory, so the record of a tier-stopped (pre_gate) run or of a run with a judged hold should be refused with 'the round has no row for ...'; read from the code, not run"

[[checks]]
command = "grep -q 'gate run-list' claude/skills/implement-v2-engine/references/gate.md && ! grep -q 'Never run a gate in this conversation' claude/skills/implement-v2-engine/references/gate.md"
result = "pass"

[[checks]]
command = "grep -q 'pre_gate' claude/skills/implement-v2-engine/references/gate-fix.md && grep -q -- '--cwd' claude/skills/implement-v2-engine/references/gate-fix.md && grep -Eq -- 'gate-list.*--base' claude/skills/implement-v2-engine/references/gate-fix.md"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"

[[checks]]
command = "tomlctl plan task-check --slug v2-verify-early --task 22"
result = "pass"
```

## What changed

- `references/gate.md`: rewritten. Step 7 is three calls and a wait: `plan emit gate-list --run-dir <D>` into `<runs>/gate-<id>-<n>-<k>`, `tomlctl gate run-list --run-dir <D>` launched with `run_in_background` and the turn ended until the notification, and `plan run gate --blocks <D>/blocks.txt`. The old "never run a gate" rule is restated as the user confirmed it: no build or suite except through the list runner, whose stdout is the compact result. No verification agent, no judged rerun template, no `keep_going`. Held commands by judgement use `--hold`, the held run uses `--held` into a second directory and records with `--rerun`; the Windows `tasklist` check and question stay. Outcomes table gains `fixed` and `not_run`. A stopped runner is reaped on POSIX with `gate reap`, base-tree lock paths prefixed.
- `references/gate-fix.md`: pre-gate rounds (record prints `pre_gate`) mint as any round and are subtracted from the rounds spent, at most two, read with `items list ... --array gate_round --where pre_gate=true`; a pre_gate failure past the cap mints while fewer than two pre-gate rounds were had. The base rerun is four calls: `gate base add` with no `--at` (links, copies, overlays from the list's `base`), `plan emit gate-list --narrow <n> --base --run-dir <D>` (skip entries for `base = "skip"`, held and forward checks; cleanup last), `gate run-list --run-dir <D> --cwd <tree>` in the background, `plan run gate --base --blocks <D>/blocks.txt`. The tree is no longer removed after the run. Gate again writes narrow and `--after-round` lists into run directories. A failed proof mints a fix row like a failed accept check. The reproducer's runs are the fix worker's `plan task-check` calls.
- `SKILL.md`: the role bullet, rule 4 (no agent runs a gate; the visual capture still dispatches `verification`, one-shot), the Steps table's Gate row, and the references index lines for gate.md, gate-fix.md and finish.md.
- `references/finish.md`: step 8's flaky candidates come from the runner's `flaky` outcomes (or `result.json`); new "Remove the base tree" section runs `tomlctl gate base remove` with no `--at` once the last milestone's flow-store commit lands.
- `references/visual.md`: the capture's `verification` dispatch is stated in its own words, no longer "as the gate does".
- `references/replan.md`: the New tasks sentence about `writes_build` is replaced by the task-check wording the task gives; the reproducer sentence stays.

Every verb and flag named was checked against the installed binary's `--help` (`gate run-list`, `plan emit gate-list --run-dir/--hold/--held/--base/--timeout-s`, `gate base add/remove`, `plan run gate --base/--rerun/--narrow`). The engine's self-edit rule was left to the orchestrator: this session reads from its snapshot.

## Open problem the orchestrator should know

Reading `tomlctl/src/plan/gate/record.rs` (`check_complete` over `list::owed_commands`) and `blocks.rs` (a `not_run:` line only ends an entry), a full round recorded from a tier-stopped run, the very case `pre_gate` marks, lacks rows for the suites the runner did not run and should be refused; so should a first run that left out a `--hold` command. The procedure as written follows the design, so the first such gate in this repo will hit the refusal until the record accepts `not_run` commands (or the runner's blocks name them as rows). Not verified by running, since that needs a flow with gates.
