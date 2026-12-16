Verdict: restructure — move the gate's verdict (what a round owes, and whether the milestone's gate stands passed, is waiting on a run with nothing failed, or failed) into one `tomlctl/src/plan/gate/verdict.rs` that `plan run gate`, `plan next`, `plan checkpoint` and the snapshot all read. Every other area (runner adapters, reap, milestone metadata, visual pass, worker contract, agents transcript paths, questions reference) extends in place.

```toml sources
read_at = "1da5f601e6ce5efe1ae63213cc75671b1ef408d5"
dirty = []

[[source]]
path = "tomlctl/src/plan/gate/record.rs"
line = 1463
claim = "round_outcome treats a not_run row with a source (an unproved proof) as passing, and writes the stored outcome"

[[source]]
path = "tomlctl/src/plan/gate/record.rs"
line = 139
claim = "proofs are evaluated only when the blocks file sits in a list-runner directory and the scope is full; otherwise no proof row is written"

[[source]]
path = "tomlctl/src/plan/gate/record.rs"
line = 190
claim = "a full record's owed set is owed_commands only: no held command, no proof"

[[source]]
path = "tomlctl/src/plan/gate/record.rs"
line = 356
claim = "a command held by --hold is recorded not_run, told apart only by the summary text 'not run: held out of this run'"

[[source]]
path = "tomlctl/src/plan/gate/record.rs"
line = 1081
claim = "is_base_failure is a second copy of list.rs's is_base_failure"

[[source]]
path = "tomlctl/src/plan/gate/list.rs"
line = 106
claim = "owed_commands takes gate_sets.commands only, leaving out held and proofs"

[[source]]
path = "tomlctl/src/plan/gate/list.rs"
line = 576
claim = "gate_passed's full branch reads latest.outcome and never consults held commands"

[[source]]
path = "tomlctl/src/plan/gate/list.rs"
line = 680
claim = "closing.coverage counts any not_run row, proofs included, as not covered: a third rule for proof not_run"

[[source]]
path = "tomlctl/src/plan/gate/list.rs"
line = 721
claim = "held_passed exists but only the narrow closing rule calls it"

[[source]]
path = "tomlctl/src/plan/gate/list.rs"
line = 836
claim = "none_unrun restates round_outcome's proof rule by comment, and is_base_failure at 843 restates record.rs's"

[[source]]
path = "tomlctl/src/plan/next.rs"
line = 288
claim = "plan next re-derives failed/accepted/only_routed from the raw stored outcome beside gate_passed"

[[source]]
path = "tomlctl/src/plan/next.rs"
line = 324
claim = "the gate-fix branch fires on failed && !accepted && !only_routed, so a run red only on held not_run rows is sent to fix rounds"

[[source]]
path = "tomlctl/src/plan/checkpoint.rs"
line = 273
claim = "failed_gate_rounds counts any run whose stored outcome is not pass"

[[source]]
path = "tomlctl/src/tasks/snapshot.rs"
line = 169
claim = "the snapshot reads the gate through crate::plan::gate_passed"

[[source]]
path = "tomlctl/src/plan/emit.rs"
line = 343
claim = "--hold is a per-call flag the orchestrator must repeat; nothing stores the judgement hold"

[[source]]
path = "claude/skills/implement-engine/references/gate.md"
line = 22
claim = "the engine documents both defects: a --hold run records fail/gate_passed false though nothing failed, and plan-held rows are not owed by the first record"

[[source]]
path = "tomlctl/src/plan/schema.rs"
line = 592
claim = "GateCommand has no structured not-run reason or held mark; source is overloaded as the proof marker"

[[source]]
path = "tomlctl/src/gate/runner/mod.rs"
line = 45
claim = "the Adapter trait keeps one family's log ids, report ids, narrowing and rerun in one impl"

[[source]]
path = "tomlctl/src/gate/runner/cargo.rs"
line = 319
claim = "nextest failed_ids matches TRY n FAIL and FLAKY lines, so a test passed on retry is a failed id; the fix is inside this impl"

[[source]]
path = "tomlctl/src/plan/milestone.rs"
line = 961
claim = "gate_reruns/gate_locks/gate_probes pruning on --gate replacement lives in one update function"

[[source]]
path = "tomlctl/src/gate/reap.rs"
line = 20
claim = "reap signals whatever tag a pending pid file names; the session check is local to this verb and os_*"

[[source]]
path = "claude/workflows/implement-visual.js"
line = 164
claim = "the inspector prompt is built in one function from args; a manifest is one more arg and prompt section"

[[source]]
path = "claude/agents/ui-inspector.md"
line = 51
claim = "the inspector's control rules and read list are prose in one agent file"

[[source]]
path = "claude/skills/ui-capture/references/defects.md"
line = 119
claim = "control sizing guidance ('a 60 px reserved band') lives in one paragraph"

[[source]]
path = "tomlctl/src/tasks/schema.rs"
line = 338
claim = "a milestone's ui_controls sit in tasks.toml, which an inspector with Read can open"

[[source]]
path = "tomlctl/src/agents/record.rs"
line = 297
claim = "tomlctl reads the stored transcript_path raw for idle reaping (and at 507 for idle lookup)"

[[source]]
path = "glimpse/src/app.rs"
line = 2182
claim = "glimpse stats the raw transcript_path; runtime.rs:378 tails it"

[[source]]
path = "glimpse/Cargo.toml"
line = 27
claim = "glimpse links tomlctl as a library, so one tomlctl resolver can serve both"
```

