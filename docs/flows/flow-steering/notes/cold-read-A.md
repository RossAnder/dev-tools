Verdict: not as written; 13 points stop or fork a worker, 4 of them because the code a task must change lies outside its file list (tasks 4, 15 and 16), and 1 premise is false.

```toml sources
read_at = "b9b4ef9fde8f5deb500336fa1b63a0d0d4df05ee"
dirty = [".claude/flows/flow-steering/tasks.toml", "docs/flows/flow-steering/design/backlog.md", "docs/flows/flow-steering/design/checkpoint.md"]

[[source]]
path = ".claude/flows/flow-steering/tasks.toml"
claim = "The task details, outcomes and file lists quoted here, read through the worker view"

[[source]]
path = "docs/flows/flow-steering/design/backlog.md"
claim = "The row, conversion, directions and window sections quoted here, read through the worker view"

[[source]]
path = "docs/flows/flow-steering/design/checkpoint.md"
claim = "The checkpoint table and the drop refusals quoted here, read through the worker view"

[[source]]
path = "tomlctl/src/backlog/dispatch.rs"
line = 84
claim = "The Check arm names similarity_strong and similarity_related and passes both on"

[[source]]
path = "tomlctl/tests/backlog_read.rs"
line = 274
claim = "An existing test asserts the likely-duplicate verdict"

[[source]]
path = "tomlctl/src/lib.rs"
line = 61
claim = "The backlog exports hold no kind list"

[[source]]
path = "glimpse/src/actions.rs"
line = 45
claim = "Moves are offered by ledger kind and status, and the menu labels each by its target status"

[[source]]
path = "glimpse/src/nav.rs"
line = 415
claim = "Revealing a hidden row lists the closed classes by name"

[[source]]
path = "glimpse/src/view/legend.rs"
line = 237
claim = "The legend lists the four status classes by hand"

[[source]]
path = "glimpse/src/view/items.rs"
line = 545
claim = "Promoted rows already use the pause glyph and the class name parked"

[[source]]
path = "glimpse/src/theme.rs"
line = 399
claim = "item_status has a style for parked, done, declined and live only"

[[source]]
path = "glimpse/src/config.rs"
line = 256
claim = "ItemColumn::ALL is the column vocabulary"

[[source]]
path = "glimpse/src/config.rs"
line = 393
claim = "The default item columns are ItemColumn::ALL"

[[source]]
path = "tomlctl/src/inputs.rs"
line = 671
claim = "capture_kind is held to the backlog kind vocabulary"

[[source]]
path = "tomlctl/tests/output_options.rs"
line = 1797
claim = "The shared fixture adds a capture whose capture_kind is flaky-test"

[[source]]
path = "tomlctl/src/cli/types/backlog.rs"
line = 52
claim = "backlog add has a --context flag and none for the new fields"

[[source]]
path = "tomlctl/src/backlog/schema.rs"
line = 241
claim = "clear_for_transition drops the promotion claim when the target is open"

[[source]]
path = "tomlctl/src/review/query.rs"
line = 574
claim = "An advisory with a risk or probe angle projects to a question today"

[[source]]
path = "tomlctl/src/tasks/milestones.rs"
line = 213
claim = "The own state of a milestone, with parked, deferred and started rows handled apart"

[[source]]
path = "tomlctl/src/plan/store.rs"
line = 377
claim = "Unanswered surfaced decisions are one kind of open question"

[[source]]
path = "tomlctl/src/inputs.rs"
line = 99
claim = "An input record, a question included, may name a flow"

[[source]]
path = "glimpse/src/model/plan.rs"
line = 96
claim = "elaboration is a free string in glimpse"

[[source]]
path = "glimpse/src/view/plan_details.rs"
line = 334
claim = "glimpse prints elaboration as stored"
```

## Unactionable

### Files the task needs and may not touch

Every task carries "Touch no file outside this task's files", so each of these stops the worker.

