Verdict: 23 duplicates, 13 of which already tell readers different things; the worst are the audit's allowed-command rule (`claude/skills/tomlctl/references/plan-run.md:250`), the `list.toml` keys (`claude/skills/tomlctl/references/gate.md:100`) and the rerun placeholders (`claude/skills/tomlctl/references/plan-engine.md:206`)

```toml sources
read_at = "8f29d8f6a19acbe6593c4edf90710602c3ed4304"
dirty = [
  "claude/agents/verification.md",
  "claude/skills/backlog-capture/SKILL.md",
  "claude/skills/flow-contract-task-store/SKILL.md",
  "claude/skills/implement-engine/references/drain.md",
  "claude/skills/review-method/SKILL.md",
  "claude/skills/review-method/references/plan-records.md",
  "claude/skills/tomlctl/SKILL.md",
  "claude/skills/tomlctl/references/agents.md",
  "claude/skills/tomlctl/references/backlog.md",
  "claude/skills/tomlctl/references/capabilities.md",
  "claude/skills/tomlctl/references/flow.md",
  "claude/skills/tomlctl/references/gate.md",
  "claude/skills/tomlctl/references/inputs.md",
  "claude/skills/tomlctl/references/plan-run.md",
  "claude/skills/tomlctl/references/plan-store.md",
  "claude/skills/tomlctl/references/plan.md",
  "claude/skills/tomlctl/references/tasks-store.md",
  "claude/skills/tomlctl/references/write.md",
  "tomlctl/README.md",
  "tomlctl/src/plan/run_report.rs",
]

[[source]]
path = "tomlctl/src/plan/run_report.rs"
line = 52
claim = "The worker checks the audit report allows, beside accept checks and a worker's own runs"

[[source]]
path = "tomlctl/src/gate/run_dir.rs"
line = 532
claim = "write_list writes milestone, round, scope, keep_going, transient and transient_defaults at the top of list.toml"

[[source]]
path = "tomlctl/src/gate/runner/rerun.rs"
line = 8
claim = "fill_rerun fills five placeholders"

[[source]]
path = "tomlctl/src/gate/runner/dotnet.rs"
line = 54
claim = "The default .NET reruns use the two placeholders plan-engine.md leaves out"

[[source]]
path = "tomlctl/src/tasks/update.rs"
line = 1405
claim = "REVIEW_ROW_FIELDS holds no acceptance and no deps_note"

[[source]]
path = "tomlctl/src/backlog/reconcile.rs"
line = 330
claim = "--adopt searches title, action and detail only"

[[source]]
path = "tomlctl/src/plan/request.rs"
line = 274
claim = "A writes target is looked for in title, action, detail and spec texts; no acceptance"

[[source]]
path = "tomlctl/src/json.rs"
line = 397
claim = "The one place outside tests that branches on strict_integrity"

[[source]]
path = "tomlctl/src/cli/types/shared.rs"
line = 178
claim = "The --strict-integrity and --no-create help every write verb prints"

[[source]]
path = "tomlctl/src/io.rs"
line = 903
claim = "Four basenames are seeded, plan.toml among them"

[[source]]
path = "tomlctl/src/plan/stage.rs"
line = 98
claim = "plan stage prints review_delta"

[[source]]
path = "tomlctl/src/plan/emit.rs"
line = 768
claim = "The only place gates_config is printed"

[[source]]
path = "tomlctl/src/plan/task_check.rs"
line = 315
claim = "task-check --list prints task and checks alone"

[[source]]
path = "tomlctl/src/plan/gate/verdict.rs"
line = 997
claim = "A dropped milestone does not count as one that follows"

[[source]]
path = "claude/skills/implement-engine/references/shared-code.md"
claim = "The classes, and that agreeing copies in prose stay"
```

