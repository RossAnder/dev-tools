# Direction

## Overarching

The v2 set becomes the only harness, under plain names, by cutting v1 in an order that never
breaks the v2 harness running in this repo or in the seven other repos before the final rename.
Every removal lands after its last caller is gone. Every breaking change (store names, run dirs,
store schema, verb flags, command/skill/Workflow names) lands in one rename milestone, behind a
migration that the user runs per folder with `cargo xtask migrate <folder> [--apply]`.

What it optimises for:

- **No compatibility code, ever.** Nothing in tomlctl reads an old name. The old-to-new name map
  lives only in `xtask/src/migrate/`, outside every swept tree (decision: the structure challenge's
  draft, `notes/structure-challenge.md`).
- **One place per name.** `tomlctl/src/layout.rs` owns every store file, scope dir, run dir,
  `[[runs]].command` value and lens-skill dir name. Milestone A fills it with today's values
  without changing behaviour; the rename milestone flips it.
- **Other repos keep working until the rename.** Each milestone before the rename only adds or
  removes v1 pieces. No v2 store, verb, flag or name a v2 carrier uses changes until then.
- **The engine that runs this plan keeps working.** tomlctl additions are installed before any text
  names them. Text that stops calling a v1 verb lands before the verb is cut. The rename runs from
  a fresh session and installs nothing: the user's cutover handover installs, relinks and migrates.

What it gives up: the root CLAUDE.md reads stale until milestone E rewrites it, and the crate
CLAUDE.md files and READMEs until F (no gate reads them, except the tomlctl README's feature table and capabilities sample, which `tests/capabilities.rs` pins and which change with the verbs they list). Between the deletions and the cutover, `~/.claude` may hold dangling links to deleted
v1 entries, until the new link script prunes them at cutover.

Every task stays consistent with these rules:

- Cut, don't deprecate. Delete v1 text and code outright. Never leave a "v1 used to…" note or a
  fallback branch.
- Do not rename anything to a non-v2 name before the rename milestone. Earlier milestones keep
  `-v2` names exactly as they are, so other repos' linked carriers keep resolving.
- The per-file change lists in `docs/ideas/consolidation/survey-*.md` are the work lists. Their
  line numbers are as of 2026-12-14, so re-anchor by content before editing.
- A task's edit to a gate-pinned file (the `cli::dispatch::tests` tables, `shared-blocks.toml`,
  hook wiring) lands with what it pins, in the same milestone, as `notes/gate-pins.md` lists.
