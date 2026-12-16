Verdict: Both gaps are real: an unproved proof under a passing gate is exempted by `round_outcome` (tomlctl/src/plan/gate/record.rs:1463), and a `--hold` row fails the outcome that `plan next` routes to gate-fix (tomlctl/src/plan/next.rs:288,324). Smallest fix: in `evaluate_proofs`, a proof its finished pass/flaky gate could not judge records `fail`. Rule for held commands: they never count against a run's `outcome`, only against `gate_passed`, settled by a passing row or an `accept`.

```toml sources
read_at = "1da5f601e6ce5efe1ae63213cc75671b1ef408d5"
dirty = []

[[source]]
path = "tomlctl/src/plan/gate/list.rs"
line = 368
claim = "a proved accept check goes to `proofs` and leaves the command list (`continue`)"

[[source]]
path = "tomlctl/src/plan/gate/record.rs"
line = 641
claim = "evaluate_proofs: `finished` = covering gate Pass|Flaky|Fail; unjudgeable proofs become NotRun (lines 665, 673)"

[[source]]
path = "tomlctl/src/plan/gate/record.rs"
line = 702
claim = "judge returns NotRun for no FQ names, an unnamed failure, or no assembly of the check's project, whatever the gate's outcome"

[[source]]
path = "tomlctl/src/plan/gate/record.rs"
line = 1463
claim = "round_outcome exempts every NotRun with a non-empty source (a proof); a NotRun with an empty source (held, tier-stopped) fails the round"

[[source]]
path = "tomlctl/src/plan/gate/record.rs"
line = 1864
claim = "test the_round_outcome_follows_its_commands pins [Pass, NotRun proof] => Pass and [Pass, NotRun] => Fail"

[[source]]
path = "tomlctl/src/plan/gate/record.rs"
line = 358
claim = "RunDir::unrun: an owed command list.toml does not hold (a `--hold` command) is staged NotRun, empty tier and source, summary `not run: held out of this run`"

[[source]]
path = "tomlctl/src/plan/gate/record.rs"
line = 190
claim = "a full record owes only list::owed_commands, which are GateSets.commands: plan-marked external (held) commands are never owed"

[[source]]
path = "tomlctl/src/plan/gate/list.rs"
line = 324
claim = "gate_sets_with puts plan-marked external gates and accept checks into `held`, not `commands`"

[[source]]
path = "tomlctl/src/plan/gate/list.rs"
line = 599
claim = "gate_passed for a full run is outcome == Pass (or routed base with none_unrun); it never checks held commands"

[[source]]
path = "tomlctl/src/plan/gate/list.rs"
line = 679
claim = "closing-run coverage (c) is false when the full run holds any not_run row; (g) held_passed is checked only for narrow runs (line 702)"

[[source]]
path = "tomlctl/src/plan/gate/list.rs"
line = 836
claim = "none_unrun mirrors round_outcome's exemption: only empty-source NotRun rows count"

[[source]]
path = "tomlctl/src/plan/gate/record.rs"
line = 1356
claim = "check_accept refuses any named command whose outcome is not `fail`, so a held not_run row cannot be accepted; parse_accept (line 1265) needs at least one command"

[[source]]
path = "tomlctl/src/plan/next.rs"
line = 288
claim = "plan next: failed = outcome != Pass; with no only_routed and no new rows it returns gate-fix (line 324)"

[[source]]
path = "tomlctl/src/plan/next.rs"
line = 314
claim = "the `gate` branch fires on a passing run that does not stand only for a narrow run"

[[source]]
path = "tomlctl/src/plan/gate/list.rs"
line = 1171
claim = "narrow_unfiltered re-lists a failed proof (not in full.commands) as its check text, whole, so a `fail` proof is rerun as a command in the fix round"

[[source]]
path = "claude/skills/tomlctl/references/plan-run.md"
line = 107
claim = "documents the held row (`not run: held out of this run`) and that a full run with a held command records `fail`, gate_passed false"

[[source]]
path = "claude/skills/tomlctl/references/plan-run.md"
line = 108
claim = "Proofs paragraph: a not_run proof does not fail the round; lists only gate-not-in-call, timeout and no .log.passed as not_run reasons"

[[source]]
path = "claude/skills/implement-engine/references/gate.md"
line = 22
claim = "engine prose: a --hold run records outcome fail and gate_passed false though nothing failed, and is no failure for the fix rounds"

[[source]]
path = "claude/skills/implement-engine/references/gate-fix.md"
line = 74
claim = "a failed proof mints a fix row as a failed accept check does"
```

