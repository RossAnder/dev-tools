Verdict: Existing records can carry almost everything and no store version bump is needed: keep `ui_states`, `look` accept entries, `[[visual_accept]]` and `design/ui-<milestone>.md`, stop requiring controls (`tomlctl/src/plan/check.rs:1431`), and rewrite the prose, critic and Workflow; the only new shapes are a design-document pointer and a per-state verdict keyed on a capture digest.

```toml sources
read_at = "0f5da302a2a4502c2d8dc624ae134dfcbf22b042"
dirty = ["docs/flows/ui-design-path/brief.md"]

[[source]]
path = "docs/flows/ui-design-path/brief.md"
claim = "The success criteria S1 to S22 each new thing is mapped to"

[[source]]
path = "tomlctl/src/tasks/schema.rs"
line = 30
claim = "The task store reads exactly schema_version 8; any other version is refused and sent to the migration"

[[source]]
path = "tomlctl/src/tasks/schema.rs"
line = 301
claim = "A look accept entry needs states and an empty check"

[[source]]
path = "tomlctl/src/tasks/schema.rs"
line = 370
claim = "ui_states, ui_controls, ui_describe and ui on a milestone"

[[source]]
path = "tomlctl/src/plan/schema.rs"
line = 22
claim = "The plan store stamps the lowest version that covers its shapes, and drops unknown keys on write"

[[source]]
path = "tomlctl/src/plan/schema.rs"
line = 147
claim = "Decision classes, look among them"

[[source]]
path = "tomlctl/src/plan/schema.rs"
line = 663
claim = "VisualAccept: states, looks, defects, why, backlog"

[[source]]
path = "tomlctl/src/plan/check.rs"
line = 1428
claim = "ui_findings: the controls, look and structural classes"

[[source]]
path = "tomlctl/src/plan/next.rs"
line = 264
claim = "How plan next reads a waiver, a visual fix round and a visual pass"

[[source]]
path = "tomlctl/src/plan/run_visual.rs"
line = 24
claim = "The acceptance payload and its state and look checks"

[[source]]
path = "tomlctl/src/plan/emit.rs"
line = 487
claim = "The visual object plan emit gate-list prints"

[[source]]
path = "tomlctl/src/plan/checkpoint.rs"
line = 293
claim = "visual_fix_rounds counts rounds from the reason prefix of minted rows"

[[source]]
path = "tomlctl/src/plan/stage.rs"
line = 37
claim = "checkpoint:<id> runs, the precedent for recording a user stop as a run"

[[source]]
path = "tomlctl/src/plan/records.rs"
line = 782
claim = "plan run start takes the step as free text"

[[source]]
path = "tomlctl/src/ui_capture.rs"
line = 17
claim = "The one Rust reader of .claude/ui-capture.toml reads only paths"

[[source]]
path = "claude/agents/ui-inspector.md"
line = 54
claim = "Pass 4 makes a departure from the chosen picture a defect; lines 19 to 23 bar the capture config"

[[source]]
path = "claude/workflows/implement-visual.js"
claim = "The Workflow's args, control spreading and prompt"

[[source]]
path = "claude/skills/implement-engine/references/visual.md"
line = 33
claim = "The round cap, disagreements, fix tasks and acceptance"

[[source]]
path = "claude/skills/plan-engine/references/ui-layout.md"
line = 25
claim = "HTML mocks, the Artifact page, the pick, the design file and the controls"

[[source]]
path = "claude/skills/ui-capture/SKILL.md"
line = 80
claim = "The Controls section of the capture contract"

[[source]]
path = "claude/skills/review-lenses/checks/ui-capture.md"
line = 22
claim = "A config with no command string resolves to no capture"

[[source]]
path = "claude/skills/plan-engine/references/open-and-challenge.md"
line = 93
claim = "The capture question is asked only when the config file is absent"

[[source]]
path = "tomlctl/src/cli/dispatch/tests/finding_classes.rs"
line = 1
claim = "Finding classes and their documented tables must match"
```

## Answer

