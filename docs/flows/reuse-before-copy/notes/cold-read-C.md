Verdict: not yet as written: 8 points stop a worker (tasks 67, 71 twice, 72/75/93 together, 80, 86, 95, 99) and 1 claim is false; the other 27 tasks read as actionable.

```toml sources
read_at = "46db77f9f781cfb5abb1d4c8034fc736d9108dc9"
dirty = []

[[source]]
path = "tomlctl/src/flow/mod.rs"
line = 10
claim = "`mod schema;` is private to the flow module; only `FlowProjection` is re-exported"

[[source]]
path = "tomlctl/src/backlog/target.rs"
line = 13
claim = "the one user outside flow/ imports through the `crate::flow` re-export, not `flow::schema`"

[[source]]
path = "tomlctl/src/review/cells/propose.rs"
line = 55
claim = "`let mut trial = self.cells.to_vec();`, a bundling trial that is no store replay; the same at lines 514 and 583"

[[source]]
path = "tomlctl/src/review/reconcile.rs"
line = 112
claim = "reconcile also tries its change on `let mut trial = current.clone();`"

[[source]]
path = "glimpse/src/view/layers.rs"
line = 597
claim = "a second `format_elapsed`, writing `1h02`, with its own test at line 1068"

[[source]]
path = "glimpse/src/view/activity.rs"
line = 112
claim = "the `format_elapsed` that F245 deletes"

[[source]]
path = "tomlctl/src/design/mod.rs"
line = 338
claim = "design::load tags a read error `Other` here and a parse error `Parse` at line 340"

[[source]]
path = "tomlctl/src/gates_config.rs"
line = 282
claim = "a transient pattern is refused when blank but stored untrimmed; the per-gate list does the same at line 372"

[[source]]
path = "tomlctl/src/review/survey.rs"
line = 66
claim = "survey builds its read flags by hand; it is the part of F449 that is survey's"

[[source]]
path = "tomlctl/src/plan/drop.rs"
line = 24
claim = "`plan milestone drop`, which writes only the task store today"

[[source]]
path = "tomlctl/src/plan/close.rs"
line = 66
claim = "one existing shape for a trouble beside a landed write: `warnings`"

[[source]]
path = "tomlctl/src/review/reconcile.rs"
line = 133
claim = "another existing shape for the same: `owner_errors`"

[[source]]
path = "tomlctl/src/tasks/graph.rs"
line = 84
claim = "`refuse` tags every graph error `Validation`, the unknown id of line 408 included"

[[source]]
path = "tomlctl/src/tasks/closure.rs"
line = 99
claim = "`tasks closure` maps an unknown id through `graph::refuse`"

[[source]]
path = "tomlctl/src/plan/request.rs"
line = 110
claim = "an unknown task is refused as `validation` here"

[[source]]
path = "tomlctl/src/plan/holders.rs"
line = 164
claim = "an unknown requester is refused as `validation` here"
```

## Unactionable points

1. **Tasks 72, 75 and 93, uncallable code: `flow/schema.rs::status_of`.** Their precedents call it (75: extend) from `plan/open.rs`, `plan/approve.rs`, `plan/close.rs`, `plan/commit_paths.rs` and `backlog/target.rs`, together with `set_status` and the `STATUS_*` words. `tomlctl/src/flow/mod.rs:10` declares `mod schema;` with no visibility, so nothing outside `crate::flow` can name the module, and line 18 re-exports `FlowProjection` alone. No task of the milestone holds `flow/mod.rs`. Task 66, which builds the helpers, promises them in `flow/schema.rs` and says nothing of exporting them. What settles it: `tomlctl/src/flow/mod.rs` in task 66's files, with the module made `pub(crate)` or the names re-exported.

2. **Task 80, a worker check that cannot pass.** `! git grep --untracked -qE 'let mut trial = ' -- tomlctl/src/review ':!tomlctl/src/review/store.rs'` also matches `review/cells/propose.rs:55`, `:514` and `:583`. Those are trials of a cell bundling, not of a store write, and are legitimate. Task 80 does not hold propose.rs, and task 79, which does, is not told to touch them. The check also matches `review/reconcile.rs:112`, which task 80 holds, but F449's text there moves only verdict, reproduce, triage and settle. Missing: a pattern that names the replay (`let mut trial = current.clone()`), and whether reconcile moves onto the replay function.

3. **Task 86, a worker check that cannot pass by the steps given.** `! git grep --untracked -qE 'fn (str_width|collapse|format_elapsed)\b' -- glimpse/src` also matches `glimpse/src/view/layers.rs:597`, a second `format_elapsed(age: Duration)` for the agent chip. It writes `1h02`, not `2h06m`, and `chip_and_title_helpers_are_compact` (line 1068) asserts that. F245 names only the copy in activity.rs, and F221 changes only how the chip gets its seconds. The worker would have to decide between giving the chip `fmt::duration`, which changes what it shows, and leaving it and failing the check. Missing: what happens to the chip's format, or a check limited to activity.rs.

