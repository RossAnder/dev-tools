Verdict: Feasible with one ordering change in `step` (`tomlctl/src/plan/next.rs:187`), one launch barrier in the engine text, optional counts on `[[run]]`, and a new per-milestone read verb; `plan progress` is the wrong place to print them, and S6 as worded cannot fully hold.

```toml sources
read_at = "c22b7f47b59019b67466149b1f442633452c02d8"
dirty = ["docs/flows/reuse-before-copy/brief.md"]

[[source]]
path = "tomlctl/src/plan/next.rs"
line = 187
claim = "The ordered step rules: reproduce, reproduce again after fix rows, settle, visual, then duplicates or gate"

[[source]]
path = "tomlctl/src/plan/next.rs"
line = 520
claim = "several_tasks leaves out rows minted by the gate and the duplicate check, not by the reproduce check"

[[source]]
path = "tomlctl/tests/plan_next.rs"
line = 511
claim = "A test expects duplicates on a milestone of one task plus one reproduce fix row"

[[source]]
path = "tomlctl/src/plan/records.rs"
line = 865
claim = "run_finish stores only the finish time, outcome and run id"

[[source]]
path = "tomlctl/src/plan/schema.rs"
line = 420
claim = "The Run record; unknown keys are dropped on a rewrite (test unknown_keys_are_dropped)"

[[source]]
path = "tomlctl/src/cli/types/plan.rs"
line = 491
claim = "PlanRunFinishArgs has step, run-id and outcome only"

[[source]]
path = "tomlctl/src/plan/progress.rs"
line = 150
claim = "The progress feed covers only the open or latest implement milestone and is rewritten on status writes"

[[source]]
path = "tomlctl/src/plan/checkpoint.rs"
line = 355
claim = "Counts visual fix rounds from the reasons of added rows; failed gate rounds are counted at line 324"

[[source]]
path = "tomlctl/src/plan/emit.rs"
line = 1048
claim = "reproduce-units --since-launch reads the files of the latest implement run only"

[[source]]
path = "tomlctl/src/review/bounds.rs"
line = 85
claim = "coverage says which commit stamps a family's finished runs cover, for all runs together"

[[source]]
path = "tomlctl/src/review/store.rs"
line = 191
claim = "A finding holds run, lens, file, same_as and status, and no milestone"

[[source]]
path = "claude/skills/implement-engine/references/drain.md"
line = 192
claim = "Orders reproduce check, settle drain, duplicate check, gate"

[[source]]
path = "claude/skills/implement-engine/references/duplicate-check.md"
line = 75
claim = "The duplicates run is closed after every duplicate is settled and before any launch"

[[source]]
path = "claude/skills/implement-engine/references/apply-rows.md"
line = 173
claim = "The reproduce check's own cap of two rounds, counted from row reasons"

[[source]]
path = "claude/skills/implement-engine/references/gate-fix.md"
line = 142
claim = "Gate rounds are counted from gate records, never from row reasons"

[[source]]
path = "claude/skills/implement-engine/references/reentry.md"
line = 54
claim = "How open reproduce and duplicates runs are settled at re-entry"

[[source]]
path = ".claude/flows/accretion-guards/plan.toml"
line = 873
claim = "The run times of milestone apply-2, where both checks ran one after the other"

[[source]]
path = "docs/flows/reuse-before-copy/brief.md"
line = 86
claim = "Success criteria S6 and S7"
```

## Answer

1. **Start together.** `plan next` keeps printing `step: "reproduce"` and adds a key such as `beside: ["duplicates"]` while the duplicate check is owed. The separate `duplicates` step stays for other milestones and for a check that was lost. Neither check edits code.
2. **One launch barrier.** Read both results, mint both sets of rows, close both runs, then launch once. `plan next` cannot enforce this: any pending row makes it say `launch` (`next.rs:216-222`).
3. **Keep the two row prefixes.** `reproduce <id> round <n>: ` and `duplicates <id>: ` can share a launch. Only the first spends one of the two reproduce rounds, and neither spends a gate round.
4. **Fix `several_tasks`** to leave out `reproduce ` rows, or a one-task fix milestone gets a duplicate check after its fix round.
5. **Store** the counts with optional `plan run finish` flags, for `duplicates:<id>` only. Start and finish times are already stored.
6. **Print** through a new read-only verb taking `--milestone`, joining the run, the `duplicates <id>: ` rows, the `implement:<id>` runs that held them, and later code-review findings of lens `duplication`.
7. **For the planner: S6 is too strong.** If every finding is gone but a copy must be fixed, a fix round exists for the copy alone. The check can also outlast the reproduce check. Either reword S6 to "shares the fix round when there is one", or send such copies to the backlog when the reproduce check mints nothing.