## Answer

**Unproved proof (B-4ddae376).** The check leaves the list (list.rs:368). `evaluate_proofs` (record.rs:612) records it `not_run` both when its gate did not finish and when the gate finished but nothing could judge it: no fresh inner-runner report (record.rs:665), or no FQ names, an unnamed failure, or no project assembly in `judge` (record.rs:702-736). `round_outcome` (record.rs:1463) and `none_unrun` (list.rs:836) exempt every `not_run` proof. So the round passes, `gate_passed` is true, and `plan next` goes to commit.
**Smallest change:** in `evaluate_proofs`, when `finished` holds `Pass|Flaky` and the result would be `NotRun`, record `Fail` with the same summary. That is one branch in one function, and `round_outcome` and its test stay as they are. A `Fail` proof already goes through the existing machinery: the narrow list reruns the check whole as a command (list.rs:1171), and `--accept` can name it with no ids. Also update plan-run.md:108 and gate-fix.md:74: a "could not judge" proof mints no code fix row, because the narrow rerun of the check settles it.

**Held commands (B-355b2d50, B-25aad6c7).** A plan-marked external is never owed by the record (record.rs:190 → list.rs:106 uses `commands` only), and a full run's `gate_passed` ignores it (list.rs:599). Only a narrow close checks it (list.rs:702). A `--hold` command is owed, and `unrun` (record.rs:358) stages it as an empty-source `not_run` row, so `round_outcome` gives `fail`. `plan next` then sees `failed` and returns `gate-fix` (next.rs:288,324). `--accept` cannot settle the run because check_accept refuses a non-`fail` row (record.rs:1356).
**One rule:** a held command, of either kind, never counts against the `outcome` of the run it was held out of. It counts only against `gate_passed`, until a passing row (merged with `--rerun`) or an `accept` naming it settles it. Sites to change:
1. Mark the `unrun` held row, e.g. `tier = "held"` (record.rs:375).
2. Exempt it in `round_outcome`, `none_unrun` and closing coverage (list.rs:679).
3. In full `gate_passed`, require no held row left and `held_passed(sets.held)`.
4. Let `check_accept` name a held row or a `sets.held` command.
5. In next.rs:314, route any passing run that does not stand to `gate`, not only a narrow one. Re-entry then lands on the held run, never on gate-fix.

This is needs-plan: it touches several dependent parts. The weaker alternative is to exempt held rows in steps 1–2 only, matching how externals behave today. It is two lines, but `plan next` would then send a re-entry straight to commit with the held run never done.

## Findings

- **Library/API or file**: tomlctl/src/plan/gate/record.rs:641 `evaluate_proofs` / :702 `judge` / :1463 `round_outcome`
- **Source**: file reads at read_at; test record.rs:1864 `the_round_outcome_follows_its_commands`
- **Evidence-grade**: high
- **Finding**: A proof its covering gate finished `pass`/`flaky` but could not judge is recorded `not_run` and exempted, so the round passes with the check neither run nor proved. Record it `fail` instead.
- **Details**: `finished` (record.rs:641) already holds the gate's outcome. The `(None, Some(_)) if finished.is_some() && inner.is_some()` arm (record.rs:665) and the three `unproved` returns of `judge` (record.rs:711) are the cases to turn into `Fail` when the gate's outcome is Pass|Flaky. A gate that failed already fails the round, and one that timed out or did not run leaves `finished` None, so the existing exemption stays right for those. Files: record.rs, plan-run.md (Proofs, :108), gate-fix.md:74, plus a new test beside record.rs:1864.
- **Counter**: If the engine prose already re-ran unproved proofs as commands before commit, this would be redundant. I searched gate.md and gate-fix.md for `proof` and found no such step (only gate-fix.md:74, failed proofs).
- **Impact on plan / report**: One function plus docs; an apply-sized milestone task.