```toml duplicates
[[duplicate]]
what = "which commands a worker may run without the transcript audit calling them a breach"
copies = ["claude/skills/tomlctl/references/plan-run.md:250", "claude/skills/tomlctl/references/agents.md:140", "claude/skills/implement-engine/references/drain.md:136"]
home = "claude/skills/tomlctl/references/plan-run.md"
class = "differs"
shipped = false
older = true

[[duplicate]]
what = "the top-level keys of a run directory's list.toml"
copies = ["claude/skills/tomlctl/references/gate.md:100", "claude/skills/tomlctl/references/plan-engine.md:303", "claude/skills/tomlctl/references/plan-progress.md:37", "claude/skills/tomlctl/references/gates-config.md:120"]
home = "claude/skills/tomlctl/references/gate.md"
class = "differs"
shipped = false
older = true

[[duplicate]]
what = "the placeholders of a rerun template and what each is filled with"
copies = ["claude/skills/tomlctl/references/gate.md:329", "claude/skills/tomlctl/references/plan-engine.md:206", "claude/skills/tomlctl/references/plan-engine.md:260", "claude/agents/verification.md:157"]
home = "claude/skills/tomlctl/references/gate.md"
class = "differs"
shipped = false
older = true

[[duplicate]]
what = "which text fields a task row has"
copies = ["claude/skills/tomlctl/references/tasks-store.md:157", "claude/skills/tomlctl/references/plan-request.md:114", "claude/skills/tomlctl/references/backlog-reconcile.md:46", "claude/skills/review-method/references/plan-records.md:25", "claude/skills/review-method/references/plan-records.md:42"]
home = "claude/skills/tomlctl/references/tasks-store.md"
class = "differs"
shipped = false
older = true

[[duplicate]]
what = "what --strict-integrity does when a sidecar cannot be written"
copies = ["claude/skills/tomlctl/references/flow.md:78", "tomlctl/src/cli/types/shared.rs:178", "tomlctl/README.md:135"]
home = "claude/skills/tomlctl/references/flow.md"
class = "differs"
shipped = true
older = true

[[duplicate]]
what = "the keys plan stage prints"
copies = ["claude/skills/tomlctl/references/plan-engine.md:35", "claude/skills/tomlctl/references/plan.md:408"]
home = "claude/skills/tomlctl/references/plan-engine.md"
class = "differs"
shipped = false
older = true

[[duplicate]]
what = "when the gates config is read as committed at HEAD, and which verb says so"
copies = ["claude/skills/tomlctl/references/gates-config.md:172", "claude/skills/tomlctl/references/plan-engine.md:209", "claude/skills/tomlctl/references/plan-task-check.md:39"]
home = "claude/skills/tomlctl/references/gates-config.md"
class = "differs"
shipped = false
older = true

[[duplicate]]
what = "which later milestones let a narrow run close a milestone's gate"
copies = ["claude/skills/tomlctl/references/plan-run.md:163", "claude/skills/tomlctl/references/gates-config.md:34", "tomlctl/src/plan/gate/verdict.rs:493"]
home = "claude/skills/tomlctl/references/plan-run.md"
class = "differs"
shipped = true
older = true

[[duplicate]]
what = "when review apply takes an advisory-tier finding"
copies = ["claude/skills/tomlctl/references/review-dispositions.md:37", "tomlctl/README.md:457"]
home = "claude/skills/tomlctl/references/review-dispositions.md"
class = "differs"
shipped = false
older = true

[[duplicate]]
what = "the schema_version plan.toml is stamped with"
copies = ["claude/skills/tomlctl/references/plan-store.md:264", "claude/skills/tomlctl/references/plan.md:144", "claude/skills/tomlctl/references/plan-run.md:120", "claude/skills/tomlctl/references/plan-run.md:148", "claude/skills/tomlctl/references/plan-run.md:200", "claude/skills/tomlctl/references/plan-run.md:260", "claude/skills/tomlctl/references/plan-run.md:287", "claude/skills/tomlctl/references/plan-request.md:128", "claude/skills/tomlctl/references/plan-duplicates.md:71"]
home = "claude/skills/tomlctl/references/plan-store.md"
class = "differs"
shipped = false
older = true

[[duplicate]]
what = "which flags make up the shared write bundle"
copies = ["claude/skills/tomlctl/references/write.md:41", "claude/skills/tomlctl/references/plan.md:49", "claude/skills/tomlctl/references/tasks.md:29", "claude/skills/tomlctl/references/tasks-write.md:17", "claude/skills/tomlctl/references/backlog.md:31", "claude/skills/tomlctl/references/review.md:26", "claude/skills/tomlctl/references/agents.md:43", "claude/skills/tomlctl/references/flow.md:124", "claude/skills/tomlctl/references/inputs.md:27", "claude/skills/tomlctl/references/owners.md:21"]
home = "claude/skills/tomlctl/references/write.md"
class = "differs"
shipped = false
older = true

[[duplicate]]
what = "which missing files are seeded with a skeleton"
copies = ["claude/skills/tomlctl/references/write.md:47", "claude/skills/tomlctl/references/write.md:56", "tomlctl/src/cli/types/shared.rs:187", "tomlctl/src/io.rs:903"]
home = "claude/skills/tomlctl/references/write.md"
class = "differs"
shipped = true
older = true

[[duplicate]]
what = "which plan run and plan emit leaves exist and on which page they are"
copies = ["claude/skills/tomlctl/references/plan.md:9", "claude/skills/tomlctl/references/plan.md:30", "claude/skills/tomlctl/references/plan.md:54", "claude/skills/tomlctl/references/plan.md:300", "claude/skills/tomlctl/references/plan.md:529", "claude/skills/tomlctl/references/plan-run.md:3", "claude/skills/tomlctl/references/plan-engine.md:15"]
home = "claude/skills/tomlctl/references/plan.md"
class = "differs"
shipped = false
older = true

[[duplicate]]
what = "the task store's fields, verb semantics and tasks check classes"
copies = ["claude/skills/tomlctl/references/tasks.md:291", "claude/skills/tomlctl/references/tasks-store.md:19", "claude/skills/tomlctl/references/tasks-write.md:114", "claude/skills/flow-contract-task-store/SKILL.md:12", "claude/skills/flow-contract-task-store/SKILL.md:164", "claude/skills/flow-contract-task-store/SKILL.md:241"]
home = "claude/skills/tomlctl/references/tasks.md"
class = "other"
shipped = false
older = true

[[duplicate]]
what = "the table of capability names and what each enables"
copies = ["claude/skills/tomlctl/references/capabilities.md:27", "tomlctl/README.md:370"]
home = "claude/skills/tomlctl/references/capabilities.md"
class = "other"
shipped = false
older = true

[[duplicate]]
what = "the fields of a review finding, with their caps and block requirements"
copies = ["claude/skills/tomlctl/references/review.md:115", "claude/skills/review-method/SKILL.md:36"]
home = "claude/skills/tomlctl/references/review.md"
class = "other"
shipped = false
older = true

[[duplicate]]
what = "the backlog check verdicts and the evidence directory rules"
copies = ["claude/skills/tomlctl/references/backlog.md:517", "claude/skills/tomlctl/references/backlog.md:532", "claude/skills/backlog-capture/SKILL.md:47", "claude/skills/backlog-capture/SKILL.md:265"]
home = "claude/skills/tomlctl/references/backlog.md"
class = "other"
shipped = false
older = true

[[duplicate]]
what = "how a flow-bound review run's base, head and scope are computed"
copies = ["claude/skills/tomlctl/references/review-runs.md:30", "claude/skills/review-engine/SKILL.md:100"]
home = "claude/skills/tomlctl/references/review-runs.md"
class = "other"
shipped = false
older = true

[[duplicate]]
what = "when a gate command counts as a base failure or a partial one"
copies = ["claude/skills/tomlctl/references/plan-run.md:192", "claude/skills/tomlctl/references/plan-store.md:400"]
home = "claude/skills/tomlctl/references/plan-run.md"
class = "other"
shipped = false
older = true

[[duplicate]]
what = "which stored commands tomlctl executes and why the allow rule covers them"
copies = ["claude/skills/tomlctl/references/gate.md:20", "claude/skills/tomlctl/references/plan-probes.md:47"]
home = "claude/skills/tomlctl/references/gate.md"
class = "other"
shipped = false
older = true

[[duplicate]]
what = "when a plan run counts as open"
copies = ["claude/skills/tomlctl/references/plan-engine.md:68", "claude/skills/tomlctl/references/plan.md:266"]
home = "claude/skills/tomlctl/references/plan-engine.md"
class = "other"
shipped = false
older = true

[[duplicate]]
what = "the block a UI critic's note holds"
copies = ["claude/skills/tomlctl/references/plan-critique.md:75", "claude/agents/ui-critic.md:55"]
home = "claude/skills/tomlctl/references/plan-critique.md"
class = "other"
shipped = false
older = true

[[duplicate]]
what = "how to choose between inline JSON, a staged file and a pipe for a payload"
copies = ["claude/skills/tomlctl/references/write.md:118", "claude/skills/tomlctl/SKILL.md:129"]
home = "claude/skills/tomlctl/references/write.md"
class = "other"
shipped = false
older = true
```

