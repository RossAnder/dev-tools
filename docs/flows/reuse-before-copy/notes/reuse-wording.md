Verdict: No parser, check or existing test breaks when a `precedent` entry opens with `call`, `extend` or `follow`; the one functional reader that does is glimpse, which uses the whole entry as a file path (`glimpse/src/view/task_spec.rs:67`), and `owner` never reaches the fix task `review schedule` mints (`tomlctl/src/review/schedule.rs:1238`)

```toml sources
read_at = "c22b7f47b59019b67466149b1f442633452c02d8"
dirty = []

[[source]]
path = "glimpse/src/view/task_spec.rs"
line = 67
claim = "each precedent entry becomes a Source link whose path is the whole entry"

[[source]]
path = "glimpse/src/source/doc.rs"
line = 127
claim = "a Source link is read as a repository path"

[[source]]
path = "tomlctl/src/plan/check.rs"
line = 875
claim = "the only check on precedent tests that one entry is non-blank, and is scoped to plans being authored"

[[source]]
path = "tomlctl/tests/plan_check.rs"
line = 1075
claim = "a bare path and a `none found` entry must leave the plan clean"

[[source]]
path = "tomlctl/src/tasks/schema.rs"
line = 227
claim = "precedent is a list of plain strings"

[[source]]
path = "tomlctl/src/tasks/add.rs"
line = 1107
claim = "a unit test writes a free-text precedent and expects it stored as given"

[[source]]
path = "tomlctl/src/tasks/update.rs"
line = 1425
claim = "precedent is one of the spec fields the review digest and entry edits cover"

[[source]]
path = "tomlctl/src/plan/view.rs"
line = 1027
claim = "the worker view prints each entry in a code span"

[[source]]
path = "tomlctl/src/plan/claims.rs"
line = 45
claim = "owns_folded is the existing test for whether a files entry holds a path"

[[source]]
path = "tomlctl/src/review/fields.rs"
line = 1427
claim = "instance_path already strips a trailing position from a path"

[[source]]
path = "tomlctl/src/review/fields.rs"
line = 639
claim = "field rules for fix, fix_files, owner and owner_concern"

[[source]]
path = "tomlctl/src/review/schedule.rs"
line = 564
claim = "a minted row's files come from file, target_file, instances and fix_files, never owner"

[[source]]
path = "tomlctl/src/review/schedule.rs"
line = 1125
claim = "each fix row gets the constraint to change no behaviour the finding does not name"

[[source]]
path = "tomlctl/src/review/reconcile.rs"
line = 138
claim = "the one functional reader of a finding's owner"

[[source]]
path = "tomlctl/tests/review_schedule.rs"
line = 1293
claim = "the two base constraints are asserted word for word"

[[source]]
path = "tomlctl/src/plan/request.rs"
line = 205
claim = "the mechanical request rulings never read a path item's why"

[[source]]
path = "claude/agents/plan-worker-lite.md"
line = 82
claim = "a request is for a path the work needs to edit, never one it only reads"

[[source]]
path = "claude/skills/implement-engine/references/requests.md"
line = 41
claim = "a path is granted when the task needs it to reach its outcome"

[[source]]
path = "claude/skills/plan-engine/references/write-and-prove.md"
line = 245
claim = "the rule that defines precedent as code the task extends or follows"

[[source]]
path = "claude/skills/tomlctl/references/plan.md"
line = 553
claim = "the class row for plan/spec-no-precedent"

[[source]]
path = "tomlctl/src/cli/dispatch/tests/finding_classes.rs"
line = 23
claim = "plan finding classes are compared with the table in plan.md"

[[source]]
path = "tomlctl/src/cli/dispatch/tests/skills.rs"
line = 193
claim = "a skill reference may hold at most 600 lines"

[[source]]
path = "scripts/shared-blocks.toml"
line = 62
claim = "the worker procedure is a parity block carried by both worker bodies"
```

## Answer

