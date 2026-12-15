Verdict: not as written; 5 points stop a worker (tasks 86, 87, 88, 113, 114) and 3 claims are false, while tasks 85, 110, 111, 112, 116 and 117 can be carried out as they stand and 115 needs one sentence settled.

```toml sources
read_at = "41d12aaf6ea952066ca8e204660c2fd5292c8f79"
dirty = []

[[source]]
path = "tomlctl/src/sweep.rs"
line = 476
claim = "the default-exclude unit test lives in the file whose accept check forbids the string docs/plans"

[[source]]
path = "tomlctl/src/output.rs"
line = 1424
claim = "the dry-run envelope reads MutationPlan.skipped through plan.skipped.len()"

[[source]]
path = "tomlctl/src/backlog/add.rs"
line = 751
claim = "preview_plan pushes a SkippedRow per skipped row"

[[source]]
path = "tomlctl/src/items/mod.rs"
line = 1218
claim = "navigate_finds_nested_value asserts the review-ledger path of the context fixture"

[[source]]
path = "tomlctl/src/tasks/check.rs"
line = 208
claim = "a source comment cites docs/ideas/plan-flow-mechanical-verification.md, which task 86 deletes"

[[source]]
path = "scripts/link-claude.sh"
line = 25
claim = "one run handles one config dir, CLAUDE_CONFIG_DIR or else the default"

[[source]]
path = "docs/ideas/v2-pipeline.md"
line = 219
claim = "the doc cites docs/flows/glimpse-v2-visibility/ as the record of where a design was built"

[[source]]
path = "glimpse/src/theme.rs"
line = 221
claim = "deferral_badge is declared here and set at line 368, and read nowhere"

[[source]]
path = "glimpse/src/view/layers.rs"
line = 23
claim = "the TaskStatus import is used only by the test module, at lines 755 and 796"

[[source]]
path = "claude/skills/implement-engine/references/finish.md"
line = 46
claim = "deletions are staged by the orchestrator at the milestone commit, after the rows are done"
```

## Unactionable

1. **Task 113, the constraint and the first accept check contradict each other.** The constraint says "Add one assertion to the unit test: a file under docs/plans/ is now swept". That unit test is in `tomlctl/src/sweep.rs` (`an_excluded_glob_keeps_its_files_out_of_the_hits`, writing the file at line 476). The first accept check requires `! rg -q 'docs/plans'` over `tomlctl/src/sweep.rs` and `tomlctl/tests/sweep.rs`, among others. Writing the assertion fails the check. The third accept check's claim, "reports one under docs/plans", needs the same assertion. Missing: which one gives way. Limiting the first check to the default list, the help and the references would settle it.

2. **Task 87, the third accept check cannot pass when its worker runs it.** It requires `test -z "$(git ls-files docs | grep -i lumina)"`. `git ls-files` reads the index. Task 117 deletes the documents with `rm` and leaves staging to the orchestrator, which stages at the milestone commit, after every row is done (`finish.md:46`). In a scratch repository with one tracked file removed by `rm`, `git ls-files` still listed it, while `git grep` did not. So nine paths will still be listed, the task's own instruction then says "Return failed, naming each file:line", and there is nothing to fix. A check of the working tree, such as `find docs -iname '*lumina*'`, would discriminate.

3. **Task 88, one run of the link script cannot meet the second accept check.** The action says "run bash scripts/link-claude.sh so it prunes the six config-dir links". The script works on one config dir (`link-claude.sh:25`). Here `CLAUDE_CONFIG_DIR` names a second dir, and both it and `$HOME/.claude` hold the six links. The accept check tests both dirs. Missing: that the script must run twice, the second time with `CLAUDE_CONFIG_DIR="$HOME/.claude"`. Also unsaid: with `CLAUDE_CONFIG_DIR` as set here the script already exits 1, because two theme links (`themes/eggshell.json`, `themes/eggshell-light.json`) point elsewhere and are refused. A worker cannot tell from the task that this exit is expected.

4. **Task 114, what `MutationPlan.skipped` becomes is left open.** The detail says "remove the type and MutationPlan's `skipped` if nothing reads it, and the push with it". Something reads it: `tomlctl/src/output.rs:1424` prints `plan.skipped.len()` in the dry-run envelope, and the constraint says add-many's output does not change. The accept check still requires `SkippedRow` gone from `tomlctl/src`. So the field must stay with another element type, and the task does not name one. A plain count would also need edits to `output.rs` (lines 1424, 2396 and 2416), which is not in the task's files. A `Vec` of ids or row numbers would leave that file alone.

