Verdict: restructure the backlog row core only (an item's identity becomes a set of fingerprints apart from its id, and its fields become one table); plan, review, apply and implement keep their structure, and the checkpoint is a new step of implement-engine

```toml sources
read_at = "b9b4ef9fde8f5deb500336fa1b63a0d0d4df05ee"
dirty = []

[[source]]
path = "tomlctl/src/backlog/ids.rs"
line = 87
claim = "derive_id ranks against stored fingerprints, never against stored ids"

[[source]]
path = "tomlctl/src/backlog/ids.rs"
line = 30
claim = "the fingerprint covers kind, area and summary"

[[source]]
path = "tomlctl/src/backlog/add.rs"
line = 249
claim = "add folds onto a row only when its one stored dedup_id equals the new one, then derives an id"

[[source]]
path = "tomlctl/src/backlog/add.rs"
line = 385
claim = "build_row writes each field by name"

[[source]]
path = "tomlctl/src/backlog/edit.rs"
line = 111
claim = "edit refuses summary, kind and area because they feed the id"

[[source]]
path = "tomlctl/src/backlog/edit.rs"
line = 65
claim = "Edit has one struct slot per field, repeated in apply, parse, advisories and dispatch"

[[source]]
path = "tomlctl/src/backlog/check.rs"
line = 415
claim = "check renders a candidate without its dismiss_reason or terminal_reason"

[[source]]
path = "tomlctl/src/backlog/compact.rs"
line = 133
claim = "compact exempts only promoted rows from ageing out"

[[source]]
path = "tomlctl/src/backlog/schema.rs"
line = 207
claim = "statuses with a date and companion field come from one table"

[[source]]
path = "tomlctl/src/backlog/query.rs"
line = 164
claim = "area_matches selects areas below a prefix, never an area above a path"

[[source]]
path = "tomlctl/src/backlog/triage.rs"
line = 125
claim = "the glimpse facade offers dismiss, reopen and resolve, and leaves promotion to the CLI"

[[source]]
path = "tomlctl/src/layout.rs"
line = 110
claim = "the layout stamp is current only at exactly LAYOUT_VERSION"

[[source]]
path = "tomlctl/src/layout.rs"
line = 162
claim = "check_store_path is the gate every io read and write of a flow store passes"

[[source]]
path = "xtask/src/migrate/classify.rs"
line = 133
claim = "a repository at the current layout version returns early from the migration"

[[source]]
path = "tomlctl/src/inputs.rs"
line = 671
claim = "a capture's kind hint is validated against the backlog kinds"

[[source]]
path = "glimpse/src/actions.rs"
line = 45
claim = "glimpse offers moves by ledger and status, not by item kind"

[[source]]
path = "glimpse/src/actions.rs"
line = 499
claim = "glimpse holds its own copy of the seven kinds"

[[source]]
path = "tomlctl/src/tasks/milestones.rs"
line = 196
claim = "the pick is the first runnable milestone in store order"

[[source]]
path = "tomlctl/src/plan/stage.rs"
line = 86
claim = "only elaborate and cold-read runs are milestone scoped"

[[source]]
path = "tomlctl/src/plan/close.rs"
line = 27
claim = "a flow closes only when every milestone is done or empty"

[[source]]
path = "tomlctl/src/plan/check.rs"
line = 384
claim = "plan check only tests that Success criteria has content"

[[source]]
path = "tomlctl/src/plan/milestone.rs"
line = 484
claim = "milestone add --before inserts ahead of a milestone not yet run"

[[source]]
path = "tomlctl/src/review/bounds.rs"
line = 59
claim = "compute takes the list of stamps from its caller"

[[source]]
path = "tomlctl/src/review/runs.rs"
line = 363
claim = "the reviewed stamps are printed and not stored on the run"

[[source]]
path = "claude/skills/apply-engine/SKILL.md"
line = 178
claim = "the apply milestone is added with no placement"

[[source]]
path = "claude/skills/implement-engine/references/finish.md"
line = 73
claim = "the close offer fires once every milestone is done or empty"

[[source]]
path = "claude/skills/implement-engine/references/finish-reentry.md"
line = 13
claim = "the discovery step restates the mint rule and is read only when its trigger fires"

[[source]]
path = "claude/skills/backlog-clear/SKILL.md"
line = 85
claim = "unattended clearing picks untiered rows by kind debt or annoyance"
```

## What the change does to the code as it stands

The three parts differ. Planning and checkpoints add records and steps at seams that already exist. The backlog part breaks an assumption the row core is built on: an item's id, fingerprint, kind, area and summary are one value.

"Probed" below means run with the installed tomlctl 0.31.0 in a scratch repository.

### Claims that justify the restructure

**1. The identity model will force a break on every corrected item.** `edit` refuses `summary`, `kind` and `area` because they feed the id (`edit.rs:111`). Lifting the refusal is not enough. `add` finds a known item by one stored `dedup_id` (`add.rs:249`), and `derive_id` ranks against stored fingerprints, never stored ids (`ids.rs:87`). Probed: an item's summary was changed and its `dedup_id` recomputed, the id kept. Capturing the original wording again then failed with `backlog id "B-30076840" appears more than once`, exit 1. Keeping the old `dedup_id` instead leaves the corrected wording with no exact match, so `add` mints a second item for it.
*Refuted if* an edited item can be re-captured under both its old and its new wording and land on the same id without a change to `ids.rs` and `add.rs`.

**2. The same model has nowhere to record a sighting under different wording.** A bump needs an equal fingerprint (`add.rs:249`), so a reworded problem can only be linked as `related`, which mints a row. Editing in place, rewording and a rejection that is found again all need one thing: several fingerprints on one item.
*Refuted if* a verb can already raise `seen_count` on an id the caller names. I found none.

**3. The fingerprint covers `kind` (`ids.rs:30`), and this change renames the kinds.** Every stored fingerprint goes stale at migration, and every later correction of a kind re-keys an item. Dropping `kind` is safe on this store: its 862 rows have no two sharing area and summary (counted by script).
*Refuted if* two real items share area and summary and differ only in kind.

**4. Per-field code will force about six edits in `edit.rs` for each new field, and more in `add.rs`.** A field such as `base_sha` appears in the `Edit` struct (`edit.rs:65`), `apply_to_row`, `parse_edit_rows`, the dispatch parameters and the editable list, and prose fields also in the advisory scan. `add.rs` repeats the pattern in `AddRequest`, two 14-argument functions and `build_row` (`add.rs:385`). The change adds kind, area, summary, need, problem, proposal, value and what would settle it: eight fields.
*Refuted if* the plan adds at most one or two editable fields.

## The structure I would draft

All of it stays inside `tomlctl/src/backlog/`. No new store, crate or engine.

| Module | Responsibility |
|---|---|
| `identity.rs` (from `ids.rs`) | Minting an id from the birth wording, widening while the id itself is taken. Finding an item by any of its fingerprints. Adding a fingerprint. Refusing one another item holds, and naming that item |
| `fields.rs` (new) | One table of row fields: name, shape (text, list, or one of a vocabulary), who writes it (edit, triage, focus, relate, minted), whether it is scanned for secrets, whether it survives compaction |
| `schema.rs` | Statuses, their date and companion pairs, and validation, reading `fields.rs` |
| `edit.rs`, `add.rs` | Generic over the table. An edit is an id, values to set, and list additions and removals. Prose goes in by file or record, so new prose fields need no flags |
| `migrate.rs` (new) | The only code that knows the old format. One-shot and deletable |

**The row.** `dedup_id` is replaced by `fingerprints`, a list holding the birth wording, every corrected wording and every wording it was seen under, each hashed over area and summary. `id` never changes after the mint, so evidence directories, `closes` links and relations hold. Deriving the id from the birth wording still lets two worktrees agree on it.

**What it is and what it needs.** `kind` becomes defect, debt, direction or question. `need` becomes ready, decision or investigation. `context` gives way to `problem`, `proposal`, `value` and `settled_by`.

**Directions.** Add a `parked` status with its date and reason to the status table (`schema.rs:207`); validation and clearing on transition follow from the table. Two places do not follow and must be edited: `compact` would age a parked item out, since it exempts only promoted rows (`compact.rs:133`), and `focus` must drop it from the queue. "Take" is a `triage` move that keeps the item `open` and sets `need` to ready. It must not be a promotion: a promotion needs a flow to exist, which is why the glimpse facade leaves it out (`triage.rs:125`). Plan approval already promotes an item when a task closes it.

**Rejections.** `check` must print the reason and give a rejected item its own verdict. Probed: proposing a dismissed direction again, word for word, returned `duplicate` with `context` empty and no reason, and `add` then bumped the rejected row. A reworded proposal in the same area came back only as `related`, matched on area at score 0.18. Word matching will not catch that case, so the procedure must have the agent read the directions on the same ground, rejected and parked ones included, before proposing.

## Claims about the parts that should not be restructured

**5. Migration: a verb in tomlctl, gated on the backlog file's own version, not the layout version.** Bumping `LAYOUT_VERSION` would lock every flow and review store in the repository, because the stamp must match exactly (`layout.rs:110`). Probed: changing the stamp to 2 made `flow list` refuse as well as `backlog list`. The backlog's `schema_version` is checked by nothing today: probed, a store set to 2 was read and written normally. One check beside `check_store_path` (`layout.rs:162`), which the io layer calls for every store, covers the verbs, and the glimpse read facade needs a second call because it reads the file itself. So I withdrew an obvious restructure, a single load and save module for the backlog: nothing forces it.

`cargo xtask migrate` is the precedent for old formats, but it returns early for any repository already at the current layout (`classify.rs:133`), and `/backlog` runs in repositories with no dev-tools checkout at hand. A `tomlctl backlog migrate` leaf fits the trigger better, at the cost of an exception to the rule that only xtask knows old names. The planner should record that as a decision. The verb must also rewrite `capture_kind` in pending `inputs.toml` records, since that hint is checked against the backlog kinds (`inputs.rs:671`).

Kinds that map by rule: bug and flaky-test to defect (flaky-test also as a tag), debt, direction and question to themselves. `annoyance` (123 rows here) and `other` (1) do not map. Those rows migrate with `need` set to investigation and are listed in the output, so nothing is dropped and `/backlog` settles them by edit.
*Refuted if* `cargo xtask migrate` can be run from every repository `/backlog` is used in.

**6. Looking up the ground needs a new filter, not a module.** Opening a plan, closing a milestone and running a checkpoint all ask for the items touching a set of files. `area_matches` (`query.rs:164`) selects only areas below a prefix. Probed: an item with area `src/gate` is not found from `src/gate/run.rs`. Add `backlog list --touching <path>...`, which matches in both directions and against evidence paths.
*Refuted if* every item's area is a file.

**7. The procedure for raised and settled items needs one home.** The mint rule is already written twice, in `backlog-capture` and in `finish-reentry.md:13`, and the new rule for closing an item on proof contradicts `/backlog` Step 2, which never applies a disposition the user did not give. Put lookup, closing on proof, and the sorting of new items in one reference under the `backlog-capture` skill, and have plan Open, milestone finish, checkpoint and `/backlog` point to it. `finish-reentry.md` step 8 is read only when its trigger fires (`finish.md:15`), so the lookup at every milestone has to move into `finish.md` itself.

**8. Planning: no restructure.** A `serves` list on the milestone is an optional field like those beside it, so the task store's version need not move. `plan check` reads the brief today only to see that the section has content (`check.rs:384`), so criteria need ids in the brief, such as `S1`, and the new finding belongs in its own submodule beside the two `check.rs` has. Apply, settle and cleanup milestones serve no criterion of their own and need a stated exemption that `plan check` still reports on an unapproved plan. The approval screen already must show deferred milestones (`approve.md:100`); making them a choice is a text edit.

**9. The checkpoint is a step of implement-engine, not a new engine.** It sits in `finish.md` between the commit and Next. The pieces:

- `tomlctl plan checkpoint` (a small leaf like `plan/schedule.rs`): computes whether to offer one, the reasons, whether the next milestone builds on the work, and the unreviewed and remaining milestones. The offer is recomputed, so only the answer is stored.
- `references/checkpoint.md`: the offer, then review, related items, picks, and the question for each remaining milestone.
- `references/cleanup.md`: turns the queued small fixes into one gated milestone.

A `checkpoint:<id>` run row can hold the state with no new record type: probed, `plan run start` and `run skip` both accept that step name. An open one then makes `plan stage` say to relaunch or abandon it, so `is_milestone_scoped` (`stage.rs:86`) and the re-entry index need an entry.

**10. Review needs a subset, not a new mode.** `bounds::compute` already takes the stamps from its caller (`bounds.rs:59`). But the stamps a run covered are printed and never stored (`runs.rs:363`), and `head` is left out when follow-up commits exist, so what has been reviewed cannot be recovered from the store. Store the stamps on the run and add an option that passes only the uncovered ones.

**11. Apply will run the user's picks too late unless it is told where to go.** Apply adds its milestone at the end (`apply-engine/SKILL.md:178`), and the schedule picks the first runnable milestone in store order (`milestones.rs:196`), so later feature milestones would run first. `--before` exists (`milestone.rs:484`). Apply must accept it from a checkpoint, and return after scheduling, since its step 9 starts the implement engine that called it. Cleanup uses the same placement.

**12. Dropping a milestone needs no new verb.** A flow closes only when every milestone is done or empty (`close.rs:27`). Probed: a deferred milestone with no rows, updated with `--elaborated --reason`, reads `empty`. So remove the rows with a reason, then flip it. Moving it to the backlog captures a direction first.

**13. The cleanup queue is the backlog itself.** Items of this flow that are ready and tagged for cleanup are the queue, through the existing flow and tag filters. Before the close offer (`finish.md:73`), a non-empty queue mints the cleanup milestone, the schedule stops reading finished, and the close offer comes after its commit with no change to its test.

## Edits the kind change forces outside the backlog module

- `glimpse/src/actions.rs:499` holds its own list of the seven kinds, and `:45` offers moves by status alone. Take and park apply only to directions, so the offer needs the item's kind.
- `backlog-clear` picks untiered rows by `debt` or `annoyance` (`SKILL.md:85`); it should pick on `need` ready.
- The kind list is written out in the shared block of `implement-lite` and `implement-deep`, and in both plan worker agents.

## Order

Row core and migration first, with the binary installed behind a gate, then glimpse, then planning, then the checkpoint. Skill text that names new verbs must follow the install.

## Coverage

Read in full: `ids.rs`, `normalise.rs` (non-test), `tasks/milestones.rs` (non-test), `plan/schedule.rs`, `plan/close.rs`, `plan/open.rs` (non-test), `backlog/next.rs`, `commands/backlog.md`, `commands/backlog-clear.md`, and the `backlog-capture`, `backlog-clear`, `plan-engine` and `implement-engine` skill files, with `finish.md`, `finish-reentry.md` and `report.md`. Read in part, at the seams cited: `schema.rs`, `add.rs`, `check.rs`, `edit.rs`, `triage.rs`, `compact.rs`, `query.rs`, `relate.rs`, `layout.rs`, `ledgers.rs`, `bounds.rs`, `runs.rs`, `plan/milestone.rs`, `check.rs` and `next.rs` under `plan/`, `apply-engine`, the plan-engine references, and glimpse's `ledger.rs` and `actions.rs`. Not read: `cluster.rs`, `evidence_ops.rs`, the review-engine references beyond triage, and glimpse's views.

A listing of live directions printed the titles of several backlog items about this same work, and sample rows near the end of the store included one tagged `flow-steering`. I did not open the others and no claim rests on them. No flow note, plan or task store was read.

Alternatives ruled out:

- **Extend `edit` in place, keep one fingerprint.** Fails by claim 1, and leaves claim 2 unmet.
- **Random ids.** Would free identity, but two worktrees capturing the same problem would stop agreeing on its id, which the current derivation is built to give.
- **A separate store for directions.** Would need its own check, compaction, relations and glimpse surface for the same row shape, and proposing one would mean searching two places.
- **A new engine or store for checkpoints.** Review, apply, the schedule and run rows already cover each part, and the intent rules it out.
- **A backlog counterpart of `review schedule`.** Cleanup is a handful of tasks with `closes` links, which `tasks add-many` already writes.
- **Splitting the large plan modules.** Their size forces no edit on this change.
