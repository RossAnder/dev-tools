Verdict: `precedent` and file notes live only in tasks.toml (`TaskSpec.precedent` at tomlctl/src/tasks/schema.rs:191 and `[[file_notes]]`, not plan.toml). `plan check` never reads `precedent`: tomlctl/src/plan/check.rs:778 has no branch for it. The worker view prints both (tomlctl/src/plan/view.rs:878, :999), and Prove only probes them through accept checks. A no-precedent warning needs one new class and no schema change. A read-only sweep accept entry already expresses "gone", but only at milestone scope with `run_by = "gate"`, and nothing marks it as a retirement.

```toml sources
read_at = "76465e0182cb1294b5fc4b540be6ea4a6997d39a"
dirty = ["docs/flows/accretion-guards/brief.md"]

[[source]]
path = "tomlctl/src/tasks/schema.rs"
line = 191
claim = "precedent is a Vec<String> field of TaskSpec in the task store's [[specs]]"

[[source]]
path = "tomlctl/src/tasks/schema.rs"
line = 121
claim = "FileKind::of_note derives new/delete from a file note's leading parenthetical; nothing is stored"

[[source]]
path = "tomlctl/src/plan/check.rs"
line = 778
claim = "row_spec_findings checks outcome, accept, means and design, and never precedent or file notes"

[[source]]
path = "tomlctl/src/plan/check.rs"
line = 163
claim = "findings() assembles every plan check class; a new class is one more extend() here"

[[source]]
path = "tomlctl/src/plan/view.rs"
line = 878
claim = "the worker view prints each file as new, delete or edit, with its note"

[[source]]
path = "tomlctl/src/plan/view.rs"
line = 999
claim = "the worker view prints precedent as code-wrapped bullets"

[[source]]
path = "tomlctl/src/plan/check/case_collision.rs"
line = 46
claim = "the one plan check class that reads FileKind (new/delete)"

[[source]]
path = "tomlctl/src/plan/probes.rs"
line = 176
claim = "probes run only a worker-owned, writes_build=false, non-empty check; gate-owned checks are never probed"

[[source]]
path = "tomlctl/src/plan/task_check.rs"
line = 518
claim = "the milestone-wide reproduce-status check is hardcoded out of task-check, since it can only pass after every sibling has returned"

[[source]]
path = "tomlctl/src/plan/task_check.rs"
line = 541
claim = "task-check runs worker-owned accept checks, and gate-owned ones kept as commands as kind test"

[[source]]
path = "claude/skills/tomlctl/references/plan-engine.md"
line = 213
claim = "the gate re-runs a worker check only when the row's task-result does not hold it passed for the row's own files' digest"

[[source]]
path = "claude/skills/tomlctl/references/review-apply.md"
line = 26
claim = "precedents: review anchor --gone (worker, build-free) with a base premise as negative control; a milestone-wide run_by=gate writes_build=false forward check"

[[source]]
path = "tomlctl/src/plan/stage.rs"
line = 152
claim = "remedy() maps only error classes; a warning needs no entry"

[[source]]
path = "tomlctl/src/review/tier.rs"
line = 64
claim = "CLASS_FIELDS lists only classes whose fix is mechanical; a judgement fix is left out"

[[source]]
path = "tomlctl/src/cli/dispatch/tests/finding_classes.rs"
line = 448
claim = "the dispatch gate holds plan.md's class table equal to the classes src/plan and src/plan/check emit"

[[source]]
path = "tomlctl/src/tasks/update.rs"
line = 1328
claim = "REVIEW_SPEC_FIELDS/REVIEW_SPEC_LISTS, the review-target spec field lists a new spec field would join"

[[source]]
path = "tomlctl/src/tasks/add.rs"
line = 85
claim = "SPEC_FIELDS key whitelist; an unknown spec key is refused"

[[source]]
path = "claude/skills/plan-engine/references/write-and-prove.md"
line = 183
claim = "the canonical example carries precedent, and its first accept is test -f on a new file"

[[source]]
path = "claude/skills/plan-engine/references/prove.md"
line = 17
claim = "the only deletion-aware Prove step is the prose rename/removal sweep over files coverage"

[[source]]
path = "claude/skills/review-lenses/vocabulary.toml"
line = 690
claim = "[routing] executable/tests globs, the one existing code-vs-other file classifier"
```

## Answer