## Answer

The folder is documentation, so nearly every copy is prose. Thirteen facts have drifted; the other ten agree and may stay under `shared-code.md`.

- **Fix first (1 to 4).** A reader who trusts the weaker copy judges a worker wrongly, misses `list.toml` keys or two .NET placeholders, or targets a task field that does not exist.
- **Then 5 to 9.** The page and the program, or the page and the README, disagree: `--strict-integrity`, `plan stage` output, `gates_config`, the closing run, `review apply`.
- **Then 10 to 13.** Lists kept in several places that miss an entry or state a number too flatly.
- **The better copy** is usually the page that owns the verb. The exceptions are write.md, whose two lists are the weaker ones, and plan.md, whose lists of leaves are stale.
- **The usual fix** is to correct the home and cut the other copies to a link. Items 5 and 12 also need the help text in `shared.rs` changed.
- **Of the ten that agree**, the task-store contract (14) and the capability table (15) are the largest and likeliest to drift next.
- No entry of the owner record names a home for any of these but O8, on routing a finding, whose pages agree.

## Findings that differ

- **Library/API or file**: `claude/skills/tomlctl/references/plan-run.md:250`, "Built entries", `audit`
- **Source**: `plan-run.md:250`, `agents.md:140`, `drain.md:136`; `tomlctl/src/plan/run_report.rs:52` and its `allowed_checks`
- **Evidence-grade**: medium
- **Finding**: Three pages state which worker commands are allowed, and drain.md allows more than the report does.
- **Details**: drain.md also allows a check a row's `detail` names, a narrower form of a gate limited to test files a row holds, and a surface builder's capture command. `allowed_checks` knows only the worker checks and the accept checks, so the report marks those `breach`. plan-run.md is the better copy, since it matches the code; drain.md should keep only its extra allowances and say each is settled by an override row.
- **Counter**: plan-run.md:254 lets an `--ndjson` row settle a breach as allowed, so the wider rule may be meant as the orchestrator's second look.
- **Impact on plan / report**: one prose row over drain.md and agents.md.