1. **Surface brief:** the existing `docs/flows/<slug>/design/ui-<milestone>.md`, one section per surface, cited in `spec.design`. Same path and wiring, new content.
2. **Must-have:** the existing `run_by = "look"` accept entry, on the row that owns the surface. The user's yes is the existing `look` decision that binds that row. Drafter's additions never become look entries.
3. **Design document:** new. One optional `design` key in `.claude/ui-capture.toml` points at it; the grade and its exceptions live only in the document.
4. **Critic's verdict:** the note, plus the existing `visual:<id>` run's outcome. New: a fenced block in the note, per state, with the capture's digest, so an unchanged capture keeps its verdict (S10).
5. **Finished look:** a `[[run]]` with step `look:<id>`, as `checkpoint:<id>` does today. `[[visual_accept]]` stays for "still blocked, the user takes it anyway".
6. **What the builder changed:** the existing `[[attempt]].deviations`. **A new pattern accepted:** a `look` decision binding the design document.
7. **Remove:** mocks, the Artifact page, planted controls as a requirement, the arrangement comparison, inspector disagreements, minted visual fix rounds.
8. **Stored flows:** stay readable if every old key is still read and written. Do not bump the task store past 8. Two unfinished flows in two private projects need a rule for old-shape milestones before this lands.

## Sites: tomlctl

| Site | Call | Why |
|---|---|---|
| `tasks/schema.rs:49` `RUN_BY_LOOK`, `:301` its shape rule | keep | One visible claim, judged on named states, never run: that is a must-have. Reword the comments |
| `tasks/schema.rs:371` `ui_states`, `:377` `ui_describe`, `:387` `ui` | keep | States, their descriptions and the UI call are still needed |
| `tasks/schema.rs:373` `ui_controls` | keep reading and writing, stop asking for it | Unknown keys are dropped at the next write, so deleting the field erases it from stored flows |
| `plan/check.rs:1437` `plan/ui-controls-missing` (error) | remove | It would refuse every new plan once projects plant nothing (S17) |
| `plan/check.rs:1463`, `:1491` `look-without-states`, `look-state-unknown` | keep | Still true of must-haves. The control wording can stay for old stores |
| `plan/check.rs:1276`, `:1538`, `:1571` `ui-capture-missing`, `ui-milestone-no-states` | keep | They catch a UI milestone with nothing to capture |
| `plan/check.rs:1306`, `:1339` `ui-describe-unknown`, `ui-describe-missing` | change | Keep the classes, drop "or control" and the all-or-nothing reason, which existed to hide controls |
| `plan/check.rs:1515` `ui-accept-structural` | change | Point it at the must-have. A surface row with none is the case to report |
| new warning: a pending row's look entry with no `user-stated` or `user-confirmed` `look` decision binding the row | add | Checks S2 from records that exist. A warning, so old plans still approve |
| `cli/types/plan.rs:734`, `:900` `--ui-control`; `plan/milestone.rs:511` | change | Hide or deprecate the flag. `--clear-ui` must still clear stored controls |
| `plan/emit.rs:487` `visual_object`; `plan/gate/list.rs:397` | change | Keep `states`, `looks`, `describe`, and `controls` for old milestones. Add the design document's path |
| `plan/next.rs:264`, `:335`, `:417`, `:429` | change | Encodes gate, then visual pass, then commit, and re-capture after minted rows. The critic now runs before the gate and the finished look after it |
| `plan/checkpoint.rs:293` `visual_fix_rounds` | change | Counts rows whose reason opens `visual <id> round `; with revisions made in the builder's context it reads 0 |
| `plan/run_visual.rs`, `plan/schema.rs:663` `VisualAccept` | keep | Already holds states, must-haves and defects waived, with a backlog item. Reword from "failed round" to "accepted at the finished look" |
| `plan/schema.rs:147` `DecisionClass::Look` | keep | Carries the direction pick and an accepted new pattern |
| `plan/view.rs:973` `Run by: look` | change | A builder has to see that the entry is a must-have it checks on its own capture |
| `ui_capture.rs:17` | change | Add a reader for `design`; it reads only `paths` today and ignores other keys |
| `cli/types/mod.rs:196`, `:204`, `:300` capabilities | keep, add one | Preflight requires `plan_run_visual`, `ui_look` and `ui_describe` by name; add one name for the new shapes |
| `plan/holders.rs:75`, `review/survey.rs:960`, `review/catalogue.rs:143` | keep | They use the config's path and `paths` only |