1. **Task 4, `tomlctl/src/backlog/dispatch.rs` is missing.** "Retire --similarity-strong and --similarity-related" removes two fields from `BacklogOp::Check`. `dispatch.rs:84-85` destructures both by name, with no rest pattern, and `:93-94` passes them to `check::dispatch`. The crate does not compile until that file changes. Missing: the file in task 4's list.
2. **Task 4, `tomlctl/tests/backlog_read.rs` is missing.** `backlog_read.rs:274` asserts the verdict `likely-duplicate`, and `:280` the reason `trigram`. The test after it, `check_reports_related_by_area_for_an_unrelated_summary`, asserts the area rung that the task removes. The milestone's full suite would fail on tests the worker may not edit. Missing: the file in task 4's list.
3. **Task 16, no way to read the kind list.** "The capture form reads the kind list from tomlctl, leaving out unsorted." `tomlctl/src/lib.rs:61-65` exports `BACKLOG_MANAGED_FIELDS` and `BACKLOG_TIERS`, no kind list, and `backlog` is a private module. `lib.rs` is not in task 16's files. Task 17 adds the export "if an earlier task has not", but it runs after task 16. Task 6 holds `lib.rs` and is not asked for the export. Missing: one earlier task that is told to export the list.
4. **Task 15, `glimpse/src/nav.rs` and `glimpse/src/view/legend.rs` are missing.** "Parked rows hide with the closed ones and have their own class" adds a `StatusClass`. `nav.rs:415` decides whether to show closed rows by matching `Done | Declined`, so a jump to a hidden parked item would not turn them on. `legend.rs:237-240` lists the classes by hand, so the new one would have no legend entry. Both compile unchanged, so nothing would report the gap.

### Open look choices

5. **Task 15, how a parked row looks.** The task gives parked rows "their own class" with no glyph or colour. The obvious ones are taken: promoted rows draw the pause glyph and use the class name `parked` (`items.rs:548`, `:559`), which selects the `item_parked` theme token (`theme.rs:401`). The worker must pick a glyph, and either share or rename that token; `theme.rs` is not in the list. D14 says only that panels, forms and layout stay as they are.
6. **Task 15, whether the need column shows by default.** The sentence is "a need column and need as a grouping and a sort, off by default except where kind shows now". `config.rs:393` defaults the columns to `ItemColumn::ALL`, so kind shows by default and the sentence can be read either way. Adding the column to `ALL`, which the parser needs, also turns it on. Missing: the default column list, and the place of `need` in it.
7. **Task 16, what the menu calls the new moves.** The menu is headed "move to" and lists target statuses, `dismissed` and `resolved` (`actions.rs:145-147`). Taking an open item leaves it `open`, so it has no target status to show. The accept entry says "take, park, dismiss and resolve", which are verbs. The worker must choose the labels, and whether the existing two change with them.

### Behaviour the plan does not settle

8. **Task 2, an old kind in a new capture record.** "A capture hint in the inputs store takes the new kinds, and a stored record holding an old one never blocks a write to that store." It does not say whether `inputs add` with `capture_kind = "bug"` is refused, mapped or stored. The design's window section names only `add`, `add-many` and `edit`. `inputs.rs:671` refuses anything outside the vocabulary. If that stays, the shared fixture in `output_options.rs:1797`, which adds `flaky-test` and is not in task 2's files, fails. glimpse's capture form also sends old names until task 16. The same gap covers `backlog list --kind bug` after conversion: the row says `defect`, so the filter would find nothing.
9. **Tasks 2 and 3, `backlog add` gets no flags for the new fields.** The design says each old flag is taken "as its new spelling", but `add` has `--context` (`cli/types/backlog.rs:52`) and no task gives it `--problem`, `--proposal`, `--value`, `--settled-by`, `--need` or `--waits-on`. Task 3 adds flags to `edit` alone, and task 2 lacks `cli/types/backlog.rs` and `backlog/dispatch.rs`. If only `--json` and `add-many` are meant to carry them, the plan should say so, because D9 later removes `--context` from `add`.
10. **Task 6, which statuses take and park start from.** The design says `--take` "leaves the item open" and both "work on any kind". The only tested start is parked. Nothing says what happens on a promoted, dismissed or resolved row. `clear_for_transition` drops the promotion claim when the target is open (`schema.rs:241-256`), so taking a promoted item would silently unlink it from its flow. Missing: the allowed start statuses, or "any, as the other transitions do".
11. **Task 8, advisories that are questions today.** "The kind is direction for an advisory." `query.rs:575` maps an advisory whose angle is `risk` or `probe` to `question`, and `question` stays a kind in the new vocabulary. The worker must decide whether the sentence drops that rule or overlooked it.
12. **Task 12, rows that are neither pending nor started, and where the reason goes.** The verb "removes the milestone's pending rows" and is refused when a row "has been started or is done". A row may also be `failed`, `parked` or `deferred`, and `tasks/milestones.rs:213-250` treats those apart from started. Neither removing nor refusing is stated for them. The task also says the reason stays readable on the kept row without naming the key: `defer_reason` exists and may already hold why the milestone was deferred.
13. **Task 14, "the questions still unanswered".** Two stores hold questions. `plan/store.rs:377` finds surfaced decisions still unanswered, and the inputs store holds `question` records that may name a flow (`inputs.rs:99`). The table's `raised` row does not say which, or both. A backlog item of kind `question` is a third reading.