- **Library/API or file**: `claude/skills/tomlctl/references/gate.md:100`, `gate run-list`
- **Source**: `tomlctl/src/gate/run_dir.rs:532`, `write_list`
- **Evidence-grade**: high
- **Finding**: No page lists all the top-level keys of `list.toml`.
- **Details**: The code writes `milestone`, `round`, `scope`, `keep_going`, `transient` and, when false, `transient_defaults`. gate.md has the last two, plan-engine.md:303 has `keep_going` and `transient`, and plan-progress.md:37 has the first three. gate.md is the better copy, with its key table; it lacks the header and `keep_going`, which is written and never read.
- **Counter**: gate.md may mean to list only the keys `gate run-list` acts on.
- **Impact on plan / report**: complete gate.md, link from the others.

- **Library/API or file**: `claude/skills/tomlctl/references/plan-engine.md:206`, `rerun`, and `:260`, Narrow lists
- **Source**: `tomlctl/src/gate/runner/rerun.rs:8`; `tomlctl/src/gate/runner/dotnet.rs:54`
- **Evidence-grade**: high
- **Finding**: plan-engine.md names three placeholders where five are filled.
- **Details**: `{ids_methods}` and `{ids_filter:<property>}` are missing, though the default .NET reruns use them. plan-engine.md:263 also shows `dotnet test {ids_each:--filter-method}`, where the default is `--filter-method {ids_methods}`. gate.md:329 is complete and better; verification.md:157 is complete too and spells the forms out for an agent.
- **Counter**: The `{ids_each}` example is still a legal template, so only the omission is a fault.
- **Impact on plan / report**: replace both passages with a link to gate.md.

- **Library/API or file**: `claude/skills/tomlctl/references/tasks-store.md:157`, `[[items]]`
- **Source**: `tomlctl/src/tasks/update.rs:1405`; `tomlctl/src/backlog/reconcile.rs:330`; `tomlctl/src/plan/request.rs:274`
- **Evidence-grade**: high
- **Finding**: Three pages name an `acceptance` field that task rows do not have.
- **Details**: plan-request.md:114 and backlog-reconcile.md:46 say the text is searched, and plan-records.md:25 and :42 offer `acceptance` and `deps_note` as review targets. The code searches and edits neither. tasks-store.md is the better copy.
- **Counter**: `tasks show` still accepts the old spelling `task:<ref>.acceptance` as a way to name a row, which is no field.
- **Impact on plan / report**: drop the two names at the four sites.