- **Library/API or file**: tomlctl/src/plan/gate/record.rs:358 `RunDir::unrun`; tomlctl/src/plan/next.rs:288-324
- **Source**: file reads; plan-run.md:107 and gate.md:22 state the behaviour as intended-but-awkward
- **Evidence-grade**: high
- **Finding**: A full run with only `--hold` rows unrun records `fail`, and on re-entry `plan next` returns `gate-fix` with nothing to fix. Exempt held rows from `outcome` and route a passing run that does not stand to `gate`.
- **Details**: `only_routed_base` needs a Fail/Timeout row (list.rs:807), so it is false here. `next_round_rows` is false, so `gate` is not chosen and line 324 returns `gate-fix`. Once held rows are exempt, `failed` is false. next.rs:314's `run.scope == GateScope::Narrow &&` must widen, or a passing full run that does not stand falls through to `commit` (next.rs:344).
- **Counter**: If `plan next` read `gate_passed` before `failed`, the route would already be right. It does not: `stands` is used only inside the `gate` predicate and after it.
- **Impact on plan / report**: needs-plan, together with the next record.

- **Library/API or file**: tomlctl/src/plan/gate/list.rs:599 `gate_passed`; record.rs:1356 `check_accept`
- **Source**: file reads; plan-run.md:149 (g) applies held_passed to narrow closes only
- **Evidence-grade**: high
- **Finding**: The two held kinds are settled by different rules. An external is unowed on a full pass but owed on a narrow close. A `--hold` command is owed by the outcome and cannot be accepted. Unify them under "owed by `gate_passed`, settled by a pass or an `accept`".
- **Details**: `gate_passed` already returns true on any `Accept` of the latest round (list.rs:590), so letting `check_accept` name a held row, or a `gate_sets(...).held` command with no row, gives deferral a recorded path that needs a backlog id. That retires the B-355b2d50 workaround. Adding `held_passed` to the Full arm makes an unrun external block the commit, which is a behaviour change for externals that plan-run.md:107-108,149 and gate.md:22 must restate. Closing coverage (list.rs:679) must skip held rows, or a held row in F blocks every narrow close. Files: record.rs, list.rs, next.rs, plan-run.md, gate.md, gate-fix.md.
- **Counter**: If deferring an external without a record is a deliberate design choice, so that the commit should never wait on an install, the planner should take the weaker two-line exemption instead. I found no ADR or comment stating it; list.rs:625 says only "A full list never owes one".
- **Impact on plan / report**: needs-plan; it decides whether externals become commit-blocking.

Coverage: read in full gate/list.rs:100-1225, gate/record.rs:1-420, 590-830, 1100-1490, 1862-1878, next.rs:200-415, emit.rs:255-420, plan-run.md:100-158; grepped gate.md and gate-fix.md for held/proof/not_run, the Handover schema, and the backlog items via `tomlctl backlog get`. Ruled out: handover-based settlement (a `Handover` names no command, schema.rs:476); a schema change for the held marker (GateCommand.tier is a free string); round_outcome-only fixes for proofs (the proof row does not store its covering gate, so only `evaluate_proofs` knows it finished). Not run: any build or test; the claim that the new branch keeps existing tests green needs the `record.rs` unit tests run by the gate.