## Findings

- **Library/API or file**: `tomlctl/src/plan/next.rs:187` `step`
- **Source**: `next.rs:240-275` (reproduce, settle), `next.rs:292-324` (duplicates or gate); `tomlctl/tests/plan_next.rs`
- **Evidence-grade**: high
- **Finding**: needs-plan: the duplicate check is reachable only after the reproduce rules, the settle rule and the visual fix rule have all passed, so starting both needs the "owed" test lifted out and evaluated earlier.
- **Details**: The owed test is: the milestone has gate commands, no gate run is recorded, `several_tasks`, and not `duplicates_settled`. `gate_sets` and `latest` are computed at `next.rs:292-298`, below the reproduce returns at 248 and 266, so they move up. The rerun rule at 253-258 already takes the latest of the `reproduce`, `gate` and `duplicates` prefixes, so one shared fix round needs one re-check and no change there. A settle milestone has no gates, so it stays without a duplicate check.
- **Counter**: Wrong if a reader of `plan next` rejects an added key; no caller was found in glimpse or the workflows by searching for `plan next`, but private scripts were not checked.
- **Impact on plan / report**: Tests to add: both owed; reproduce done and duplicates open; duplicates done and reproduce owed; no `beside` after a gate run. `plan-next.md:53-56` and `capabilities.md:75` change too, with a new capability for `implement` in `flow-preflight/SKILL.md:67`.

- **Library/API or file**: `tomlctl/src/plan/next.rs:520` `several_tasks`
- **Source**: `next.rs:520-528`; `tomlctl/tests/plan_next.rs:476-512`
- **Evidence-grade**: high
- **Finding**: Rows the reproduce check mints count as tasks, so a milestone of one task gains a duplicate check once it has a reproduce fix row.
- **Details**: The filter drops reasons opening `gate ` and `duplicates ` only. The test `a_done_reproduce_fix_round_gives_reproduce_until_a_check_runs_after_it` has one original row and one row with reason `reproduce A round 1: `, and ends expecting `duplicates`. That late check would bring a second fix round. Its last assertion becomes `gate` with the fix, or the fixture needs a second original row.
- **Counter**: Wrong if the late check was intended; the doc comment says rows that repair the tasks' work are left out, which describes a reproduce row, and no text says otherwise.
- **Impact on plan / report**: Fix in the same task as the ordering. Decide there whether `visual `, `base ` and `look ` rows, and cleanup rows that join a running milestone, count as tasks.

- **Library/API or file**: `claude/skills/implement-engine/references/drain.md:192`, `duplicate-check.md:75`, `apply-rows.md:171`
- **Source**: the three files; `reentry.md:54-56`; `tomlctl/src/plan/records.rs:865`
- **Evidence-grade**: high for the present text, medium for the proposed order
- **Finding**: needs-plan: the engine text must hold every launch until both checks are settled, and say what a lost session does.
- **Details**: Proposed order: start both runs; launch the first reproduce Workflow and dispatch the one agent; go through the remaining stores, one Workflow at a time as now; judge and mint each result as it arrives; close `duplicates:<id>` as soon as its duplicates are settled, so its time does not include waiting for the other check; launch once both are closed. Rows from the two checks that share a file need `needs` edges. Two open runs of different steps already work, since `run_finish` matches on the step. After a lost session, `settle` lists each open run and both are abandoned; `reentry.md:54-56` then waits for all rows to be `done`, so rows already minted run first and an extra round is possible, though no finding is missed. A duplicates run left open after its rows were minted is repeated in full, as today.
- **Counter**: Wrong if the Agent call and the Workflow cannot be in flight together in one session; this was not tried here and one live launch would settle it.
- **Impact on plan / report**: `reproduce-units --since-launch` reads only the latest `implement:<id>` run (`emit.rs:1048`), so one shared launch is also what keeps the re-check to one pass.