- **`precedent` is free text everywhere in tomlctl.** The verb can be a wording convention in the entry; no schema, store or migration change is needed.
- **What breaks:** glimpse's link. `extend src/a.rs` would be opened as a file of that name. 107 of this repository's 242 stored entries already fail to be one path token (`path, symbol` and the like), so the fix also repairs those.
- **What becomes wrong but keeps running:** the texts and examples in record 2, which still say "extends or follows" or show a bare path.
- **The extend warning** needs a small entry parser, `claims::owns_folded` against the row's `files`, the scope of `no_precedent_findings`, a class row in `plan.md`, and tests. It should fire on `extend` alone, never on a missing verb.
- **Old plans:** none of the 242 entries, in 186 specs, opens with a verb, so the warning stays silent on all of them. Leave them unedited.
- **`owner` and `fix`:** `schedule` copies the fix text but neither `owner` nor a `precedent`. Filling `precedent` from `owner` must choose the verb by whether the row holds the owner's file, or it creates rows that contradict their own files.
- **Request rules:** `plan request` needs no code change. The bar is prose, in both worker bodies and `requests.md`.
- **Blocking wording:** "Change no behaviour the finding does not name" on every fix row, and "no behaviour changed" in the duplicate check, both forbid the improvement `extend` allows. The first is asserted by tests.

## Findings

- **Library/API or file**: `glimpse/src/view/task_spec.rs:67`, the precedent section
- **Source**: `glimpse/src/view/task_spec.rs:63-74`; `glimpse/src/source/doc.rs:127`; a count over `.claude/flows/*/tasks.toml`
- **Evidence-grade**: high
- **Finding**: glimpse passes the whole entry as a `Target::Source` path, so an entry that opens with a verb gives a link that cannot open.
- **Details**: Take the path out of the entry for the target and keep the full entry as the label and the drawn line. Existing entries with a symbol, line or remark after the path have the same fault today: 135 of 242 are a single path token. An entry with no path should get no link.
- **Counter**: A path extraction between `task_spec.rs` and `doc.rs::source` would refute this; `nav.rs:243` passes the path through unchanged.
- **Instances**: code `glimpse/src/view/task_spec.rs:63-74`; model `glimpse/src/model/plan.rs:26` (no change). Tests and fixture that hold bare paths and still pass: `glimpse/src/view/task_spec.rs:513-515`, `:588` and `:608`, `glimpse/tests/fixtures/snapshot.json:86` (`:137` and `:225` are empty). Sweep `precedent` over `glimpse`; complete.
- **Impact on plan / report**: one small glimpse task, with a case for a verb entry. glimpse needs a reinstall afterwards. If tomlctl gets the parser, export it, since glimpse links tomlctl as a library, rather than writing a second one.

- **Library/API or file**: `claude/skills/plan-engine/references/write-and-prove.md:245`, the rule that defines `precedent`
- **Source**: sweep `rg -i precedent` over `tomlctl`, `glimpse` and `claude`
- **Evidence-grade**: high
- **Finding**: these texts define or show the old form and need the new wording; the rest only name the key.
- **Details**: The definition belongs at `write-and-prove.md:245`, with the others pointing to it. Keep `none found: <search>` as a fourth accepted form, since `plan.md:553` and a test accept it. The worker bodies never mention `precedent` (step 2 at line 34 lists what the view holds and leaves it out), so nothing tells a worker what a verb licenses. The cold reader is not told to open a `call` entry either.
- **Counter**: A text that describes the entry without the word "precedent" would be missed by the sweep.
- **Instances**: complete for the word.
  - Change, `claude/skills/`: `plan-engine/references/write-and-prove.md:189`, `:216`, `:245`; `plan-engine/references/elaborate.md:211`; `plan-engine/references/prove.md:15`; `flow-contract-task-store/SKILL.md:44`; `tomlctl/references/plan.md:553`.
  - Add, `claude/agents/`: step 2 (`:34`) or step 7 (`:39`) of `plan-worker-lite.md` and `plan-worker-deep.md`; the "What counts" list of `plan-cold-reader.md`.
  - Name the key only, no change: `write-and-prove.md:114`, `elaborate.md:3` and `:188`, `plan-engine/references/cold-read.md:87`, `review-method/references/plan-records.md:41-42`, `tomlctl/references/tasks-write.md:94`, `tasks-store.md:76` and `:230`, `tasks.md:87`, `capabilities.md:69`, `flow-preflight/SKILL.md:66`, `tomlctl/README.md:306` and `:590`.