- Engine commits are marked by the line `ENGINE-AUTOCOMMIT: <engine>` (`plan`, `implement`,
  `apply`), where `<engine>` names the committing engine. The engine states that line in the
  context it hands commit-conventions when it invokes the skill for a commit, never in the
  commit message. commit-conventions detects it in that surrounding context, as it detected v1's
  `IMPLEMENT-AUTOCOMMIT: phase-2-step-5`, skips its atomicity split offer, and never writes the
  line into the message (README decision D13; this plan's decision D18).

## Milestone A

Foundations in tomlctl, all non-breaking, installed at the end so later milestones can name them:

- the `plan close` verb (decision D2)
- implicit `flow resolve` skips complete flows
- the registry rides the flow-store commit
- `review` stops being a closed status
- `plan open` stops seeding the execution record, and `flow doctor` stops checking for it
- the layout module, holding today's names
- two file splits that keep later milestones file-disjoint: the dispatch tests' `skills.rs` into blocks and
  carriers modules, the contract tests staying in it, and `items.rs` into kept and ledger halves

Nothing here changes what any existing caller sees, except that a complete flow no longer resolves
implicitly, and a flow at `review` (every one a v1 flow) no longer counts as closed to backlog promote and reconcile.

## Milestone B

v2 stops calling, reading or writing anything v1, with v1 still in place, and lumina leaves the
repo:

- review stage 0 resolves with one `flow resolve`
- the plan family is flow-only
- the apply engine loses its v1 branches and gets its selection rule written out
- the implement engine offers `plan close`
- approve stops recording the execution record
- `/backlog` promotes to flows only
- test-bootstrap absorbs the vet steps
- measurement drops the v1 baselines
- the lens files drop `v1_category`
- commit-conventions keys on the engine marker
- lumina is archived to `~/dev/lumina-archive` and deleted here with every shared line

Text edits change files in place and rename none, `-v2` names included. Each one must still work with the binary installed
by milestone A.

## Milestone C

The v1 harness is deleted: the 9 v1 commands, the cut skills, `flow-bootstrap`, the two markdown-only
checks, and the dispatch-test rows that named them. The kept generic agents (`implement-*`,
`research-*`, `verification`) become standalone: their descriptions name no v1 call site, and their
bodies carry no ledger ids, FILE-BUDGET, vet step or execution-record rules. Deleting is the
point, so no task rewrites a file it could delete.

## Milestone D

tomlctl and glimpse lose every v1 verb, module, field and view whose last caller milestones B and C
removed. Each verb group is cut with its docs, tests and capability rows. glimpse drops its ledger
tabs, execution-record header, checkpoint verdicts, `[policy]` display and v1 inputs targets before
the tomlctl facade goes. `docs/plans/` goes with its corpus gate. The v2 store names stay
exactly as they are, and the schema loses only values no store outside dev-tools holds (the
exported status and its fields, the markdown plan finding fields, the review, optimise and
plan-review inputs kinds); every other schema change is the rename's. Elaborated once B and C have landed, from what then
still names each piece.

## Milestone E

The one breaking milestone, run from a fresh session:

- the layout module flips to the plain names
- each store gets one required version, and the repo-level layout stamp `.claude/layout.toml` is
  added
- the new binary refuses an unmigrated repo, naming `cargo xtask migrate`
- the D3 schema strip, with `[[checkpoints]]` merged into `[[milestones]]` and every `checkpoint`
  key and flag renamed to `milestone`
- `cargo xtask migrate`
- every command, skill, Workflow and link-script rename, together with each of its callers; the
  old -v2 Workflow scripts stay beside their renamed copies, because this milestone's own run
  relaunches them through their config-dir links, and F deletes them
- the root CLAUDE.md rewritten for the plain harness after the renames, so the session that runs F
  after the cutover loads current instructions

It installs nothing: the cutover handover does that, outside any engine run. Elaborated once D has
landed.

## Milestone F

After the cutover, run under the new names. Milestone E left v1 and `-v2` names in shipped source,
tests and docs, so F finishes the sweep the brief's success criteria ask for:

- the old -v2 Workflow scripts E kept are deleted, and their config-dir links pruned
- tomlctl and glimpse source: a flow is called a flow, never a v2 flow; the v1 store names leave the
  seeding list, the store guard, messages and tests; the code the v1 cut left dead goes, so clippy
  is clean on every target
- `tomlctl sweep` skips `docs/flows/**` by default in place of `docs/plans/**`
- the tomlctl and glimpse READMEs, glimpse's CLAUDE.md and statusline's one line describe what the
  installed binaries do, with every cut verb and view gone
- `docs/`: the last lumina documents move to the archive, the finished idea docs go, and the design
  and idea docs that stay lose `v2` from their names
- the final sweep proves it, then the gate installs both binaries

Rules for every task here:

- With one harness there is nothing to tell apart, so drop the qualifier instead of swapping in
  another: "a v2 flow" becomes "a flow", and "the v2 review store" becomes "the review store". Where
  a sentence only made sense as a contrast with v1, rewrite or delete it. A flow with no `plan.toml`
  is "a flow with no plan store".
- Cut, don't deprecate, as in Overarching. No note says what a name used to be.
- `xtask/src/migrate/` and its tests keep the old names: they are the migration's name map. So does
  `tomlctl/tests/fixtures/review_replay/`, a recorded tree.
- Example paths in tests, such as `lumina/server/...` or `docs/plans/x.md`, are arbitrary strings
  and stay. Text a user reads, such as `--help`, uses a path that exists in this repo.
- Notes under `docs/flows/` are history and are not edited, even where they cite a renamed doc.

The flow closes by the closer offer at the end of the run.
