# The gate verdict module

`tomlctl/src/plan/gate/verdict.rs`, decided by D1 from `notes/structure-challenge.md` and
`notes/gate-owed.md`. Read both notes' file:line sources before moving code.

## What moves in

From `list.rs`: `gate_passed` (kept as a public wrapper over `standing`, so
`tasks/snapshot.rs:169` and `record.rs:264` keep their call), `Closing` and `closing_run`,
`held_passed`, `only_routed_base`, `none_unrun`, `is_base_failure`, and `owed_commands`.
From `record.rs`: `round_outcome`, `pre_gate` and its copy of `is_base_failure`.
`list.rs` keeps list construction (`gate_sets_with`, `add_pending`, `narrow_list`, `base_list`,
`stands_for`, `full_commands`); `record.rs` keeps parsing, `RunDir`, `evaluate_proofs`, `judge`
and the store write. `rows_since` moves with `closing_run`, its only caller, and the
`fix_rows` and `instant` it calls stay in `list.rs`, raised to `pub(in crate::plan)`. Tests move
with their functions.

## Owed

One computation of what a run of a round and scope owes:
`Owed { commands, held: Vec<Held { command, by: HeldBy::Plan | HeldBy::Judgement }>, proofs }`.
A full run owes its commands; its held commands, of both kinds, are owed by the standing, not by
the run's outcome. A narrow run owes what `narrow_list` gives it.

## The held mark

`GateCommand` gains `held = "judgement"`, omitted while empty. `unrun` stamps it on the
`not_run` row it stages for a `--hold` command. A plan-marked external gets no row: a full record
does not owe it, as today (`owed_commands` stays `gate_sets(...).commands`), and `Owed.held`
lists it from `gate_sets(...).held` with `by: Plan`, so the standing owes it with no row. The
summary text stays as it is but is no longer read as a marker. A stored row with no mark is read
as today: a `not_run` row with an empty source is unrun, not held.

The key is a newer plan-store shape, so it raises the plan store's schema stamp by the rule at
`tomlctl/src/plan/schema.rs:24`: a new constant above `PROOF_SCHEMA_VERSION`, its
`holds_*_shapes` arm, the stamp tests, and the stamp table in `plan-store.md`. An older binary
then refuses the store instead of dropping the mark.

## Round outcome

`round_outcome` exempts a held row as it exempts a proof whose gate did not run. A proof row
whose covering gate finished pass or flaky but which `evaluate_proofs` could not judge is
recorded `not_run` with `unjudged = true` (D8, revised by the user at review), so it fails
nothing: it does not count against the round's outcome, and `Owed.proofs` lists it, so the
standing owes it as it owes a held command. A proof whose gate did not finish stays `not_run`,
exempt and unmarked, since that gate's own row already blocks the pass. The `unjudged` key is a
newer plan-store shape and rides the same schema stamp as `held`. The test
`the_round_outcome_follows_its_commands` gains the held and unjudged cases.

## Standing

```text
enum Standing {
    Passed,                       // latest run passed and nothing held is owed
    Accepted,                     // an accept of the latest round
    Owes { held: Vec<String>, unjudged: Vec<String> }, // nothing failed or timed out; held commands or unjudged proofs unsettled
    Failed { round, routed_base_only: bool },
    NotGated,
}
```

A held command, of either kind, is settled by `held_passed`: a passing row for it in any run of
the milestone up to the latest, merged with `--rerun` or recorded after a narrow run, or an accept
naming it. Its held set is `sets.held` (`by: Plan`) plus each command a row of the milestone's
latest full run, or any later run, marks `held = "judgement"`; the full arm and the closing run's
`external` fact both call it, so a judgement hold left in a failed full run stays owed after a
narrow run closes. `check_accept` accepts a held row, or a held command with no row, as it accepts a failing
one; an accept still names its backlog id. Closing coverage (`list.rs:680` today) skips held
rows. An unjudged proof is settled by a passing row for its check merged into the owing run:
`plan next` gives step `gate`, and the owing run's held directory (`plan emit gate-list --held`,
written in `emit.rs`) lists each unjudged proof's check as a command, run whole, beside any held
command, recorded with `--rerun` so its row replaces the unjudged one. It is not a `--narrow`
fix-round list: a narrow run stands only through the closing-run rule, whose coverage refuses a
full run holding a `not_run` row. Only a failing rerun fails a round. `gate_passed` is `Passed | Accepted`. An accept of the latest round gives `Accepted` only when it names every held command still unsettled, plan-marked ones included; an accept that names only the failing commands leaves the standing `Owes` for the held ones (test `an_accept_not_naming_a_held_command_leaves_it_owed`).

## Readers

- `plan run gate` prints `gate_passed` from the standing.
- `plan next` matches on the standing: `Owes` gives step `gate` with the round, so the held run
  is written and merged with `--rerun`; `Failed` not routed and not accepted gives `gate-fix`;
  the rest as today.
- `plan checkpoint`'s failed-round count (`checkpoint.rs:273`) counts `Failed` runs only.
- The snapshot reads `gate_passed` unchanged.

## What a user meets

`plan run gate` on a run whose only unsettled rows are held prints outcome `pass` and
`gate_passed` false; `plan next` says `gate`. A plan-marked external no longer lets a full pass
commit before its held run: that is D2's behaviour change, stated in `plan-run.md` (A) and
`gate.md` (B).