Tasks 1, 5, 7, 9, 10, 11, 13 and 17 can be carried out as written. Every task cites `design/direction.md#milestone-a`, and none reads as a generic standalone piece of work.

## False premises

1. **Task 12: "Make glimpse's milestone model accept the new state without a warning or an unknown label."** The model already accepts it. `glimpse/src/model/plan.rs:96` holds `elaboration` as a plain `String`, and `glimpse/src/view/plan_details.rs:334` prints it as stored. No warning or unknown label exists for a milestone there, so `glimpse/src/model/plan.rs` has nothing to change. If a visible change was meant, such as leaving a dropped milestone out of a list, the task does not say it.

## Check commands

Base premises, each run on the present tree:

| Task | Command | Result |
|---|---|---|
| 1 | `grep -q 'BACKLOG_FINGERPRINT_FIELDS' tomlctl/src/backlog/ids.rs` | exit 0, holds |
| 2 | `grep -q 'pub(crate) fn read_store' tomlctl/src/backlog/schema.rs` | exit 0, holds |
| 3 | `grep -q 'feeds the item' tomlctl/src/backlog/edit.rs` | exit 0, holds |
| 4 | `grep -q 'SHARED_STRUCTURE_MIN' tomlctl/src/backlog/check.rs` | exit 0, holds |
| 8 | `grep -q 'Adoption cost' tomlctl/src/review/query.rs` | exit 0, holds |
| 9 | `grep -q '"kind", "area", "summary", "why"' tomlctl/src/plan/run_note.rs` | exit 0, holds |
| 10 | `! grep -q 'serves' tomlctl/src/tasks/schema.rs` | exit 0, holds |
| 12 | `! grep -q 'Drop(' tomlctl/src/cli/types/plan.rs` | exit 0, holds |
| 13 | `grep -q 'out\["stamps"\]' tomlctl/src/review/runs.rs` | exit 0, holds |
| 16 | `grep -q 'const BACKLOG_KINDS' glimpse/src/actions.rs` | exit 0, holds |
| 17 | `grep -q '^version = "0.31.0"' tomlctl/Cargo.toml` | exit 0, holds |

Task 17's accept check, `test $(grep -cE '"(backlog_rows|...|plan_checkpoint)"' tomlctl/src/cli/types/mod.rs) -eq 8`, exits 1 and prints nothing. That is the expected failure before the change. It counts matching lines, so two feature names on one line would fail it; the list holds one name per line today.

The other accept checks are `cargo nextest run` filters marked for the gate. They were not run, since each builds a crate. None of the ten test names searched for exists yet, as expected for new tests.

## Coverage

Tasks read: 1 to 17, each through the worker view and its file list. Every file a task lists as `edit` exists, apart from `fields.rs` and `convert.rs` in tasks 2 and 3, which task 1 creates. No file listed as new exists yet.

Files read in full or in the relevant part: the backlog `dispatch`, `schema`, `triage` and `relate` modules and CLI types, `ledgers.rs`, `lib.rs`, `capabilities.rs`, `inputs.rs`, `review/query.rs`, `tasks/milestones.rs`, the plan `close`, `milestone`, `stage`, `next` and `schema` modules, and glimpse's `actions`, `config`, `ledger`, `nav`, `theme`, `surface`, `model/plan`, and `view` items, legend, details and plan details. The remaining listed files were only searched.

Not checked: whether the suite passes between tasks, and whether other existing tests outside a task's list break. Only a full `cargo nextest run` after each task would settle that. No other note under `notes/` was read.