- **Library/API or file**: `claude/skills/tomlctl/references/flow.md:78`, Sidecar files
- **Source**: `tomlctl/src/json.rs:397`, the only branch on `strict_integrity` outside tests; `tomlctl/src/cli/types/shared.rs:178`
- **Evidence-grade**: high
- **Finding**: The help text says a failed sidecar is only a warning by default; for TOML writes it is always an error.
- **Details**: flow.md is right: the sidecar goes first, and the flag matters only to `json set` and `json unset`. The help on every write verb says the data is already durable by then, and README.md:135 repeats the general form.
- **Counter**: The help is accurate for the two `json` verbs, which share the same argument struct.
- **Impact on plan / report**: correct shared.rs and the README line.

- **Library/API or file**: `claude/skills/tomlctl/references/plan-engine.md:35`, `plan stage`
- **Source**: `tomlctl/src/plan/stage.rs:98`
- **Evidence-grade**: high
- **Finding**: The page that owns `plan stage` leaves `review_delta` out of its output.
- **Details**: The code prints it, and plan.md:408 explains it. review-runs.md:58 sends readers to plan.md for that reason. Move the sentence into plan-engine.md, the better page for the rest.
- **Counter**: None found; the key is printed on every call.
- **Impact on plan / report**: one sentence moves, and one link follows it.

- **Library/API or file**: `claude/skills/tomlctl/references/gates-config.md:172`, Working tree or HEAD
- **Source**: `tomlctl/src/plan/emit.rs:768`; `tomlctl/src/plan/task_check.rs:315`
- **Evidence-grade**: high
- **Finding**: gates-config.md says `plan task-check` prints `gates_config = "head"`; only `plan emit gate-list` does.
- **Details**: plan-engine.md:209 ties the key to `gate-list` alone, and plan-task-check.md:26 lists `{task, checks}`. gates-config.md is the better home, since it has the whole rule on when `HEAD` is read; its claim on the output is the wrong part.
- **Counter**: A `gates_config` key written under another spelling in task_check.rs would refute this; a search for the key found only emit.rs.
- **Impact on plan / report**: correct one sentence, link from the other two.

- **Library/API or file**: `claude/skills/tomlctl/references/plan-run.md:163`, The closing run, (f)
- **Source**: `tomlctl/src/plan/gate/verdict.rs:997`, `closing_run_before_only_a_dropped_milestone_keeps_the_full_run_owed`
- **Evidence-grade**: high
- **Finding**: The page counts any milestone neither `done` nor `empty` as one that follows; the code leaves a `dropped` one out too.
- **Details**: The test holds that a milestone followed only by a dropped one still owes the closing full run. gates-config.md:34 says only "the flow's last". The code is the better copy.
- **Counter**: None found; the test asserts the behaviour directly.
- **Impact on plan / report**: add `dropped` to condition (f).

- **Library/API or file**: `claude/skills/tomlctl/references/review-dispositions.md:37`, `review apply`
- **Source**: `tomlctl/README.md:457`
- **Evidence-grade**: medium
- **Finding**: The README says `review apply` refuses advisory rows; the reference lets one through with `--user-accepted`.
- **Details**: An advisory-tier defect or cleanup that carries `new` is written under that flag, and the review engine's plan-flow page relies on it. The reference is better.
- **Counter**: The README may mean rows of kind `advisory`, which are never applied. I did not read `review/apply.rs` for this.
- **Impact on plan / report**: goes with item 15 if the README table is cut.

- **Library/API or file**: `claude/skills/tomlctl/references/plan-store.md:264`, `schema_version`
- **Source**: `tomlctl/src/plan/schema.rs:13`, the module header
- **Evidence-grade**: high
- **Finding**: Eight other passages say a store holding one shape "is stamped" a number, which is only the lowest it can be.
- **Details**: The stamp is the highest any held shape asks for, so a store with a visual acceptance and a look reads `11`, not the `6` of plan-run.md:260. plan-store.md has the whole ladder and is better.
- **Counter**: Each passage is right for a store holding nothing newer.
- **Impact on plan / report**: replace each number with a link.