## The restructure: one gate verdict

### What the change does to the code as it stands

S1 and S2 change one rule — when a recorded round counts as passed, failed, or merely incomplete — and today that rule is stated in six places that already disagree:

1. `round_outcome` (`tomlctl/src/plan/gate/record.rs:1463`) writes the stored `outcome`, and its `NotRun => c.source.is_empty()` arm lets an unproved proof pass the round. The test at `record.rs:1876` pins that behaviour.
2. `none_unrun` (`tomlctl/src/plan/gate/list.rs:836`) restates the same proof rule, with a comment saying it mirrors (1).
3. `closing.coverage` (`list.rs:680`) treats *any* `not_run`, proofs included, as uncovered. That is a third answer to the same question.
4. `gate_passed`'s full branch (`list.rs:599`) reads only `latest.outcome` and never asks about held commands. `held_passed` (`list.rs:721`) exists, but only the narrow closing rule calls it.
5. `plan next` (`tomlctl/src/plan/next.rs:288–327`) re-derives `failed`, `accepted` and `only_routed` from the raw stored outcome beside `gate_passed`, and sends `failed && !accepted && !only_routed` to `gate-fix` (`next.rs:324`).
6. `failed_gate_rounds` (`tomlctl/src/plan/checkpoint.rs:273`) counts every run whose stored outcome is not `pass`.

`is_base_failure` is also copied twice (`record.rs:1081`, `list.rs:843`).

What S1 and S2 force on these:

- **S1, proofs owed.** `owed_commands` (`list.rs:106`) returns `gate_sets.commands` only, so `check_complete` (`record.rs:764`) never requires a proof row. `evaluate_proofs` runs only when the blocks file sits in a list-runner directory and the scope is full (`record.rs:139–170`), so a record made with `--ndjson`, or from blocks with no run directory, writes no proof rows and passes. Making "a check nobody ran or proved fails the round" true means changing (1), (2) and (3) in step, and making the owed set include proofs, or turning them into commands when they cannot be judged.
- **S2, plan-held commands.** These are not owed (`record.rs:190`, by way of `list.rs:113`), and `gate_passed` ignores them. So a first full run that passes stands passed before its held run happens, and a session re-entering at that point goes on to visual or commit with the install or deploy never run. `gate.md:22` documents this ("The plan-marked `held` rows are not owed by the first record").
- **S2, judgement-held commands.** These are recorded `not_run` with only the summary text `"not run: held out of this run"` to mark them (`record.rs:356`). `--hold` itself is a per-call flag that nothing stores (`emit.rs:343`; `gate.md:22` "repeat the same `--hold` flags"). Traced through `next.rs`: `failed` is true (`next.rs:288`), and `only_routed_base` is false because no row is `fail` or `timeout` (`list.rs:803`). `stands` is false, because `none_unrun` fails (`list.rs:600`). The `gate` condition is false, so `plan next` answers `gate-fix` for round 0: fix rounds with nothing to fix. `checkpoint.rs:273` also counts that run as a failed round.

So the gate can be in a state the current `bool` from `gate_passed` cannot express: nothing failed, but a held command or a proof is still owed. Every caller works out that state for itself from the raw outcome, and that is where both S2 defects sit.

### Drafted structure

