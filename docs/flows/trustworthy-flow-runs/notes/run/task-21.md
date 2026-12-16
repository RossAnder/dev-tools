Status: done — the implement engine's gate prose now follows the installed standing: held commands and unjudged proofs are owed, never failures

```toml run-note
files_touched = [
  "claude/skills/implement-engine/references/gate.md",
  "claude/skills/implement-engine/references/gate-fix.md",
  "claude/skills/implement-engine/references/checkpoint.md",
  "claude/skills/implement-engine/references/reentry.md",
]

[[deviations]]
what = "Renamed the Windows-install leave-it option from \"Leave as a handover\" to \"Leave it unrun\", with the description \"Accepted unrun; the install is followed up in the backlog.\""
why = "The pick no longer makes a handover. It records an accept naming the held command, so the old label would describe something that does not happen. Keeping the old label was the other option, but it would mislead the user."
means = "detail: gate.md:23's 'Leave as a handover' outcome records an accept"

[[deviations]]
what = "The backlog item captured for a held command left unrun has kind `debt`. The accept is recorded before the held run only when the round owes nothing else; otherwise it is recorded after the held run is merged with --rerun"
why = "verdict.rs run_standing returns Accepted for a round's accept whatever later rows fail, so an accept recorded before a held run that also carries unjudged proofs could hide a failing proof. emit.rs never drops an accepted held command from --held. The spec left the kind open; an install left unrun is not a code defect, while gate-fix's accept after failures uses `defect`."
means = "detail: accept payload as gate-fix.md's carries"

[[deviations]]
what = "Added an 'An owing run at re-entry' section to gate.md. It reads the latest run with `items list --array gate_round --select round,seq,scope,outcome,commands` and gets the judgement-held commands back from rows marked held = \"judgement\""
why = "plan next only names step `gate`, and the `owes` list is printed only by `plan run gate`. A later session needs a read path to rebuild the --hold flags, which nothing stores per call."
means = "detail: reentry.md: plan next's gate step for an owing run"

[[tangential]]
kind = "question"
area = "tomlctl/src/plan/emit.rs"
summary = "`plan emit gate-list --held` still writes a held command that an `accept` of the round already settled"
why = "If a round owes an unjudged proof and also a held install the user accepted unrun, the held run has to run that install anyway (it fails with os error 5 or installs). Only then can the proof be settled."
proposal = "Leave out of the --held rows each held command that an accept of the latest run's round names"

[[tangential]]
kind = "question"
area = "tomlctl/src/plan/gate/verdict.rs"
summary = "run_standing returns Accepted for any accept of the run's round before it looks at rows merged later by --rerun"
why = "A failure merged into the run after the accept, such as a failing held run or proof, is hidden by that earlier accept"
proposal = "Check the accept against the run's current failing commands, or tie it to the run's seq and merge count"

[[checks]]
command = "tomlctl plan task-check --slug trustworthy-flow-runs --task 21"
result = "pass"
```

## What changed

- `gate.md`
  - The "Held commands" bullet now follows the standing in plan-run.md and plan-engine.md as milestone A left them. A `--hold` row is stored `held = "judgement"`, and a plan-marked command has no row. Neither kind counts against `outcome`. Both are owed until a passing `--rerun` row or an `accept` settles them, with `gate_passed` false and the command listed under `owes`. `plan next` names `gate` for such a run, never `gate-fix`.
  - The "Read that, not the record" workaround and the plan-marked carve-out are removed.
  - New "Unjudged proofs" bullet: `--held` writes the proof's check whole, the run is merged with `--rerun`, and only a failing rerun sends the round to fix rounds.
  - The Windows install leave-it option now records an accept naming the held command, with a backlog id, in the payload shape gate-fix.md uses. A held command that still fails with os error 5 is settled the same way.
  - The record paragraph (the `--rerun` merge) and the pass paragraph now read `gate_passed` and `owes`.
  - New section "An owing run at re-entry".
- `gate-fix.md`
  - The intro says an owing run is not a fix round.
  - The closing-run conditions: the full run left nothing `not_run` except held ones, and every held command of either kind passed or is accepted.
  - "An external command not yet run" is now "A held command not yet run", covering judgement holds and passing their `--hold` flags.
  - The "Past the last round" accept may name held commands left unrun. An accept never settles an unjudged proof.
  - The round count notes that an owing run records `pass`.
- `checkpoint.md`: `rough` is read as plan checkpoint's `failed_gate_rounds`, which counts only rounds that stand failed.
- `reentry.md`
  - The `gate` row points an owing run to the new section.
  - The `gate-fix` row says an owing run never lands there.
  - Unstamped milestones: an accept leaves unnamed held commands and unjudged proofs owed.

Every rule above matches plan-run.md, plan-engine.md and plan-store.md as milestone A left them, and `tomlctl/src/plan/gate/verdict.rs` (`run_standing`) and `emit.rs` in installed tomlctl 0.34.0. No flag or key is named that those files do not name.