- **Impact on plan / report**: `write-and-prove.md`, `elaborate.md` and the worker bodies are likely held by other tasks of this plan too; give each file one row or order the rows.

- **Library/API or file**: `tomlctl/src/plan/check.rs:875`, `no_precedent_findings`
- **Source**: the readers listed under Instances, each opened or listed by the sweep
- **Evidence-grade**: high
- **Finding**: every tomlctl reader treats an entry as an opaque string, so none breaks.
- **Details**: The check asks only for one non-blank entry. The view prints each entry in a code span (`view.rs:1027`), so a verb reads as `extend src/a.rs`. Refusing a missing verb at write time would break `add.rs:1107` (`see items.rs`) and the fixtures below; warning on it would break `plan_check.rs:1077-1078`, which require a clean plan.
- **Counter**: A test comparing a whole rendered view with a verb-less fixture would still pass, since fixtures keep their text; only a new rule on old text could fail them.
- **Instances**: complete.
  - Source: `tomlctl/src/tasks/schema.rs:227`, `:1033`, `:1051`, `:1084`; `tasks/add.rs:92`, `:152`, `:342`, `:471`, `:495`, `:505`; `tasks/update.rs:791`, `:828`, `:1434`, `:1444`, `:1823`; `tasks/show.rs:219`; `tasks/snapshot.rs:333`; `plan/view.rs:1027`; `plan/check.rs:875`.
  - Empty constructors: `tasks/add.rs:408`, `tasks/remove.rs:420`, `tasks/show.rs:572`, `tasks/update.rs:719`, `plan/store.rs:819`, `plan/lane.rs:715` and `:912`.
  - Tests with an old-form entry: `tasks/schema.rs:2172`, `tasks/add.rs:1107`; `tomlctl/tests/plan_check.rs:1077-1078`, `plan_lifecycle.rs:57` and `:81`, `plan_view.rs:144`, `tasks_snapshot.rs:347`, `tasks_spec_add.rs:132` and `:161`.
  - Tests with a blank or empty list: `plan_check.rs:1066`, `plan_task_check.rs:70`, `tasks_audit.rs:64`, and the twelve entries of `tests/fixtures/gate_replay/tasks.toml:21-199`.
- **Impact on plan / report**: no change to the store, its version or its fixtures.

- **Library/API or file**: `tomlctl/src/plan/check.rs:233`, where the new warning would be added
- **Source**: `tomlctl/src/plan/check.rs:165-240` and `:872-905`; `tomlctl/src/plan/claims.rs:45`; `tomlctl/src/cli/dispatch/tests/finding_classes.rs:23`
- **Evidence-grade**: high for the parts, medium for the parsing rule, which is a proposal
- **Finding**: the warning for an `extend` entry whose file the task does not hold can be built from existing helpers plus one parser.
- **Details**: Parse the first word as the verb, exactly `call`, `extend` or `follow`. Take the next word as the path, stripping backticks, a closing comma, a `#symbol`, a `::symbol` and a `:line`; `review::fields::instance_path` already strips the position but is private to `review`. Then ask whether any `files` entry holds it with `claims::owns_folded`, which covers folder entries, slashes and letter case. An `extend` entry with no readable path should warn too, since it cannot be checked. Move the `being_authored` rule of `no_precedent_findings` into a shared helper and use it for both.
- **Counter**: If entries are to name a concern or symbol with no path, the parser cannot check them, and the rule must require a path after `extend`.
- **Instances**: new class at `plan/check.rs`, with its literal in the module header list (`:11`); its row in the class table, `plan.md:553`, now 597 of 600 allowed lines; a feature name in `tomlctl/src/cli/types/mod.rs:314`, `tomlctl/README.md:306` and `:590`, `capabilities.md:69` and `flow-preflight/SKILL.md:66`; tests beside `tomlctl/tests/plan_check.rs:1060-1110`. `plan stage` needs nothing: its remedy table covers blocking classes and unknown ones fall back to `plan check`.
- **Impact on plan / report**: if this plan moves the class table to its own page, that move comes first, and `PLAN_DOCUMENTED` in `finding_classes.rs:23` moves with it. An `extend` entry adds a shared file to `files`, so more rows will be ordered one after another by file.