New module `tomlctl/src/plan/gate/verdict.rs`, owning:

- **`Owed`**: one computation of what a run of a given round and scope owes, as `{commands, held: [{command, by: plan|judgement}], proofs}`. It replaces `owed_commands` (`list.rs:106`) and the second `gate_sets_with` call inside `evaluate_proofs` (`record.rs:613`). The `narrow_list` path stays in `list.rs`, and `Owed` wraps it for narrow scope. A proof that the run cannot judge, because there is no run directory, is owed as a proof row `not_run` and blocks the verdict. That is S1's "fails the round or is run".
- **`Standing`**: an enum per milestone, roughly `Passed | Accepted | Owes { held, unproved, unrun } | Failed { round, routed_base_only } | NotGated`. It is built from the latest run, the round's accepts, the base waivers and `Owed`. `Owes` means no row failed or timed out and something owed is unsettled. That is S2's "re-entering session is not sent to fix rounds".
- Moved from `list.rs`: `gate_passed` (kept as `standing(..) == Passed | Accepted`, so `tasks/snapshot.rs:169` and `record.rs:264` don't change), `Closing` and `closing_run`, `held_passed` (now also used by the full branch), `only_routed_base`, `none_unrun` and `is_base_failure`.
- Moved from `record.rs`: `round_outcome`, `pre_gate` and the copy of `is_base_failure`. There is then one statement of each rule, and the stored `outcome` is computed by the same code that later reads it.
- One schema addition on `GateCommand` (`tomlctl/src/plan/schema.rs:592`): a structured held mark on a `not_run` row (for example `held = "plan" | "judgement"`, omitted while empty). It replaces the summary text as the only marker and makes the judgement hold survive into the next session. Today `source` doubles as the proof marker (`schema.rs:607`, `list.rs:542`, `list.rs:840`), and `verdict.rs` becomes the one reader of both marks.

What stays where it is: `list.rs` keeps list construction (`gate_sets_with`, `add_pending`, `narrow_list`/`narrow_owned`, `base_list`, `stands_for`, `full_commands`, the whitespace carry), and `record.rs` keeps parsing, the `RunDir` facts, proof judging (`judge`) and the store write.

What the change then looks like:

- `record.rs` asks `verdict::Owed` what to require and fill as `not_run` (plan-held and judgement-held alike). It stamps `outcome` with `verdict::round_outcome` and prints `gate_passed` from `Standing`.
- `next.rs:282–327` becomes a `match` on `Standing`: `Owes` → step `gate` with the round, so the held or proof run is merged by `--rerun`; `Failed` and not routed → `gate-fix`. `checkpoint.rs:273` counts `Failed` runs only.
- `gate.md:22`/`:70`/`:78` lose the "read the runner's result, not the record" workaround and the "plan-marked held rows are not owed" carve-out.
- The tests in `list.rs` `closing_run_tests` (`list.rs:1650`) and `record.rs:1864` move with their functions, and the `record.rs:1876` expectation flips under S1.

### Each claim and what would refute it

- *Proof `not_run` is judged three ways* (`record.rs:1468`, `list.rs:839`, `list.rs:680`). Refuted if a run with a proof row `not_run` and every command passing reads the same under `gate_passed` and `closing_run(...).coverage` today. It does not: the first passes it and the second blocks it.
- *A re-entry between a `--hold` record and its `--rerun` merge is routed to `gate-fix`.* Refuted if `plan next` on a store whose latest full run holds only `pass` rows plus one `not_run` row summarised "not run: held out of this run" prints any step other than `gate-fix` for round 0. A unit test beside `next.rs` settles it in one call.
- *A plan-held command is never owed by a passing full run.* Refuted if `gate_passed` returns false for a milestone with `external_gates = [X]` whose latest full run passed and has no row for X. Reading `list.rs:599` says it returns true.
- *Extending in place costs more than the move.* Refuted if S1 and S2 can be met by touching fewer than the six sites above. They can't, because each one reads the stored outcome or restates the not-run rule itself.

The alternative the planner will likely take is to add a `pending_held()` helper in `list.rs` and one more condition in `next.rs`, and patch `round_outcome` and `none_unrun` separately. It works, but it adds a seventh statement of the rule and leaves (3) and (6) disagreeing. The restructure is justified only because S1 and S2 already force edits to every one of those sites. If a planner shows that S1 can be met without changing `round_outcome`/`none_unrun`, for example by always running proofs as commands, the case narrows to S2 alone. A typed `Standing` read by `next.rs` would still be needed then.

## Areas where the present structure holds

- **S3, runner adapters.** Each family's log ids, report ids, narrowing pattern and rerun live in one `impl Adapter` (`tomlctl/src/gate/runner/mod.rs:45`), and `parse_log` (`mod.rs:446`) just unions them. The nextest retry bug is local: `failed_ids` at `cargo.rs:319` matches `TRY n FAIL` and `FLAKY` lines, so a test that later passed is a failed id. That needs a last-result-per-id rule inside the cargo impl. pytest setup errors and the pytest and .NET id forms are likewise within `python.rs` and `dotnet.rs`. Inside a wrapper, the path is the same adapter read through `run_list.rs:938` and `record.rs:486` `runner_ids`. Refuted if two families need the same final-result rule implemented identically. Then it belongs in `parse_log`, which is still not a restructure.
- **S4, bookkeeping.**
  - Stale rerun and lock pruning on gate replacement is one function (`tomlctl/src/plan/milestone.rs:961–1000`), copied three times for probes, reruns and locks. Folding those copies is tidying, not forced.
  - Duplicate base and rerun commands are confined to `base_list` (`list.rs:1309`).
  - The reap's session check is confined to `gate/reap.rs:20` and `os_*::end_recorded`.
  - Labels are the `source` strings built in `gate_sets_with`/`add_pending`.
- **S5/S6, visual pass.** The prompt is built in one function (`claude/workflows/implement-visual.js:164`), so a per-state manifest is one more argument and prompt section. The read bans are prose in `claude/agents/ui-inspector.md:24–53`, and control sizing is one paragraph of `references/defects.md:119`. One finding for the planner: an inspector with `Read` can also open `tasks.toml`, whose milestone spec holds `ui_controls` (`tomlctl/src/tasks/schema.rs:338`). The bar has to name it beside the capture script, the declaration and earlier rounds' notes.
- **S8 and S10** are prose in the plan-worker agents and `implement-engine/references/questions.md`, with no code seam.
- **S9, agents transcript paths.** The raw stored path is read at `tomlctl/src/agents/record.rs:297` and `:507`, `glimpse/src/app.rs:2182` and `glimpse/src/runtime.rs:378`. glimpse links tomlctl as a library (`glimpse/Cargo.toml:27`), so a single resolver in `tomlctl::agents`, from the stored form plus harness to an on-disk path, serves all four, and a `tomlctl agents` convert verb sits beside `record`. That is an extension. Refuted if glimpse reads `transcript_path` somewhere other than the snapshot's agent rows.

Coverage: read in full or in the relevant ranges: `tomlctl/src/plan/gate/record.rs` (1–320, 317–830, 1463–1487), `tomlctl/src/plan/gate/list.rs` (100–860, 1439–1462), `tomlctl/src/plan/next.rs` (120–420), `tomlctl/src/plan/checkpoint.rs` (255–300), `tomlctl/src/plan/emit.rs` (285–370), `tomlctl/src/plan/schema.rs` (540–650), `tomlctl/src/plan/milestone.rs` (925–1000), `tomlctl/src/gate/runner/mod.rs` (36–125, 437–512), `tomlctl/src/gate/runner/cargo.rs` (300–380), `tomlctl/src/gate/extract.rs`, `tomlctl/src/gate/reap.rs` (20–100), `tomlctl/src/agents/record.rs` (280–310, 495–640), `claude/workflows/implement-visual.js` (whole), `claude/agents/ui-inspector.md` (whole), `claude/skills/ui-capture/SKILL.md` (whole), `defects.md` (1–20, 117–119); grep sweeps of `implement-engine/references/*.md` for held, glimpse for `transcript_path`, and tomlctl for verdict callers.

Alternatives ruled out:
- A shared final-result layer across runner adapters: the defect is per family.
- A `GateOutcome::Pending` stored variant: the stored outcome is read by older stores, and `Standing` can derive it from the held mark.
- Splitting `list.rs` further, for example narrow and base into their own files: no S1 to S4 edit is forced by their being together.
- Moving glimpse's transcript handling: one tomlctl resolver suffices.
- Restructuring `implement-visual.js`: the manifest fits the existing prompt builder.

Not run: no build or test, since every claim above rests on reading the code. The two refutation checks for the `plan next` route and for `gate_passed` are each one unit test call.