- **Path.** Both values live in `.claude/flows/<slug>/tasks.toml`: `[[specs]].precedent`, a list of strings, and `[[file_notes]]`, a path mapped to its note. They are written through `tasks add-many` and `tasks update --ndjson`, never through plan.toml. The worker view, `plan view --for worker`, inlines both through `task_block` (`file_lines`, then `spec_block`). `tasks show` and the snapshot add `new_files` and `deleted_files`, derived on read. glimpse draws the precedent. `plan check` reads file notes only for `plan/file-case-collision`, and reads `precedent` nowhere. Prove carries neither. Its probes and premises run only commands, and its one removal step, the 4a rename/removal sweep, is prose about `files` coverage. The cold read may add a precedent (cold-read.md:87).
- **No-precedent check (S3).** This needs no store key. "None found, searched `<cmd>`" fits as a free-text `precedent` entry. It needs four things:
  1. A warning class, say `plan/spec-no-precedent`, added in `row_spec_findings` or as its own `extend` in `findings()`.
  2. Its row in `claude/skills/tomlctl/references/plan.md`'s class table. `documented_plan_classes_match_the_source` enforces this, and the class must be a string literal.
  3. The module doc list at check.rs:5.
  4. A 4a paragraph in prove.md, the spec rule and the fixed example in write-and-prove.md, and a test in `tomlctl/tests/plan_check.rs`.

  No `stage.rs` remedy and no `tier.rs` `CLASS_FIELDS` entry are needed for a warning whose fix is a judgement. The open design point is "code task": no field says it. The only existing classifier is the review catalogue's `[routing] executable` globs. Executor (`tool`/`clerk`/`lite`/`deep`) does not separate code from docs. The check must skip deferred milestones, since elaboration adds the precedent later, and committed rows.
- **Retire (S5), and the read-only sweep.** An accept entry `kind = "forward"`, `writes_build = false`, `check = "! git grep -qw '<old>' -- <paths>"` (or `test ! -e <path>`) does say "gone", but how far it holds depends on its owner:
  - **Worker-owned:** it is probed at Prove, where a forward check that fails now is healthy. But it is checked only at the task's end. The gate re-runs it only if the row's own files changed, so a sibling task that brings `<old>` back is not caught.
  - **`run_by = "gate"`:** the gate runs it after every task, which is what S5 asks for. Prove then never probes it, which a base premise holding the positive form can stand in for, as `review schedule` does. And `task-check` still runs it as kind `test` at the task's end. A sweep across the whole tree would then fail while sibling tasks are still migrating callers, the same hazard reproduce-status is hardcoded out for at task_check.rs:518.

  Either way, nothing marks such an entry as a retirement. So no check can tell a replacing task that names none, and Prove cannot check "gone after the milestone": it runs before any work exists. Its share is proving the check discriminates.
- **A `retires` spec field** would touch every `TaskSpec` constructor (see the records), plus the spec field lists, two views and four reference files. `(delete)` notes cover files only, not symbols, and no consumer verifies them after a milestone.

## Findings

- **Library/API or file**: tomlctl/src/plan/check.rs:778 `row_spec_findings`
- **Source**: file read; `rg -n precedent tomlctl/src/plan` returns only view.rs:999, store.rs:819 and lane.rs:715/911 (test constructors)
- **Evidence-grade**: high
- **Finding**: `plan check` has no precedent class, so S3's "told so before approval" needs a new warning class.
- **Details**: Warnings appear on the approval screen (approve.rs:125) without blocking (`plan stage` filters on `ERROR`, stage.rs:304). So a warning fits S3's "told so" without becoming a gate. `plan/spec-git-index` is the precedent for a heuristic spec-text warning. Files touched: tomlctl/src/plan/check.rs, claude/skills/tomlctl/references/plan.md (class row, enforced by finding_classes.rs:448), claude/skills/plan-engine/references/prove.md 4a, claude/skills/plan-engine/references/write-and-prove.md (rule and example at :183-191), tomlctl/tests/plan_check.rs.
- **Counter**: If the plan treats a no-precedent row as an error, `stage.rs` `remedy()` (and its test at stage.rs:372) and plan-engine.md:58 must list it too. I checked: they list only error classes.
- **Impact on plan / report**: Plan the check as a warning with its four documented touch points. Decide the "code task" predicate first.

