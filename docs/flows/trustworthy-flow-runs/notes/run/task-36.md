Status: done — gate standing fixes (F100, F108, F110, F125), their tests (F81, F82), and the re-entry, Windows-install, accept and standing docs (F93, F94, F103, F120)

```toml run-note
files_touched = [
  "tomlctl/src/plan/gate/verdict.rs",
  "tomlctl/src/plan/gate/record.rs",
  "claude/skills/implement-engine/references/gate.md",
  "claude/skills/implement-engine/references/gate-fix.md",
  "claude/skills/tomlctl/references/plan-run.md",
  "claude/skills/tomlctl/references/plan-engine.md",
  "claude/skills/tomlctl/references/plan-store.md",
]

[[deviations]]
what = "The F110 test lives in round_outcome_tests as a_held_mark_the_standing_does_not_owe_is_unrun, and F100/F108/F125 tests are new closing_run_tests cases with two small fixture helpers (with_rerun, full_failing_on_a)"
why = "round_outcome_tests already has the bare GateCommand builder; the closing_run_tests fixtures needed a milestone with a gate_reruns entry and a full run failing on one id, shared by the F81 and F100 tests"
means = "none named; test placement was open"

[[deviations]]
what = "F125's routed-base accept (gate-fix.md, Routed base failures at the commit) now goes to the user, naming the unrun commands, rather than being recorded unattended when a routed base failure stopped a later tier"
why = "The F125 decision says an accept that names an unrun row commits it unrun knowingly and the ask lists them, so an unattended accept naming unrun rows would sidestep that"
means = "none named; the finding asked only to update gate-fix.md :70"

[[tangential]]
kind = "question"
area = "claude/skills/implement-engine/references/gate-fix.md"
summary = "A full run whose only failure is a routed base failure in tier cheap stops the suite tier, so running the full list again stops it the same way; only an accept naming the unrun suite (now a user question) moves it on"
why = "F125's other option (run the later tiers past a routed base failure) would remove the need for the user to commit an unrun suite there"
proposal = "Let gate-list or run-list continue past a tier whose only failures are routed base failures"

[[checks]]
command = "tomlctl plan task-check --slug trustworthy-flow-runs --task 36"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- plan::gate::verdict plan::gate::record"
result = "pass"
```

## What changed

- `tomlctl/src/plan/gate/verdict.rs`
  - `unrun` (F110) now exempts only `held == HELD_JUDGEMENT`. Any other mark counts as unrun, so an unknown mark fails the round. It is `pub(in crate::plan)` so `check_accept` can use it.
  - In `run_standing`, the accept path (F125) counts an unrun row the accept does not name as unnamed, which leaves the round `Failed`.
  - `unpassed` (F100) settles a row's own text as well as the full commands it stands for. A narrow hold keyed on narrow text is now cleared by a later pass of that text.
  - `unpassed` (F108) clears an earlier pass when a later run records `NotRun` with `held = judgement` again, so the re-gated hold is owed.
  - New tests: `an_accept_settles_a_narrowed_row_named_by_its_full_command_and_a_waived_base_failure` (F81), `an_accept_must_name_each_row_a_failed_tier_left_unrun` (F125), `a_narrow_hold_is_settled_by_a_later_pass_of_its_own_text` (F100), `a_hold_recorded_again_is_owed_though_an_earlier_run_passed_it` (F108) and `a_held_mark_the_standing_does_not_owe_is_unrun` (F110).
- `tomlctl/src/plan/gate/record.rs`
  - `check_accept` (F125): an `accept` may name an unrun row, with no failed ids. A stray id is refused ("which did not run"). An accept that leaves an unrun row unnamed is refused, naming the command and its tier.
  - New tests: `accept_of_held_commands_on_a_passing_narrow_run` (F82) and `accept_names_each_row_a_failed_tier_left_unrun` (F125).
- `gate.md`
  - Windows installs (F94): when `commands` was empty and no run is recorded, the held directory runs as the round's run, recorded without `--rerun`, and the acceptance is recorded against it.
  - Owing run at re-entry (F93): this section now also covers a latest run whose round has an `accept`, whatever its outcome. Only a failed run with no accept goes to gate-fix.
  - Standing sentence (F120): unjudged proofs are settled by the held run alone.
- `gate-fix.md`
  - Accept and commit (F93, F125): the ask names unrun commands, and the payload names them. When `owes` is printed, the held directory runs before the commit, and the commit waits until `gate_passed` is true.
  - Routed base accept (F125): when the run left a later tier unrun, the accept goes to the user instead of being recorded unattended.
- `plan-engine.md`
  - `gate-fix` row (F103): reworded as the finding specified.
  - Line 143 (F120): cut to the link. The file is still 598 lines.
- `plan-run.md`
  - Standing paragraph: covers names-every-failing-command (F103), unrun commands (F125), and settlement by own text with no later re-hold (F100, F108).
  - Gate acceptances (F125): now covers unrun commands.
  - Outcome rule (F110): the exemption reads `held = "judgement"`.
- `plan-store.md`
  - `commands` key (F120, F125): links to the standing and covers unrun commands.
  - `held` key (F110): updated to the same rule.
- In task-check, rustfmt applied the formatter's `fix` form to `record.rs`. All checks passed.