## Sites: skills, agents, Workflows

| Site | Call | Why |
|---|---|---|
| `plan-engine/references/ui-layout.md` sections 2 and 3 | change | Directions built in the real interface replace HTML mocks; the Artifact page (`:35`) goes, against a standing user rule |
| same, section 4 | change | The decision records the pick only. The design file becomes the surface brief: job, states, must-haves, drafter's notes, and reuse, extend or new per part |
| same, section 5 | change | States stay; Controls (`:83`) goes; look entries become must-haves copied from what the user confirmed |
| `plan-engine/references/elaborate.md:153`, `:160`; `write-and-prove.md:116`, `:156`, `:242`, `:248`; `prove.md:15`; `plan-engine/SKILL.md:75` | change | Each restates the layout step, the look entry or a control |
| `plan-engine/references/open-and-challenge.md:93` | change | Asks about capture only when the file is absent, so a file holding just `design` would silence it. Test for `command` |
| `implement-engine/references/visual.md` | rewrite | Its cap of three passes, disagreements (`:181`), minted fix tasks (`:222`), ungated rounds and closing gate all serve the old loop. Keep the capture check, the evidence copies and the acceptance |
| `implement-engine/SKILL.md:20`, `:29`, `:30`, `:64`, `:68`, `:76`, `:94`; `gate.md`; `drain.md:181`; `finish.md:25`, `:148`; `finish-reentry.md:89`; `reentry.md:29`; `report.md:110`; `checkpoint.md:22`; `run-milestone.md:53`; `requests.md:53` | change | They route to the visual pass or report it; the order and the lines change. `requests.md` needs no edit unless the config list grows |
| `agents/ui-inspector.md` | rewrite or replace | Pass 4 (`:54`) and "any defect is a fail" (`:60`) contradict S1 and S5; its Controls section goes; it needs the design document |
| `agents/plan-worker-deep.md:105`, `plan-worker-lite.md:105` | change | Only a minted visual fix task may capture; S7 needs every surface builder to |
| `agents/plan-cold-reader.md:27` | change | An open layout choice is reported as unactionable, yet freedom outside the must-haves is now the point. Report a missing brief or must-have instead |
| `agents/plan-cold-reader.md:28` | keep | A visible behaviour with nothing to show it is still a gap |
| `workflows/implement-visual.js` | rewrite | Drop control spreading and hiding; take the design document and the previous round's verdicts |
| `ui-capture/SKILL.md:26`, `:80`, `references/defects.md:13`, `:117` | change | `controls` becomes legacy, the plant guidance moves to the harness fixtures, the mock comparison goes. Add the `design` key |
| `ui-capture/scripts/render.sh` | keep | Still renders fixtures; only its "design mock" use goes |
| `review-lenses/checks/ui-capture.md`, `lenses/ui-visual.md:33` | keep | They must keep skipping declared controls while any project lists them |
| `flow-preflight/SKILL.md:46`, `:64` | change | Names `ui-inspector`, states and controls, and the capability lists |
| `tomlctl/references/`: `plan.md:541` to `:579`, `plan-milestone.md`, `plan-run.md:249`, `plan-store.md:379`, `plan-next.md:54`, `plan-engine.md:209`, `tasks-store.md:98`, `:123`, `tasks-write.md:94`, `agents.md:256`, `capabilities.md:63` | change | Reference text for the verbs and classes above |
| `flow-contract-task-store/SKILL.md`, `glimpse/src` | keep | Neither names a UI record; glimpse's `visual_*` hits are text-input scrolling |

## Gates that pin this text

- `tomlctl/src/cli/dispatch/tests/finding_classes.rs`: a class added or removed must change its row in `plan.md` in the same task.
- `tomlctl/tests/`: `plan_check.rs:1679` to `:1828` and `:2368`, `plan_milestone.rs:1077` to `:1218`, `plan_emit.rs:1171` and `:1446`, `plan_next.rs:692` to `:760`, `plan_run_records.rs:2542` to `:2748`, `plan_checkpoint.rs:180`, `output_options.rs:1203` and `:1663`, `tasks_spec_add.rs:264`.
- `claude/workflows/tests/visual.test.mjs` (18 tests; those on controls and hidden plants go) and `pi/tests/workflow-host.test.mjs:26`, which lists `implement-visual` by name.
- `scripts/shared-blocks.toml:128`, `:186`, `:206`, `:217`, `:226`, `:234`: a renamed agent or Workflow changes these too. A new agent needs `scripts/link-claude.sh`.