- **Library/API or file**: `.claude/flows/*/tasks.toml`, the stored plans of this repository
- **Source**: a read-only count over all of them, 985 specs
- **Evidence-grade**: high here; other repositories were not read
- **Finding**: stored plans keep working and stay silent; rewriting them would cost more than it gives.
- **Details**: 242 entries in 186 specs: 222 open with a path, the others with words such as "the" or "none"; no entry opens with a verb, so none can be misread as one. Only `ui-design-path` still has pending rows with a precedent, three of them, all naming a document. The review digest covers `precedent` (`update.rs:1425`), so editing it on an approved plan marks the row as changed and needs an audited reason.
- **Counter**: A plan in another repository with an entry that happens to open with "extend" or "follow" would be read as the new form.
- **Impact on plan / report**: say in the definition that an entry with no verb is the old form and means what it meant, extends or follows.

- **Library/API or file**: `tomlctl/src/review/schedule.rs:1238`, `description`, and `:564`, `edited`
- **Source**: `tomlctl/src/review/schedule.rs:564-582`, `:1125-1191`, `:1238`; `tomlctl/src/review/reconcile.rs:138`
- **Evidence-grade**: high
- **Finding**: a finding's `owner` is used only after the commit, by `review reconcile`; the scheduled row carries no trace of it.
- **Details**: The row's detail holds `Fix:` or `Edit:` text, and its `files` come from `file`, `target_file`, `instances` and `fix_files`. So a fix whose owner is not in `fix_files` gives a worker neither the name nor the file. When filling `precedent`, write `extend <owner>` if the row's `files` hold it and `call <owner>` if not. Adding `owner` to `files` always would be wrong: `edited` also groups findings into tasks, counts towards the two-file `lite` limit (`:1169`), and `fix_files` decides whether a cleanup goes to the verifier (`fields.rs:1455-1490`).
- **Counter**: If `call` is written for a helper that is private, the worker still has to request its file; the finder rule to name an improved home in `fix_files` is what prevents that.
- **Instances**: complete for the fields.
  - `fix`: `tomlctl/src/review/fields.rs:639` and `:1822`; `review/digest.rs:848`; `review/schedule.rs:675` (reads it for path names) and `:1247`; `review/settle.rs:120` and `:192`.
  - `owner`, `owner_concern`: `review/fields.rs:690-695`, `:1037-1042`, `:1852-1853`; `review/reconcile.rs:138-155`.
  - Tests: `review/fields.rs:1736-1757`; `tomlctl/tests/review_reconcile.rs:373-468`. No schedule test sets `owner` and none asserts that `precedent` is absent, so the addition breaks none.
  - Texts: `review-method/SKILL.md:57-60`, `:74`, `:80-87`; `review-lenses/lenses/duplication.md:42` and `:57-60`; `tomlctl/references/review.md:82`, `:124`, `:133`; `review-apply.md:26` and `:93`; `apply-engine/SKILL.md:100`; `claude/agents/review-finder.md:47` and `review-finder-cf.md:47`; `review-checker.md:31`; `review-verifier.md:36` and `:44`.
  - Comment to correct: `plan/check.rs:872-874` says scheduled rows name no precedent by design.
- **Impact on plan / report**: update the comment, and leave the approved-plan scope as it is, since rows without an owner still name none. No stored finding is affected: 8 carry an `owner`, all resolved.

- **Library/API or file**: `tomlctl/src/review/schedule.rs:1127`, the constraint on every fix row
- **Source**: `tomlctl/src/review/schedule.rs:1125-1128`; `claude/skills/implement-engine/references/duplicate-check.md:19`, `:32`, `:56`
- **Evidence-grade**: high
- **Finding**: existing wording contradicts a licence to improve the home.
- **Details**: `Change no behaviour the finding does not name.` binds the worker even when its precedent says `extend`. The duplicate check mints a row only "with no behaviour changed", tells its agent that older code is "a home to point at, never a finding", and its example row says `Change no accepted or rejected input`.
- **Counter**: If `extend` were meant to cover only visibility and new parameters, with no visible change, the constraint could stand; the user's pick allows visible changes that are reported.
- **Instances**: the constraint is asserted word for word at `tomlctl/tests/review_schedule.rs:385-389` and `:1293-1296`; the three duplicate-check lines have no test. Sweep `Change no|no behaviour changed|home to point at`; complete.
- **Impact on plan / report**: reword the constraint only on rows whose precedent is `extend`, which leaves both assertions passing.