4. **Task 71, F366: the given signature cannot do what the sentence asks.** `read_optional_table(path) -> Result<Option<Table>, String>` is to be used in `design::load`, "which keeps the kinds it tags". `design/mod.rs:338` tags a read error `Other` and `:340` a parse error `Parse`, and one `String` error does not say which it was. The finding's own verdict, printed in the view, says "so the helper must keep them apart". Missing: the error type.

5. **Task 71, F365: trimming a transient regex.** The detail has `strings` trim each entry and names "both `transient` lists" as users. Today `gates_config.rs:282` and `:372` refuse a blank pattern but keep the rest untrimmed, and the verdict printed in the view objects that "an edge space is part of the pattern". The plan does not answer it. Missing: one line saying whether the transient lists are trimmed or only checked for blanks.

6. **Task 95, F449 under "Also move": the text is task 80's.** It reads "Move verdict, reproduce, triage and settle onto the replay function ... review/store.rs is here so that the function can be fitted to them", with `review/survey.rs` as the only file. Task 95 holds neither those four verbs nor review/store.rs, and task 80, which does, may run beside it. The finding's edit gives survey only the read flags. Missing: a sentence for survey, such as "build the read flags at survey.rs:66 with `store::read_args`".

7. **Task 99, what the drop does when the backlog cannot be written.** "Decide how from what `print_json_compact` and the other two-store verbs do." The existing verbs do not agree on one shape: `plan close` prints `warnings` (`plan/close.rs:66`) and `review reconcile` prints `owner_errors` (`review/reconcile.rs:133`). The key's name and the exit status are left to the worker, although the engine pages of milestone D will read this output. No accept entry covers the case, so it is also an unproven user-visible behaviour. Missing: the key, the exit status and a driving test.

8. **Task 67, an outcome its files cannot reach.** The outcome says "Every task verb answers an unknown id with `not_found`", and D26 says "from every verb". `tasks closure --task` and `tasks ready --in-flight` answer `validation`, through `tasks/graph.rs:408` and `graph::refuse` (`graph.rs:84`). No task of the milestone holds graph.rs or closure.rs. The accept entry covers only update, remove and show, so the gap would pass. Two more sites stay `validation` with no instruction: `plan/request.rs:110` (held by task 94) and `plan/holders.rs:164` (held by task 77, whose F515 line names only task_check.rs). Missing: either `tasks/graph.rs` and its callers in task 67, or a narrower outcome and decision.

   Observed on the present tree:

   - `tomlctl --error-format json tasks closure --slug reuse-before-copy --task 9999 --up` printed `{"error":{"kind":"validation","message":"no task 9999 in the graph",...}}`
   - `tomlctl --error-format json tasks ready --slug reuse-before-copy --in-flight 9999` printed the same
   - `tomlctl --error-format json tasks show 9999 --slug reuse-before-copy` printed kind `not_found`

## False premises

1. **Task 86, F245:** "it reads `2h 06m` where every other view reads `2h06m`". The agent chip reads `1h02`: `glimpse/src/view/layers.rs:597`, asserted at line 1068. This is what makes point 3 a choice.

## Check commands

- **Forward `git grep` checks, all tasks that have one.** Each was run as written and exited 1 with no output, so each fails today, as a forward check should. Those of tasks 80 and 86 would still fail after the work (points 2 and 3). For the rest, the files matching today are held by the task itself or, for a gate-run check, by another task of the milestone.
- **`tomlctl review reproduce-status --flow reuse-before-copy --milestone C --slug reuse-before-copy --expect gone`** exited 1 and printed `{"ok":false,"expect":"gone","findings":[{"id":"F336","matches":false,"verdict":null},...`. That is expected before the work.
- **`tomlctl review anchor <id> --slug reuse-before-copy`** was run for the 87 findings the tasks give as premises. All exited 0.
- **`cargo nextest` checks** were not run, since they build. No test named in one exists yet in any `.rs` file, so none passes by accident.

## Coverage

- Tasks read: 64 to 99, each worker view and file list, with the text shared by all views (intent, non-goals, design section) read once, in task 64's.
- Code: the symbols the tasks move, delete or call were located by search and their users listed. The passages that decide a point were read. The files were not read whole.
- Reach of the `call` entries was judged by module and item visibility. Only `flow/schema.rs` failed.
- Two tasks that share a file are always ordered by `needs`, computed over the 36 file lists.
- The milestone holds no `ui_states` and no surfaces, so the surface and look rules do not apply. Every task cites `design/direction.md#milestone-c`.
- Not checked: whether each intermediate state compiles, and whether the named tests can be written in the files given. Both need a build or the change itself.
