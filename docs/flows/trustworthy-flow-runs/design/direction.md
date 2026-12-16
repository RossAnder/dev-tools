# trustworthy-flow-runs: direction

## Overarching

Code first, dogfooded (D7). Every change to tomlctl, glimpse and xtask lands in milestone A, with
the tomlctl reference docs its flags and classes need, and A ends on an external
`cargo xtask install`. Milestone B then edits the harness prose and the visual Workflow that
describe and use the new behaviour, and B is gated by the verdict A installed, so B's own held
install gate is the first live use of the held-command rule.

What the flow optimises for: a verdict a person can act on without re-checking it. A gate that
says passed means every owed check ran or was proved; a gate that says failed means something
failed; anything else reads as owed, never as failed. An inspector's pass on a control means it
saw the defect, not that it read where the defect was planted. A stored record opens on any
machine.

What it gives up: a smaller diff. The gate rule moves into one module (D1) rather than being
patched at six sites, and plant size is held by guidance, not by a check (D5).

Every task stays consistent with these expectations:

- **One statement of each rule.** A rule about what a round owes or whether a gate stands lives
  in `tomlctl/src/plan/gate/verdict.rs` and is called, never restated. A task that finds itself
  writing a second copy of a rule stops and calls the one that exists.
- **Fix at the source of a fact.** A runner's wrong ids are fixed in its adapter, never patched
  downstream in the proof judge; a path is relativised where it is written and resolved by one
  shared helper.
- **Old stores keep working.** A stored row written before this flow (an absolute transcript
  path, a held row with no mark, a run with no proof rows) still reads, with the meaning it had
  where the new rule cannot tell.
- **No new dependency.** Nothing here adds a crate or an npm package.
- **Docs move with behaviour.** A tomlctl flag, class or output key a task changes is changed in
  its `claude/skills/tomlctl/references/` page in the same task, since the dispatch tests read
  them.

## Milestone A

The tools. A delivers S1 to S4 and S9 in full and the store and emit half of S5:

- `verdict.rs` owns `Owed` (commands, held commands with who held them, proofs) and a
  `Standing` per milestone, with the held mark stored on `GateCommand`, per
  `design/verdict.md`.
- A proof whose covering gate finished pass or flaky but could not judge it is recorded `not_run` with `unjudged = true` and owed by the standing (D8)
  (S1); a held command never fails a run's outcome and is owed by the standing until a passing
  row or an accept settles it, for both kinds (S2, D2); `plan next` routes an owing run to
  `gate`, a failed one to `gate-fix`.
- Review may write handover edits, always as the user's call (D3).
- Runner adapters report final results and ids that line up (S3); gate bookkeeping loses its
  duplicates and the reap checks a session's start time (S4).
- a milestone's `ui_describe` map, written by a repeatable `--ui-describe 'NAME :: TEXT'`, describes each state and control, carried by `plan emit gate-list`'s `visual`
  object and by the visual Workflow's args (S5, D4); the Workflow and the inspector body are
  B's.
- Transcript paths are written relative and resolved by one tomlctl helper that glimpse calls;
  `cargo xtask migrate-transcripts` rewrites old rows (S9, D6).

Tasks of A read the direction as: change the Rust, its tests and the tomlctl reference pages
together; leave the engine skills, agent bodies and Workflow scripts to B.

## Milestone B

The behaviour. B makes the harness say and use what A built (S5, S6, S8, S10):

- The implement engine's gate, gate-fix and checkpoint references describe the verdict: owed,
  held and failed, with no "read the runner, not the record" workaround.
- The review engine and plan-risk lens describe handover edits as the user's.
- The visual Workflow passes each state's description; the inspector is barred from the capture
  script, the capture declaration, `.claude/flows/` and earlier rounds' notes, and its note
  never names a planted state.
- The control guides ask for a plant the size of the smallest plausible real defect.
- The plan workers may not copy the tree to build.
- `verification.md` uses the method-only .NET rerun.
- The questions reference states the live check's result.

Tasks of B read the direction as: describe only behaviour the installed binary has; name no
verb, flag or key A did not land.
