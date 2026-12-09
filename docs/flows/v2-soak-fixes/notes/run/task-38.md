Status: done — gate-fix.md now follows the installed closing-run, base-attribution and round-count rules and gains "Re-scope at the gate"

```toml run-note
files_touched = ["claude/skills/implement-v2-engine/references/gate-fix.md"]

[[deviations]]
what = "The round count reads every gate_round row of the milestone whose outcome is not pass (--where-not outcome=pass), and skips a run whose only failures are routed base failures; rounds opened = highest such round + 1"
why = "plan.toml's gate_round rows carry outcome pass/fail (next.rs treats any non-pass as failed); a run left red only by routed base failures opens no fix round, so counting it would spend a round the old prefix count never spent"
means = ""

[[deviations]]
what = "Re-scope step 2 shows --defer in the example and says a milestone added this way holds no rows, so the closing report names /plan-v2 --elaborate for it; it also carries the moved gate's --gate-rerun and --gate-lock"
why = "plan milestone add creates no task rows; a deferred milestone is how the plan gets rows for it before it runs. --before is described as the alternative placement"
means = ""

[[deviations]]
what = "The re-scoped milestone's full run is recorded as round n+1 and counts against the cap"
why = "plan run gate records the --after-round full list in round n+1 (plan-run.md, Narrow runs), and the gate-record count reads the failed run of round n as opening round n+1; this keeps the count structural, per D11"
means = ""

[[tangential]]
kind = "question"
area = "tomlctl/src/plan/next.rs"
summary = "plan-engine.md's step table still reads the gate rule as 'the latest run is a narrow run that passed' without naming the closing-run rule, though next.rs applies gate_passed (!stands)"
why = "an orchestrator reading only plan-engine.md could expect a closing full run that plan next no longer asks for"

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 38"
result = "pass"
```

## What changed

`claude/skills/implement-v2-engine/references/gate-fix.md`:

- **Rerun at base, step 2.** Describes when the record marks `base = "skip"` (every target path of the command, its `cd`, manifest and scope paths, is new in the working tree, even with no path in the log; or every path the log names is new), and the `setup` tier the base list puts build gates in, whose failure leaves every later command `not_run` and so unchecked at base.
- **Record paragraph.** A command whose base run failed with no ids where the milestone run had ids is left `base_checked = false` and prints `base_summary` (matches `apply_base` in `tomlctl/src/plan/gate/record.rs`); it is never routed to the user as a base failure.
- **Routed base failures.** A narrow run left red only by routed base failures is read as a passing narrow run.
- **Gate again.** A new "A passing narrow run" paragraph: `plan next` and the record's `gate_passed` decide whether the narrow run closes the gate, with the covering conditions, the last-milestone rule and the `close = "full"` opt-out stated (D5); only when `plan next` names `gate` is the `--after-round` full list run.
- **Two rounds at most.** Rounds are counted from the milestone's `gate_round` rows (D11); the `--where-prefix "reason=gate ..."` count is gone. The mint and carry-forward paragraphs no longer say the reason prefix drives the count.
- **Past the last round.** A failed narrow run can be accepted as it stands on the user's say-so when the closing conditions (a), (c), (d), (e) hold; otherwise the record refuses and the full list runs first.
- **Re-scope at the gate.** New section: the user's say-so, then `plan decide --new`, `plan milestone add --defer` or `--before`, `plan milestone update` restating the kept gates and their metadata, `tasks update` dropping the moved accept checks, and the `--after-round` full list recorded as round n+1.