5. **Task 86, the pipeline doc's check forbids a path the doc needs.** The check is `! rg -q '\-v2\b|...' docs/ideas/pipeline.md`. The pattern matches the historical flow slug in `docs/flows/glimpse-v2-visibility/`, which the source doc cites at lines 4, 14, 26 and 219, the last as "where it was built". The detail says "Keep every recorded decision and measurement", and the non-goals say historical slugs are not renamed. Missing: whether to drop those citations or exempt the slug in the check.

## False premises

1. **Task 115: "deferral_badge's comment names the execution record; say what draws it today."** Nothing draws it. `rg -n deferral_badge glimpse/src` prints only the field (`theme.rs:221`) and its initialiser (`theme.rs:368`). The worker has to choose between deleting the field and inventing a comment. Clippy would probably not report it, since `Theme` derives `PartialEq`, which reads every field. For the same reason the `severity_*` fields should not become new warnings when `severity()` goes; only the gate's clippy run settles that.

2. **Task 88: "the six config-dir links the deletion leaves dangling".** There are twelve, six in each of two config dirs: `find` over both dirs with `-maxdepth 2 -lname '*v2*'` listed twelve.

3. **Task 86, decision D40's evidence: "only historical flow notes cite the old names".** `tomlctl/src/tasks/check.rs:208-209` cites `docs/ideas/plan-flow-mechanical-verification.md`, which this task deletes. No task of the milestone holds `check.rs`, and no accept check would catch the dangling citation.

## Check commands

Run from the repository root on the present tree. "Fails" here is the expected result for a forward check whose change is not made yet.

| Task | Check | Result |
|---|---|---|
| 85 | cut verbs and flags in the README | fails, about 60 matching lines |
| 85 | v1 and v2 vocabulary in the README | fails, 21 matching lines |
| 85 | `test ! -e tomlctl/.gitattributes` | fails |
| 86 | Amp port plan names; `open-and-challenge.md` cites `planning.md` | both fail |
| 87 | vocabulary sweep | fails; every file it lists is in some task's `files`, so no hit is unowned |
| 87 | dangling links under `$HOME/.claude` | passes today, since the targets still exist |
| 87 | no lumina outside the record | fails on 117's documents, `claude-doctor-findings` (86) and `statusline/CLAUDE.md` (110); see point 2 for the index half |
| 87 | README says it has landed | fails |
| 88 | no `*v2*` under `claude/workflows` | fails |
| 110 | checkpoint; lumina in `statusline/CLAUDE.md` | both fail |
| 111 | no v1 store name | fails in all six files |
| 112 | plain wording; module renamed | both fail |
| 113 | no `docs/plans` | fails; see point 1 |
| 114 | unused helpers; cut names; lumina in the help | all fail |
| 115 | v1 and v2 names; unused methods | both fail |
| 116 | stale rules; gate exempts `docs/flows` | both fail |
| 116 | `bash scripts/doc-diff-gate.sh --self-test` | passes: "OK (17 patterns fire, 10 negative controls clean, ...)" |
| 117 | nine documents in the archive | fails, 0 there; the nine tracked documents here match the count |

## Smaller traps, not counted

- Task 114: the `items/mod.rs` fixture "loses its v1 artifact keys where the test does not turn on them", but `navigate_finds_nested_value` (line 1218) does turn on one, and the accept check forbids its value. The check decides: the test's nested key has to change too.
- Task 115: `TaskStatus` in `view/layers.rs:23` is unused only outside tests. Lines 755 and 796 use it through `use super::*`, so the import moves into the test module rather than going.

## Coverage

Read the worker views and file lists of tasks 85, 86, 87, 88, 110, 111, 112, 113, 114, 115, 116 and 117. Every task cites `design/direction.md#milestone-f` and its spec follows that section. No UI look choice is left open: the one visible string (task 115) is given word for word and has a driving test.

Read in part: the files behind each claim above, `tomlctl/src/io.rs`, `tomlctl/src/store_guard.rs`, `tomlctl/src/convert.rs`, `tomlctl/tests/integration.rs`, `tomlctl/tests/store_guard.rs`, `tomlctl/tests/plan_open.rs`, `.gitignore`, `.gitattributes`, `docs/design/` and `docs/ideas/`. The tomlctl README was read through searches, not whole, and its verbs were not each compared with `--help`.

Not checked, because each needs a build: every `cargo nextest`, `cargo test` and `cargo clippy` accept check, and so the clippy sites the tasks name by line. No cached clippy output was found to read instead. The milestone's clippy gate would settle them.