- **Library/API or file**: `.claude/flows/accretion-guards/plan.toml:873`, milestone `apply-2`
- **Source**: `tomlctl items list` over its `run` rows
- **Evidence-grade**: high for the times, medium for the estimate
- **Finding**: Run in sequence, the checks cost this milestone two fix launches and three reproduce runs, and the duplicate check took over three times as long as the reproduce check.
- **Details**: Reproduce ran 22:08:23 to 22:09:44, its fix 22:11:09 to 22:13:02, the re-check to 22:13:59, duplicates 22:14:06 to 22:18:38, its fixes 22:18:49 to 22:20:16, and the last re-check to 22:21:51: 13 min 28 s in all. By arithmetic, running both at once with one fix launch and one re-check would take about 8 to 9 minutes. The duplicate check would still finish about 3 minutes after the reproduce check.
- **Counter**: One milestone; others may have a slower reproduce check, several stores or no duplicate worth a fix.
- **Impact on plan / report**: Supports the change, and shows S6's "adds no waiting" (`brief.md:86`) does not hold here. Print the added wait, the time from the reproduce check's finish to the duplicate check's finish, not only its length.

- **Library/API or file**: `tomlctl/src/plan/schema.rs:420` `Run`, `tomlctl/src/plan/records.rs:865` `run_finish`
- **Source**: both, with `tomlctl/src/cli/types/plan.rs:491` and the test `unknown_keys_are_dropped` in `schema.rs`
- **Evidence-grade**: high
- **Finding**: needs-plan: add one optional counts table to the run, written only by `plan run finish` on a `duplicates:<id>` step.
- **Details**: Counts wanted: `found`, `fixed`, `deferred`, `dropped`, `left`, and how many passed each of the three fix tests. The run closes before the fix rows launch, so `fixed` means "sent to a fix" at that moment; the read verb takes landed rows from their status. Store the count, since one row may cover several duplicates and rows cannot give it back. Refuse the flags on another step, and refuse parts that do not add up to `found`. With no counts, as on an `errors` outcome or an old run, print "not recorded", never 0.
- **Counter**: Wrong if the counts can be derived elsewhere; the note holds them only as prose.
- **Instances**: Sites of the change: `schema.rs` `Run`, `run_from_toml`, `run_to_toml` and the test `a_run_omits_its_optional_keys_while_empty`; the `Run {` literals in `records.rs:821` and `:935`, `lane.rs`, `run_report.rs` and the `schema.rs` tests; `types/plan.rs:491`; `plan.md:246` and `plan-store.md:285-296`. `glimpse/src/model/plan.rs:231` mirrors the record and needs the field only to show it. Searched `Run \{$` and `digest_at`; complete for those strings.
- **Impact on plan / report**: An older installed `tomlctl` drops the new key when it rewrites `plan.toml`, so the capability check matters. `plan.md` has 597 lines against a ceiling of 600 (`tomlctl/src/cli/dispatch/tests/skills.rs:193`), so B-14c96cf2 goes first or the flags are documented elsewhere.

- **Library/API or file**: `tomlctl/src/plan/progress.rs:150` `compute`
- **Source**: `progress.rs:1-6`, `progress.rs:150-157`, `progress.rs:221`; `tomlctl/src/plan/checkpoint.rs:151`; `tomlctl/src/review/bounds.rs:85`; `tomlctl/src/review/store.rs:191`
- **Evidence-grade**: high that `plan progress` does not fit, medium for the proposed join
- **Finding**: needs-plan: print the figures from a new read verb, not from `plan progress`.
- **Details**: `plan progress` takes no milestone, shows only the open or latest `implement:` run's milestone, and rewrites a polled file on every status write, so reading reviews and git there would slow each write. `plan checkpoint` prints only milestones no code review covers yet, which are the ones without later findings. The new verb would print the counts; the check's time and added wait; the fix time, being the span of each `implement:<id>` run whose `tasks` hold a `duplicates <id>: ` row, marked `shared` when it held other rows; and the later findings.
- **Counter**: Wrong if S7 is meant for the running milestone only; the brief says "any milestone".
- **Impact on plan / report**: A new leaf verb needs its case in `tomlctl/tests/output_options.rs`, its reference text and a capability.