- **Library/API or file**: claude/skills/review-lenses/vocabulary.toml:690 `[routing]`; tomlctl/src/review/catalogue.rs:578 `Catalogue::load`
- **Source**: file read; tomlctl/src/review/schedule.rs:704 is the one non-review-add consumer
- **Evidence-grade**: medium
- **Finding**: "Code task" has no definition in the store. The routing `executable` globs are the only classifier, and plan check would have to load the review catalogue to use them.
- **Details**: `RoutingGlobs::kind` returns Lockfile, Test, Code or Other (review/fields.rs:1364). Loading needs the built-in root (`default_builtin_root`) plus the project's `.claude/review-lenses/config.toml`. The alternatives are a looser predicate, such as executor `lite`/`deep` with a non-`.md` file, or a judgement left to the cold read. Apply-minted fix rows (`review schedule`) carry no precedent. Unless they are exempt, for example by `[[finding_links]]` or by being added after approval, the warning would fire on every apply flow.
- **Counter**: If the plan scopes the check to rows before approval only (`plan.approvals.is_empty()`, as `file_chain_findings` does), elaborated and apply rows never trip it, and no predicate beyond the glob is needed.
- **Impact on plan / report**: This is a design decision for the planner: glob source and exemptions.

- **Library/API or file**: tomlctl/src/plan/task_check.rs:518 `is_reproduce_status`; claude/skills/tomlctl/references/plan-engine.md:213
- **Source**: file read
- **Evidence-grade**: high
- **Finding**: A read-only "gone" sweep holds at milestone level only as `run_by = "gate"`. That forfeits the probe and still runs at each task's end, where a tree-wide sweep can fail before sibling tasks finish.
- **Details**: A worker-owned check is re-run at the gate only when the row's task-result does not hold it passed for the digest of the row's *own* files. A gate-owned command is put on `task-check`'s list as kind `test` (task_check.rs:584-600). Only reproduce-status is exempt from that list, by name. `probes::skip_reason` skips any check that is not worker-owned (probes.rs:176). The precedent pair is in review-apply.md:26: `review anchor <F> --gone` with a base premise as the negative control, and a `run_by = "gate"`, `writes_build = false` milestone check.
- **Counter**: If retire sweeps are scoped to paths only the retiring task holds, and that task `needs` the caller migrations, a worker-owned probed entry suffices and the sibling hazard disappears. That leaves only re-introduction by a later task of the same milestone.
- **Impact on plan / report**: S5 can be met by a spec rule ("a replacing task carries a gate-owned forward sweep plus a base premise") with no tomlctl change, unless the plan wants a structural marker so a check can see it.

- **Library/API or file**: tomlctl/src/tasks/schema.rs:191 `TaskSpec`
- **Source**: `rg -n precedent tomlctl/src glimpse/src`
- **Evidence-grade**: high
- **Finding**: A new `retires` spec field touches every `TaskSpec` site. This is `needs-plan` if chosen.
- **Details**: The sites are schema.rs:978/995/1027 (read/write); add.rs:85 `SPEC_FIELDS`, :151, :340, :467-495; update.rs:625/696/732, `REVIEW_SPEC_FIELDS`/`REVIEW_SPEC_LISTS` at :1328-1345, and :1724; show.rs:218; snapshot.rs:333; and struct-literal constructors at remove.rs:420, show.rs:567, add.rs:405, store.rs:819, lane.rs:715/911 and schema.rs:2069. They also include view.rs:999 and glimpse/src/model/plan.rs:26 with glimpse/src/view/task_spec.rs:63. The docs are tasks-write.md:94, tasks-store.md:69/222, tasks.md:87, flow-contract-task-store/SKILL.md:36-44 and review-method/references/plan-records.md:41-42. The `(delete)` file-note route needs no schema change, but it names files only. Its only consumers are view.rs:878, show.rs:306 and case_collision.rs, and no gate step verifies a deleted file is gone.
- **Counter**: If S5 is read as satisfied by a rule plus a gate-owned accept entry, no field is needed and this record is moot.
- **Impact on plan / report**: Weigh this against S10's weight budget. The accept-entry route is near zero code.

Coverage: read in full tomlctl/src/plan/check.rs:1-260 and :640-880, view.rs:848-1003, task_check.rs:510-605, probes.rs:165-205, schema.rs:100-230, stage.rs:140-180, and tier.rs:40-120; read claude/skills/plan-engine/references/prove.md and write-and-prove.md:160-290, tasks-store.md:60-120, plan-task-check.md:52-80, finding_classes.rs:1-70 and :415-525, and the brief. Checks run: `rg` for precedent, FileKind, deleted_files, reproduce-status and EXECUTORS. Ruled out: a plan.toml path for precedent (none exists), a stage remedy for a warning (stage.rs covers errors only), and `tomlctl sweep` as the gone-check tool (its exit semantics are not established; `git grep -q` is enough). Sibling lens owner-record-path covers where an owner record would sit; I did not investigate it here.