- **Library/API or file**: `claude/skills/tomlctl/references/write.md:41`, Write operations
- **Source**: `tomlctl set --help`, which lists `--verify-integrity`
- **Evidence-grade**: high
- **Finding**: write.md leaves `--verify-integrity` out of the write bundle that nine other passages spell out with it.
- **Details**: flow.md:27 says every write verb carries it. write.md is still the natural home, being the page on generic writes; the others need only name the bundle and link.
- **Counter**: write.md's list also holds `--no-stamp` and `--dry-run`, so it may describe only `set` and `set-json`; the flag is missing for those too.
- **Impact on plan / report**: complete write.md first, then trim the rest.

- **Library/API or file**: `claude/skills/tomlctl/references/write.md:47`, Auto-create on first write
- **Source**: `tomlctl/src/io.rs:903`, `schema_seeded_flow_files`
- **Evidence-grade**: high
- **Finding**: write.md lists three seeded files; the code and the `--no-create` help list four.
- **Details**: `plan.toml` is missing at both lines. The help text is the better copy.
- **Counter**: `set` refuses `plan.toml` without `--raw-store`, so a reader rarely meets the case.
- **Impact on plan / report**: one word at two sites.

- **Library/API or file**: `claude/skills/tomlctl/references/plan.md:9`
- **Source**: `plan-run.md:3`; `plan-engine.md:15`; `tomlctl plan emit --help`
- **Evidence-grade**: high
- **Finding**: plan.md's lists of leaves are behind the pages they point to.
- **Details**: Lines 9, 30 and 300 give plan-run.md three leaves where it holds five, without `visual` and `look`. Line 54 leaves out `visual`, `look` and `duplicates`, and line 529 leaves out `commit-notes`. The two leaf pages are better.
- **Counter**: Line 54 lists verbs that refuse a flow with no plan; I did not test the three missing ones for that.
- **Impact on plan / report**: name the group and link, with no list.

## Copies that agree

- **14, the task store.** The skill's section 7 and tasks.md:291 are the same class table, down to the measurement of 80 of 117 path tokens. The skill says more on why, tasks.md on when. The skill claims meaning and the reference flags, but both carry both. One small gap: tasks-write.md:183 says `--ref` re-keys notes and links, while tasks-store.md:262 and the skill include the spec.
- **15, capabilities.** The README's table is the complete one and capabilities.md calls its own representative; many rows are word for word the same. The README is the better list, but skills already link capabilities.md, so move the full table there.
- **16, finding fields.** review-method is better for a reviewer, review.md for a reader of the store. `tomlctl review schema` prints the enforced form.
- **17, backlog.** The skill says what to do on a verdict and the reference when it is given; each has a use. The evidence rules are the plainer copy, and backlog.md is fuller.
- **18, flow bounds.** review-runs.md is fuller, though it names the skill as the rule's owner and then restates it.
- **19 to 21.** The same rule twice inside this folder. plan-run.md, gate.md and plan-engine.md are the fuller copies.
- **22, the critic's note.** The agent needs its template in front of it, so that copy should stay.
- **23, payloads.** write.md is fuller; SKILL.md calls itself the canon and defers to write.md for detail.

## Coverage

Read in full: all 41 pages of the folder, the `tomlctl` SKILL.md, shared-code.md, duplicate-check.md, the user-inputs and backlog-capture skills, and the ui-critic agent. Read in part: the task-store, review-method, review-engine, ui-capture and implement-engine skills, requests.md, gate.md and drain.md of the implement engine, write-and-prove.md, verification.md, a plan worker's body and the README. Code was read only where a page and another copy disagreed. Checks run: `tomlctl owners list --touching claude/skills/tomlctl/references`, `--help` of `set`, `plan emit` and `plan task-check`, and narrow searches of `tomlctl/src`.

Ruled out: the capture contract against capture.md, and the inputs contract against inputs.md, which split meaning from flags and agree; the `--grep` fields, the same-day date rule and the regex limits, each a short line its reader needs there; the section stubs of plan.md, which only link; design.md against the design-language skill, whose references I did not open. The enumeration outside the folder is incomplete: skills, agents and commands not named above were searched for particular terms, not read.