## Findings

- **Library/API or file**: `tomlctl/src/tasks/schema.rs:30`, `SCHEMA_VERSION`
- **Source**: `tasks/schema.rs:735` to `:746`; `git show 5f16c9ea e903f511 -- tomlctl/src/tasks/schema.rs`
- **Evidence-grade**: high
- **Finding**: Add any new task-store key as optional within version 8; a bump makes every stored flow in every project refuse to load until migrated.
- **Details**: The reader accepts version 8 only. `ui_describe` was added after version 8 with no change to the constant, written only when set. The cost is that an older binary drops such a key at its next write, which the capability check in preflight covers.
- **Counter**: A new shape that old binaries must refuse rather than drop would justify the bump; none proposed here is one.
- **Impact on plan / report**: No migration task.

- **Library/API or file**: `tomlctl/src/plan/check.rs:1431`, `ui_findings`
- **Source**: `check.rs:1431` to `:1444`; `tasks/schema.rs:373`, `:1507`
- **Evidence-grade**: high
- **Finding**: Dropping the control requirement and dropping the control field are different changes; do the first only.
- **Details**: `plan/ui-controls-missing` is an error, so it blocks approval of any plan with states and no control. The field itself must stay read and written, or the next write to an old store deletes the list.
- **Counter**: If losing the control lists of finished flows is acceptable, the field can go too.
- **Instances**: `ui_controls` in `tasks/schema.rs`, `plan/check.rs`, `plan/emit.rs`, `plan/milestone.rs`, `plan/run_visual.rs`, and tests `plan_check.rs`, `plan_emit.rs`, `plan_milestone.rs`, `plan_run_records.rs`; sweep `ui_controls`; complete for tomlctl.
- **Impact on plan / report**: The error must go in the same milestone that lets projects stop planting, or earlier.

- **Library/API or file**: stored flows, read across the sibling repositories on this machine
- **Source**: a read-only parse of each `tasks.toml`, `plan.toml` and `context.toml`, 2026-12-23
- **Evidence-grade**: high
- **Finding**: needs-plan: two unfinished flows hold old-shape UI milestones, so the new engine needs a stated rule for them.
- **Details**: Seven flows hold UI records: one here and six in three private projects, with nine `[[visual_accept]]` rows in total. Five are complete. In the sixth, one milestone with 15 states and 3 controls has its implement run open now. In the seventh, one milestone with 15 states and 2 controls is approved but not started, and three more are deferred, so elaboration will give them the new shape. Every task store is at version 8. Suggested rule: a milestone with `ui_controls` is old-shape; its look entries are read as must-haves, its controls are captured by nobody and judged by nobody, and its old design file is read as a brief whose picture is only a direction.
- **Counter**: If both flows finish before this lands, the rule is needed only for re-entry.
- **Impact on plan / report**: Either wait for the running milestone to commit, or land the rule in the same commit as the new engine text.

- **Library/API or file**: `claude/skills/implement-engine/references/visual.md` and `claude/workflows/implement-visual.js`
- **Source**: the root `CLAUDE.md`, "Developer setup"
- **Evidence-grade**: medium
- **Finding**: Editing these in place can split a session already running in another project between the old and the new path.
- **Details**: An agent or `SKILL.md` body reaches only the next session, while references read on demand are live through the links. A running engine would keep the old `SKILL.md` and `ui-inspector` and read the new `visual.md`. A new reference file and new Workflow and agent names, with the old ones removed in a later milestone, avoid it.
- **Counter**: No other session is mid-milestone when the change lands.
- **Impact on plan / report**: Decides whether to rename or edit in place.

