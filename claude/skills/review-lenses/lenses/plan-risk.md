+++
id = "plan-risk"
status = "stable"
families = ["plan"]
mode = "judgement"
produces = ["defect", "cleanup", "advisory"]
owns = ["rollback-adequacy", "risky-task-checkpoints", "back-compat", "scope-realism"]
activation = "candidate"
slice = "whole-scope"
+++

# plan-risk

## Question

If a task in this plan goes wrong, can its milestone's commit be reverted cleanly, who outside the plan does it break, and can the tasks as sized deliver the scope at all?

## Owns

`rollback-adequacy` — a failure a revert of the milestone commits cannot undo: a task whose effects survive a revert of its milestone's commit (a migration already applied, data rewritten in place, an external system called, a file outside the repository written), or a failure that would only surface after later tasks have built on it inside the same milestone.

`risky-task-checkpoints` — a migration, schema change or public-API change that shares its milestone with unrelated work, so the milestone's one commit also carries that work and the risky step cannot be bisected or reverted on its own.

`back-compat` — existing users, stored data or callers the plan breaks without a task handling them: a changed file format with no reader for the old one, a renamed command, flag or config key with no alias or migration note, a public signature changed under external callers, a stored value the new code no longer accepts.

`scope-realism` — scope or effort the plan's tasks cannot deliver: a goal no set of tasks reaches, an effort total out of proportion to what the tasks describe, or a single task carrying work the rest of the plan assumes is done.

## Probes — plan

Read the milestones first: each one is gated and committed as a unit, in the order its `after` list allows, so a milestone's commit is the unit a rollback restores to. How the work is cut into milestones is the plan's decision: review where risky tasks sit among the milestones, never whether there are enough of them.

- For each task, ask what a revert of its milestone's commit leaves behind. Migrations, data backfills, files written under the user's home or another repository, calls to external services and published artifacts all survive a revert; a task producing one needs a rollback step, a forward-fix plan or an explicit note that it is irreversible.
- Find every migration, schema change, stored-format change and public-API or CLI-surface change. Check its milestone does not also carry unrelated tasks into the same commit; a risky task buried inside a large milestone is a finding.
- Walk each milestone as the unit a rollback restores to. A milestone whose failure would be discovered only by a task or gate in a later milestone means the restore point is already past the damage.
- For each surface the plan changes — a file format, a command, a flag, a config key, an exported type, a wire shape, a stored record — find who reads or calls it today outside the plan's scope: other repositories, installed binaries, user configuration, data already on disk. A change with no compatibility task, alias, version gate or migration is a back-compat break.
- Check that a break the plan accepts deliberately still has its migration written down: as a task, or as a handover row only when no agent could perform it.
- Check each handover row. One an agent could perform, one that bundles several steps, and one whose `reason` is not one of the six in [`plan handover set`](../../tomlctl/references/plan.md#plan-handover-set), or that lacks a `when` or a `done_when`, is a finding; its fix moves the work to its home (an edit is a task; an install, link or deploy is a gate on the last milestone; a success criterion is an `accept` check).
- Compare the brief's Intent and Success criteria with what the tasks build. A promised outcome no task produces, or a task list whose effort total is far below the work its details describe, is a scope-realism finding; name the missing work.
- Performance and security risks the plan introduces without any task addressing them belong here only as the risk to the rollout; the defect itself belongs to the security or perf lenses.

## Does not flag

- Confirmations: a risky task in a milestone of its own, or a format change with its migration task, is counted in the coverage note.
- The milestone cut itself. Never recommend more milestones, or per-task commits, for their own sake; how the work is cut is the plan's decision.
- Dependency-edge correctness and milestone-cut validity, which plan-dependencies owns with the `STORE CHECK` fence; this lens judges where risky tasks sit relative to the milestones, not whether the cuts are valid.
- API currency, deprecations and advisories against pinned dependencies; external-validity owns those.
- Breaks the plan records as accepted in a decision, the brief's Non-goals or a design file, with the affected users named; challenge one as advisory with `angle = challenge` only when the record is missing a migration step it needs.
- Theoretical rollback scenarios with no task that produces them, and generic "add a feature flag" or "add monitoring" advice with no named failure.
- Callers and consumers inside the plan's own scope that a task already updates.
- Effort estimates that are off but still land within the plan's own sizing rules; per-task sizing is plan-executor's.
- Risks outside the plan's scope, and anything the `STORE CHECK` fence already reports.

## Edit forms

Edits name a record in `target`, with its current value in `expect` and the replacement in `new`, as the plan-records reference sets out.

- `change` — move a risky task into a milestone of its own, `task:<ref>.milestone`, when that milestone exists and the move keeps every milestone a valid cut; a milestone that does not yet exist is a defect with `blocked_on = "design"`.
- `add` — a migration, alias or compatibility step to the task that breaks a surface, in `task:<ref>.detail` or a `task:<ref>.spec.constraints[+]` entry.
- `add` — a rollback or forward-fix note to a task whose effects survive a revert, in `task:<ref>.detail`.

A step an existing user must take that no agent can perform is a handover. A malformed handover row (a step an agent could perform, several steps bundled in one row, a bad `reason`, a missing `when` or `done_when`) is a defect with a `new` value on the field at fault: every handover edit is the user's, asked and applied once accepted, except a `done` edit, which is never applied, since only `plan handover done` marks a step performed. A missing handover row has no record to target, so it is a defect with no `new` on the task whose effect needs it, `task:<ref>.detail`, naming the handover `plan handover set` should mint, or one with `blocked_on = "design"`, as for a missing task.

A missing compatibility layer or a scope gap that needs its own task is a defect with `blocked_on = "design"`, naming the gap in `blocked_missing` and the task the plan must gain in `blocked_contract`.

## Advisory angles

- `risk` — a rollback or compatibility hazard whose likelihood depends on a deployment fact the plan does not state, such as whether other machines run the old binary.
- `direction` — a change to the rollout order or the milestone cut that would reduce risk, offered for the user to weigh, never asserted as a defect.
- `challenge` — a recorded decision to accept a break, when the evidence suggests the affected users are wider than the record assumes.

## Severity calibration

- `critical` — the plan, executed as written, loses or corrupts existing data, or leaves users with no path back: an irreversible migration with no milestone commit before it and no forward fix, or a stored format the new code cannot read with no migration.
- `major` — a real break or an unrecoverable failure with a nameable trigger: a renamed public surface with external callers and no alias, a risky task sharing its milestone's commit with unrelated work, a promised outcome no task delivers.
- `minor` — a narrow break or a recoverable rollback gap: an internal caller outside the scope, an effort total modestly short of the work, a handover that an agent could perform, that bundles several steps, or that lacks a `reason`, a `when` or a `done_when`. Such a step is `major` when it is the only thing verifying the plan's goal.