- **Library/API or file**: `tomlctl/src/review/store.rs:191` `Finding`
- **Source**: `store.rs:191-212`; `bounds.rs:85`; `claude/skills/review-lenses/lenses/duplication.md`
- **Evidence-grade**: medium
- **Finding**: "Later duplication findings of a milestone" is a join with a stated rule, not a stored fact.
- **Details**: A finding names no milestone. Proposed rule: family `code`, lens `duplication`, not `superseded` or `refuted`, `same_as` empty, its run covers the milestone's commit stamps, and its `file` is one of the milestone's row files. `coverage` answers for all runs together, so it needs a form that answers per run. When no finished review covers the milestone, print "not reviewed", never 0. A file two milestones changed is counted under both, and a copy filed under `doc-consolidation` or `architecture` is missed.
- **Counter**: Wrong if the planner wants the finding tied to a milestone when the review writes it, which would need a new finding field and is exact.
- **Impact on plan / report**: Label the figure as matched by file, so it is not read as exact.

- **Library/API or file**: `claude/skills/implement-engine/references/drain.md:192` and the sites below
- **Source**: ripgrep over `claude`, `tomlctl`, `glimpse`, `docs` and `CLAUDE.md`
- **Evidence-grade**: high
- **Finding**: These are the places that order the two checks or count fix rounds.
- **Details**: Order, to change: `drain.md:192`; `duplicate-check.md:3`, `:22`, `:75`, `:81`; `apply-rows.md:63`, `:77`, `:83`, `:89`, `:99`, `:171`, `:181`, `:185`; `reentry.md:54`, `:56`, `:77`; `implement-engine/SKILL.md:61-63`, `:78`, `:86`, `:95`, `:108`; `plan-next.md:53-56`, `:65`; `capabilities.md:75`; `next.rs:240-324`. Order, to read again but probably keep: `reentry.md:25-27`, `:38`; `apply-engine/SKILL.md:190`. Round counts, no change needed: `apply-rows.md:152` and `:173-179` (reproduce, from reasons); `gate-fix.md:79`, `:142-148` (gate, from records); `next.rs:426` and `gate/list.rs:1263` (next gate round's rows); `checkpoint.rs:324` (failed gate rounds) and `:355` (visual rounds); `visual.md:31`, `:283`; `drain.md:187` (which round was last minted); `glimpse/src/plan_state.rs:442` (gate rounds above 0). `next.rs:520` counts tasks and does change. `report.md:52`, `:118-119` and `:124` hold the two duplicate report lines; a line for the counts would join them.
- **Counter**: Wrong if a site describes the order without naming either check, a run step or a reason prefix.
- **Instances**: Listed in Details. Sweeps: `duplicate check`, `duplicates:<id>`, `duplicates <id>`, `reproduce check`, `reproduce:<id>`, `reproduce <id> round`, `settle drain`, `fix round`, and `starts_with` on the reason prefixes. Complete for the live tree; past flow records under `docs/flows/` were left out.
- **Impact on plan / report**: State the shared order and the launch barrier once, in `drain.md`, and point the others at it (S14).

Coverage: read in full `duplicate-check.md`, `apply-rows.md`, `drain.md`, `gate-fix.md`, `report.md` and `plan-next.md`; read in part `next.rs` (all rules and helpers), `progress.rs`, `records.rs`, `emit.rs`, `checkpoint.rs`, `bounds.rs`, `schema.rs`, `review/store.rs`, `reentry.md`, `tests/plan_next.rs` and the brief. Ran read-only searches and `tomlctl items list` over stored runs; built and tested nothing. Ruled out: merging the two row prefixes into one, since the reproduce cap would then count copies; counting fixed duplicates from rows, since one row may hold several; extending `plan progress` or `plan checkpoint`, for the reasons above. Not tried: an Agent call beside a running Workflow.
