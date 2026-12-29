# tomlctl — plan check classes

The classes `plan check` reports beside the `tasks check` classes, each with its severity and
meaning. The `plan check` verb, its flags and its output are [plan.md](plan.md#plan-check).

## Contents

- [Check classes](#check-classes)

## Check classes

`plan check` reports these beside the [`tasks check` classes](tasks.md#the-check-finding-classes).
A row or file that `plan milestone drop` removed is known, not unknown: a contract, handover or
decision bind naming one raises none of the `-unknown` classes, and a contract whose every task was
dropped is not checked at all. While a dropped milestone holds no row it raises none of the gate,
deferral, `after`, UI, surface, `serves` or ordering classes. A milestone holding surfaces is not held
to the `plan/ui-controls-missing`, `plan/ui-describe-*` and `plan/ui-accept-structural` classes.

| Class | Severity | Meaning |
|---|---|---|
| `plan/brief-missing` | error | `brief.md` does not exist in `docs/flows/<slug>/`. |
| `plan/brief-section-empty` | error | Intent, Non-goals, Scope budget or Success criteria has no content, or Request's heading stands with nothing under it; one finding per section. A brief with no Request heading, as an older one has, is not reported for it. |
| `plan/brief-changed` | error | The brief's digest differs from the newest approval's. |
| `plan/contract-no-check` | error | A contract has a blank `check`. |
| `plan/contract-task-unknown` | error | A contract's `tasks` names an id no row carries. |
| `plan/premise-task-unknown` | error | A premise's `at = after:<id>` names no row, including a non-canonical or non-numeric id. |
| `plan/premise-untracked-path` | warning | The `check` of a `pending` row's premise names a path the [content digest](plan-probes.md#when-a-premise-verdict-stands) leaves out: a flow store, an ignored file, or one outside the repository. Its verdict stands when that path changes, so record it again by hand then. A word holding `..` or `\`, or opening with `:`, is not read as a path, so a premise on `../out` gets no warning. One finding per premise; `ids` names the row. |
| `plan/handover-task-unknown` | error | A handover's `source_task` names an id no row carries. A done handover is not checked. |
| `plan/handover-incomplete` | error | An undone handover has no `reason`, `action`, `when` or `done_when`; one finding per handover naming the empty keys. |
| `plan/handover-blocks-unknown` | error | A handover's `blocks` names a task id no row carries. |
| `plan/handover-blocks-done` | warning | An undone handover's `blocks` names a task already done, so it held nothing back. |
| `plan/baseline-gate-unproved` | warning | A baseline gate of a milestone that is not deferred has no standing proof: no proof, a `fail` proof no user-stated or confirmed decision accepts, or a `null-control` proof whose task is no row of the milestone or holds no accept entry. |
| `plan/ui-capture-missing` | warning | A milestone that is not deferred, recorded with `--ui yes`, declares no `ui_states` and holds no surface, so its visual pass captures nothing. |
| `plan/decision-bind-unknown` | error | A `binds` entry is empty, a task id no row carries, or a path neither on a row's `files` nor under the repo root. |
| `plan/task-no-spec` | error | A row has no `[[specs]]` entry. |
| `plan/task-no-files` | error | A row has empty `files`, so `plan emit launch-args` drops it. A git or external step is a handover or a gate, not a task. A done row with a `commit` is not checked. |
| `plan/files-entry-too-wide` | error | A `files` entry is empty or `./`, or owns `.claude/` or `docs/flows/<slug>/`, case folded. An entry owns every path beneath it on a `/` boundary, slash or not, so the file-sharing classes count a folder and a file beneath it as one claim. A done row with a `commit` is not checked. |
| `plan/spec-orphan` | error | A spec is keyed on a `ref` no row carries. |
| `plan/spec-no-outcome` | error | A spec has a blank `outcome`. |
| `plan/spec-no-accept` | error | A spec has no `accept` entry. |
| `plan/spec-no-precedent` | warning | A row's spec has an `executor` of `lite` or `deep` and a `precedent` with no non-blank entry. Before the first approval it is raised on the rows of every milestone that is not deferred; on an approved plan, on the rows of a milestone an open `elaborate:<id>` run holds, deferred or not, and on each `pending` row with an empty `agent`, added after the first approval, in a milestone that is not deferred. Any non-blank entry satisfies it, `none found: rg -n retry src` included. `ids` names the row. |
| `plan/precedent-no-use` | warning | A row's `precedent` holds a non-blank entry that opens with no [use word](tasks-write.md#tasks-add-many). Raised on the rows `plan/spec-no-precedent` is raised on, whatever the row's `executor`. One finding per row; `detail` quotes the entries. The entry stays legal, and means the task extends or follows what it names. |
| `plan/extend-outside-files` | warning | An `extend` entry of a row's `precedent` names a path that no entry of the row's `files` owns, folders counted and case folded, or names no path. Raised on the same rows as `plan/precedent-no-use`, one finding per entry. Add the file to the row, or make the entry `call` or `follow`. `ids` names the row. |
| `plan/accept-no-check` | error | An `accept` entry has a blank `check`, unless its task's milestone is deferred or the entry is `run_by = "look"`, whose empty `check` is its shape. |
| `plan/ui-controls-missing` | error | A milestone declares `ui_states` and no `ui_controls`, so nothing shows its inspector fails a planted defect. `ids` names the milestone's rows. |
| `plan/ui-describe-unknown` | warning | A milestone's `ui_describe` names a state in neither its `ui_states` nor its `ui_controls`, so no inspector is shown that description. `ids` names the milestone's rows. |
| `plan/ui-describe-missing` | warning | A milestone not dropped and not yet committed declares `ui_states`, and a state or control of it has no `ui_describe` entry; the visual pass shows descriptions only when every name has one, so no inspector is shown any. `ids` names the milestone's rows. |
| `plan/look-without-states` | error | A task's `look` accept entry sits in a milestone that declares no `ui_states`, one holding surfaces included: a surface is judged by its critic and by the user, never by an inspector's look. |
| `plan/look-state-unknown` | error | A `look` entry's `states` names a state the milestone's `ui_states` does not list. A name that is a `ui_controls` state is called out, since a control is the inspector's to fail and never a `look` entry's. |
| `plan/accept-owner-invalid` | error | An `accept` entry's `run_by` is not `worker`, `gate`, `covered` or `look`; is `covered` with no `covered_by`; or a `covered_by` is set without `covered`. |
| `plan/accept-cover-unknown` | error | An `accept` entry's `covered_by` equals no gate of its row's milestone. |
| `plan/gate-probe-unknown` | error | A milestone's stored gate probe names a gate that is no longer one of the milestone's gates. |
| `plan/gate-meta-unknown` | error | A milestone's `gate_reruns` or `gate_locks` entry names a gate that is not one of the milestone's gates, as a hand edit or a later gate change can leave it. `plan milestone update --id <id>` restating `--gate-rerun` and `--gate-lock` against the current gates clears it. |
| `plan/external-gate-unknown` | error | A milestone's `external_gates` entry equals none of the milestone's gates, as a hand edit can leave it. `plan milestone update --id <id>` with the gates restated through `--gate` and `--external-gate` clears it. |
| `plan/means-required-no-reason` | error | A `means` entry with `binding = "required"` has a blank `detail`. |
| `plan/design-anchor-dead` | error | A spec's `design` citation resolves to no section. |
| `plan/deferred-no-reason` | error | A deferred milestone has a blank `defer_reason`. |
| `plan/criteria-unnumbered` | warning | Before the first approval only: the brief's Success criteria section has content but no bullet opening with an id, as in `- S1: <criterion>`. Names no task. |
| `plan/milestone-unserved` | warning | A milestone, deferred or not, has neither `serves` nor `support`. `plan milestone update --id <id>` with `--serves S1,S3`, or `--support '<what it is>'`, clears it. Not raised on an approved plan whose brief numbers no criterion, nor when the Success criteria section is empty. `ids` names the milestone's rows. |
| `plan/serves-unknown` | error | A milestone's `serves` names an id no Success criteria bullet opens with; one finding per milestone naming the ids. Not raised where `plan/milestone-unserved` is not. `ids` names the milestone's rows. |
| `plan/milestone-after-unknown` | error | A milestone's `after` names an id no milestone carries. `plan milestone update --after <id>` with a real id, or `--clear-after`, clears it. |
| `plan/milestone-after-forward` | error | A milestone's `after` names itself or a milestone not stored before it in `[[milestones]]`. `plan milestone update --after <id>` with an earlier id, or `--clear-after`, clears it. |
| `plan/probe-unhealthy` | error | An `accept` entry's recorded verdict is anything but `healthy`. |
| `plan/probe-absent` | warning | An `accept` entry of a `pending` row, with a non-empty `check`, `writes_build = false` and an effective owner of `worker`, has no probe. A row added after approval, which an audited store marks with a `[[changes]]` row of `field = "*"` and an empty `old`, is not reported, since probes run only before approval. Neither is a `tomlctl review anchor <finding> ... --gone` check on a row whose base premises hold the same command without `--gone`, as `review schedule` mints a removal: that premise passes only while the check fails, so it is the check's negative control. |
| `plan/needs-gate-effect` | warning | A pending row whose `needs`, followed at any distance, reach another row of its own milestone holding a gate-run `accept` entry with `effect = "external"`. That effect exists only after the milestone's gate, so the row cannot observe it while it runs. One finding per row; `detail` names the row, the reached row and its check. A row reached in another milestone is not reported, since its milestone is committed before this one runs. |
| `plan/milestone-no-gate` | warning | A milestone has no non-blank gate. |
| `plan/gate-stops-early` | warning | A gate of a milestone that is not deferred is a suite the runner module recognises as stopping at its first failure as written, such as `cargo test` without `--no-fail-fast`, so it hides every later failure behind that one. `detail` names the argument that makes it run to the end. `ids` names the milestone's rows. |
| `plan/gate-unrecognised` | warning | A non-blank gate of a milestone that is not deferred is no test runner or tool the runner module recognises, and no `[[gate]]` entry of the working tree's [`.claude/gates.toml`](gates-config.md) names it. A gate listed in `external_gates` is not reported. Declare a wrapped command, or a tool the module does not know, in that file. A malformed config reads as empty, and `detail` names why. `ids` names the milestone's rows. |
| `plan/gate-no-files-form` | warning | A gate of a milestone that is not deferred is one the runner module, or its `[[gate]]` entry's `tier`, tiers `cheap` (a format, lint or type-check tool), and no `[[gate]]` entry of the working tree's [`.claude/gates.toml`](gates-config.md) gives it a `files` form, so [`plan task-check`](plan-task-check.md) cannot run it over a task's files and a worker's slip waits for the gate. Declare its `files` form, with `paths`, in that file. A malformed config reads as empty, and `detail` names why. `ids` names the milestone's rows. |
| `plan/proof-unreadable` | warning | An `accept` entry with `run_by = "covered"`, in a milestone that is not deferred, whose `covered_by` is a suite gate of that milestone and whose `check` is not that gate's own command, is one the runner module cannot read as a selection of the gate's tests, so the gate trusts it unproved. A check holding a shell operator never reads. Add a `[[gate]]` entry for its runner to `.claude/gates.toml`, or make the check gate-owned. `ids` names the row. |
| `plan/base-link-tracked` | warning | A `base_links` path of a milestone that is not deferred has files `git ls-files` shows tracked under it, so a base tree's checkout already holds it and the link can never be made; store it in `base_overlays` instead. Outside a git work tree nothing is reported. `ids` names the milestone's rows. |
| `plan/ui-accept-structural` | warning | A pending row, in a milestone that declares `ui_states` and is not deferred, has no `look` entry and every `accept` entry is `writes_build = false`, so its behaviour is accepted on reads alone. A row whose files match none of the capture config's `paths` is exempt when the project declares `paths`. |
| `plan/ui-milestone-no-states` | warning | A milestone that is not deferred and declares neither `ui_states` nor surfaces holds rows whose `files` match a `paths` glob of the project's `.claude/ui-capture.toml`, a folder entry that could hold a matching path counting too; `ids` names those rows. A config that cannot be read or parsed is one finding naming no row. |
| `plan/surface-unknown` | error | A row's spec key `surface` names a surface its milestone does not hold. `ids` names the row. |
| `plan/surface-unbuilt` | error | A [surface](plan-surface.md#a-surface) of a milestone that is not deferred is built by no row, or by more than one. A row builds it by naming it in its spec key `surface`; one whose add reason opens `look <milestone> round <n>: `, minted for a change the user asked for at the finished look, is not counted. `ids` names the rows that build it, or the milestone's rows when none does. |
| `plan/surface-no-states` | error | A surface has no `states`, so nothing of it is captured or judged. |
| `plan/surface-must-have-unconfirmed` | error | A surface holds a must-have with `by = "user"`, and no decision of class `look` with a provenance of `user-stated` or `user-confirmed` names the row that builds it, by id, in its `binds`. Not raised while no row builds the surface. `ids` names that row. |
| `plan/surface-many-must-haves` | warning | A surface holds more than five must-haves with `by = "user"`. |
| `plan/surface-part-no-why` | warning | An entry of a surface's `parts` has a blank `why`; one finding per surface naming the parts. |
| `plan/surface-passage-dead` | warning | An entry of a surface's `passages` opens no passage of the project's design documents, or several; one finding per surface. A milestone whose every row is committed is not checked. |
| `plan/design-home-missing` | warning | A milestone holds surfaces and the project has no `.claude/design.toml`; one finding per milestone. A declaration or document that cannot be read is one finding naming no row and the problem. A milestone whose every row is committed is not checked. |
| `plan/file-case-collision` | warning | A file a pending row creates has the same stem, the name without its last extension, as another file in its directory, on disk or planned by any row, spelled with different case. One stem under two extensions, or the same spelling twice, is no collision. |
| `plan/spec-git-index` | warning | A row's action, detail, means or accept checks hold `git rm`, `git add`, `git mv`, `git stage`, `git commit` or `git restore --staged`, which a worker never runs; the orchestrator stages and commits. A git read (`status`, `diff`, `show`, `log`) is never reported. `ids` names the row. |
| `plan/generated-output-unheld` | warning | A pending row of a milestone that is not deferred holds an input of a generator declared in [`.claude/generated.toml`](generated.md) but not every output of it. `ids` names the row. A malformed config is one finding naming no row. |
| `plan/milestone-order-unqualified` | warning | One finding per milestone after the first that does not depend, through `needs`, `coupling` or `after` at any distance, on an earlier milestone, so `/implement` may run it first. `detail` names the earlier milestones. `plan milestone update --id <later> --after <earlier>` where the earlier one must go first. |
| `plan/file-only-chain` | info | Before the first approval only: one finding per milestone holding a `needs` link whose two rows share a file but no contract names both and no premise of the later row is at `after:<earlier>`. `ids` names the linked rows; `detail` lists each link with its shared files, and the milestone's longest `needs` chain against its row count. Splitting the file lets the rows run together. |
| `plan/milestone-width` | info | Before the first approval only: one finding per milestone, after the first and not deferred, holding rows whose direct `needs` all sit in a milestone earlier than the one just before it, or that have no `needs`. `ids` names the rows; `detail` gives the earliest milestone each could join, the one after its latest need or the first when it has none, skipping any deferred milestone, and how many of the milestone's rows wait. Moving the rows earlier, or merging the milestones, lets them run sooner. |