- **Library/API or file**: `tomlctl/src/review/add.rs:246`, the output an advisory on "as X does" would join
- **Source**: `tomlctl/src/review/add.rs:246-253`; a phrase count over the stored `fix` and `edit` texts
- **Evidence-grade**: medium: the phrases were matched, not judged one by one
- **Finding**: `review add` has no advisory channel today; it accepts or refuses.
- **Details**: It prints `findings`, `superseded` and `refused`. A new key, left out when empty, keeps existing readers working. Of 1,679 stored texts, 31 matched "as X does", "same as" or "mirror", and none named an `owner`. Some matches are harmless, such as "as it does".
- **Counter**: If most of the 31 do not ask for copied logic, the advisory is noise; reading them would settle it.
- **Impact on plan / report**: skip "as it does" and similar pronouns, and keep it an advisory, never a refusal.

- **Library/API or file**: `claude/agents/plan-worker-lite.md:82`, the request rule, in the `plan-worker-procedure` block
- **Source**: `claude/agents/plan-worker-lite.md:34-39`, `:82-83`, `:202`; `claude/skills/implement-engine/references/requests.md:9`, `:41`; `tomlctl/src/plan/request.rs:205`
- **Evidence-grade**: high
- **Finding**: requesting a helper's file to widen and call it is allowed by the code and discouraged only by prose.
- **Details**: `add` checks forbidden, already held, held by another row and generated output, then leaves the path open; it never reads `why`. Three sentences need the reuse case: "needs to edit, never one it only reads" (step 1), the same limit in step 7, and the ruling "Grant it when its `why` shows the task needs the file to reach its outcome". Step 1 also says to finish every edit in the task's own files before posting, and to post once per run: a worker that finds the helper early has to hold back the code that will call it.
- **Counter**: A reader could hold that widening is already an edit the work needs; six run notes cited in the brief show workers did not read it so.
- **Instances**: change `plan-worker-lite.md` and `plan-worker-deep.md` at `:39` and `:82` together, since `scripts/shared-blocks.toml:62` holds them equal; `requests.md:9` and `:41`; `plan-worker-lite.md:202` (lite only, failing when a file is denied). `extend` adds no new field to correct, but `precedent` is not among the `changes` fields (`accept`, `means`, `constraints`, `detail`, `files`), so a wrong verb can only be reported as a deviation. Readers that need no change: `tomlctl/references/plan-request.md:3` and `:50`, `implement-engine/SKILL.md:99`, `run-milestone.md:330`, `drain.md:166-176`, `report.md:99`, `apply-rows.md:235-237`, `claude/workflows/implement-milestone.js:235`, and the refusals tested in `tomlctl/tests/plan_request.rs`.
- **Impact on plan / report**: prose only. State what a denied reuse request leads to: today a denied path makes the task `failed`, while the backlog item wants a recorded copy instead.

Coverage: read in the relevant parts, not in full: `plan/check.rs`, `plan/request.rs`, `plan/view.rs`, `tasks/update.rs`, `tasks/check.rs`, `review/schedule.rs`, `review/fields.rs`, `review/reconcile.rs`, `review/add.rs`, glimpse's `task_spec.rs` and `doc.rs`, the plan, worker, review and duplicate-check texts, and the brief. Checks run: word sweeps for `precedent`, `owner`, `fix`, `fix_files` and the request phrases, and read-only counts over the stored plans and findings. No test was run, so "still passes" is a reading of the assertions. Ruled out: `files/closure`, which reads only `action` and `detail`; `named_by_task` in `request.rs:281`, which skips `precedent` but serves only writes under `.claude/`; and the gate runner's own `fix` and the accept entries' `owner`, which are different fields with the same names. Nothing outside the tree was searched, since no claim turns on an outside library.