- **Library/API or file**: `tomlctl/src/plan/next.rs:264`, `:417`
- **Source**: `next.rs:264` to `:280`, `:324` to `:337`; `stage.rs:95`; `records.rs:782`
- **Evidence-grade**: high
- **Finding**: The finished look fits a `look:<id>` run with no schema change, but `plan next` has to learn the step and the new order.
- **Details**: `plan run start` takes any step text, and only `ok` counts as a pass. Without the new rule, `plan next` prints `commit` once the gate and the visual run pass, and the stop is skipped on re-entry. Finished milestones are not affected, since `plan next` picks only unfinished or unstamped ones (`next.rs:78` to `:91`).
- **Counter**: If the finished look is recorded only as a decision, `plan next` would have to match decision text instead.
- **Impact on plan / report**: One task on `next.rs`, `plan_next.rs` and `plan-next.md` together.

- **Library/API or file**: `.claude/ui-capture.toml`, read by `tomlctl/src/ui_capture.rs:17`
- **Source**: `ui_capture.rs:17` to `:45`; `review-lenses/checks/ui-capture.md:22`; `open-and-challenge.md:93`; `ui-inspector.md:19`
- **Evidence-grade**: high
- **Finding**: The capture config can hold the design document's pointer, with two readers to fix.
- **Details**: tomlctl ignores its other keys, and the review check treats a file with no `command` as no capture, so a design-only file is safe there. Open's capture question tests for the file, not the `command`. The inspector's guard bars reading this file, so the critic must be given the document's path as an argument, or lose the bar along with the controls.
- **Counter**: If a design document should exist for projects with no interface to capture, a separate config file reads better.
- **Impact on plan / report**: The planner picks: this key, or a new declared config that also joins `DECLARED_CONFIGS` (`plan/holders.rs:75`).

- **Library/API or file**: `claude/skills/implement-engine/references/visual.md:181`, inspector disagreement
- **Source**: `visual.md:181` to `:220`; `plan/schema.rs:663`
- **Evidence-grade**: medium
- **Finding**: No stored record holds a state's verdict beside what was captured, so S10 needs one new shape; a block in the critic's note is enough.
- **Details**: Today the engine re-derives "unchanged" by comparing copied captures by hand and then asks the user. `[[visual_accept]]` holds only waived states. `plan next` needs only the run's outcome, so state, digest, verdict and what blocks can stay in the note and be passed to the next round. The run note's fenced block is the precedent.
- **Counter**: If a later step must query verdicts across rounds or flows, they belong in `plan.toml` under a new version stamp.
- **Impact on plan / report**: Settle this with the `builder-loop` lens, since where the critic runs decides who writes the block.

- **Library/API or file**: `claude/skills/implement-engine/references/run-milestone.md:53`
- **Source**: `run-milestone.md:53`; `drain.md:90`
- **Evidence-grade**: medium
- **Finding**: Writing an accepted new pattern into the design document in the landing commit (S16) needs that document in some row's `files`.
- **Details**: An uncommitted path in no row's `files` is reported as out of lane. The surface's row can name the document, or the engine can exempt the declared path as it exempts the capture directory.
- **Counter**: I did not trace `plan emit commit-paths` for a file the orchestrator edits after the drain.
- **Impact on plan / report**: One line in the surface row's template, or one exemption.

Coverage: read in full: `run_visual.rs` (non-test part), `ui_capture.rs`, `ui-inspector.md`, `implement-visual.js`, `ui-layout.md`. Read in part: `visual.md` (sections 1 to 7, fix tasks, closing gate; not the acceptance, tree-check and re-entry sections in full), `tasks/schema.rs`, `plan/schema.rs`, `plan/check.rs`, `plan/next.rs`, `plan/checkpoint.rs`, `plan/stage.rs`, `ui-capture/SKILL.md`, the worker and cold-reader agents, `visual.test.mjs`. Other sites come from searches for `ui_states`, `ui_controls`, `ui_describe`, `visual_accept`, `run_by` with `look`, `mock`, `visual`, `inspector` and `ui-capture` over `tomlctl`, `glimpse`, `claude`, `pi` and `scripts`; line numbers for those are from the search output. Ruled out: test mocks in `test-author`, `test-bootstrap` and the showcase skill; `two-control-probe`, which is about probe commands; the review replay fixture. No build or test was run. Nothing outside the repositories on this machine was searched.
