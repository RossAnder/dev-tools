Verdict: restructure — gate plumbing (narrow/full run scope, base tree, process reap) moves into one tomlctl gate module called by both the verification agent and the orchestrator, and implement's gate.md splits its pass path from its fail path; everything else in this work is an extension of the structure as it stands.

```toml sources
read_at = "2c3bef587bdd23fe1941e58da78365d8990341ca"
dirty = []

[[source]]
path = "tomlctl/src/plan/emit.rs"
line = 324
claim = "owed_commands, the recorder's completeness rule, lives among the emitters and narrows only by whitespace carry"

[[source]]
path = "tomlctl/src/plan/emit.rs"
line = 274
claim = "gate_list builds the full list; --after-round narrows only when every milestone file changed in whitespace alone"

[[source]]
path = "tomlctl/src/plan/run_gate.rs"
line = 115
claim = "a normal gate record must carry a row for every owed command, so a narrow fix-round record is refused"

[[source]]
path = "tomlctl/src/plan/run_gate.rs"
line = 222
claim = "--rerun merges into the round's latest run and never opens a new round"

[[source]]
path = "tomlctl/src/plan/schema.rs"
line = 534
claim = "GateRound has no field saying whether a run was the full list or a narrowed one"

[[source]]
path = "tomlctl/src/plan/dispatch.rs"
line = 52
claim = "`tomlctl plan gate` is already the approval gate, so new gate-runner verbs cannot take that name"

[[source]]
path = "tomlctl/src/plan/worktree.rs"
line = 1
claim = "the existing worktree module is git status reads, not git worktrees"

[[source]]
path = "tomlctl/Cargo.toml"
claim = "windows-sys is already a Windows dependency (Threading feature), so a native process-tree walk adds a feature, not a crate"

[[source]]
path = "claude/skills/implement-v2-engine/references/gate.md"
line = 44
claim = "rerun templates are added by the orchestrator per dispatch and are not stored"

[[source]]
path = "claude/skills/implement-v2-engine/references/gate.md"
line = 74
claim = "a stopped gate's process trees are killed by the orchestrator following a recipe held in verification.md, and locks are left to the project"

[[source]]
path = "claude/skills/implement-v2-engine/references/gate.md"
line = 84
claim = "the base rerun is a hand-made git worktree with hand-linked deps and env files, ids filled into templates by hand"

[[source]]
path = "claude/skills/implement-v2-engine/references/gate.md"
line = 156
claim = "every fix round re-gates the full list unless the whitespace carry applies"

[[source]]
path = "claude/agents/verification.md"
line = 135
claim = "Step 1a runs a command in the foreground under timeout and writes no pid file"

[[source]]
path = "claude/agents/verification.md"
line = 157
claim = "on MSYS a timeout or taskkill on the launch bash misses native descendants; the tree walk is an awk one-liner in prose"

[[source]]
path = "claude/agents/verification.md"
line = 62
claim = "failed-id extraction is a fixed list of runner patterns in extract.sh with no dotnet test pattern"

[[source]]
path = "claude/agents/verification.md"
line = 3
claim = "the verification agent also serves v1 carriers (/implement, /optimise-apply, /review-apply), with no flow slug"

[[source]]
path = "claude/skills/implement-v2-engine/references/run-milestone.md"
line = 258
claim = "the self-edit snapshot enumerates the reference files to read from the snapshot by name"

[[source]]
path = "claude/skills/plan-v2-engine/references/write-and-prove.md"
line = 66
claim = "the plan engine states its own self-edit rule (milestone order after install) and points at the implement snapshot rule"

[[source]]
path = "claude/skills/implement-v2-engine/SKILL.md"
line = 72
claim = "the gate reference is loaded whole for every gate, pass or fail"

[[source]]
path = "claude/skills/implement-v2-engine/SKILL.md"
line = 75
claim = "apply-rows.md and visual.md are already branch-gated references a milestone without them never reads"

[[source]]
path = "claude/skills/implement-v2-engine/references/report.md"
line = 59
claim = "the report is recorded as kinded entries with needs_person, the closing text is printed from those"

[[source]]
path = "glimpse/src/model/plan.rs"
line = 353
claim = "glimpse reads report entries and their needs_person, so the report store shape has an outside reader"

[[source]]
path = "claude/skills/plan-v2-engine/references/approve.md"
line = 47
claim = "approval loops re-check until review_delta is empty, which is the non-converging loop"

[[source]]
path = "tomlctl/src/plan/approve.rs"
line = 221
claim = "plan approve already takes --waive-review-delta with a required reason"

[[source]]
path = "claude/skills/review-v2-engine/references/plan-flow.md"
line = 318
claim = "a re-check can be opened from approval against the review delta"

[[source]]
path = "scripts/shared-blocks.toml"
line = 80
claim = "the two worker bodies share their procedure through a byte-parity shared block"

[[source]]
path = "claude/agents/plan-worker-lite.md"
line = 59
claim = "a worker waits one bounded Bash call for its answer and then parks"

[[source]]
path = "claude/workflows/implement-v2-milestone.js"
line = 39
claim = "the milestone Workflow's return schema and index carry no escalations field"

[[source]]
path = "claude/workflows/review-v2.js"
line = 227
claim = "review-v2's index already carries escalations, the shape the other scripts can copy"

[[source]]
path = "tomlctl/src/tasks/milestones.rs"
line = 21
claim = "WORKER_AGENTS is declared twice, here and in plan/emit.rs"
```

## What the change does to the code as it stands

The future state changes the gate's default. Today a fix round re-gates the whole list (gate.md:156-160) and narrows only when every milestone file changed in whitespace alone (emit.rs:209-249, 290-301). The new rule is the reverse: every fix round runs a narrow list, and the full list runs once at the end. Three pieces of code depend on the old default and have to change together:

1. **The recorder refuses a narrow round.** `plan run gate` without `--rerun` checks that the record has a row for every command `emit::owed_commands` owes (run_gate.rs:115-119, emit.rs:324-341). A narrow fix-round record names only the failed commands' reruns, so `check_complete` refuses it (run_gate.rs:179-197). `--rerun` is no way round this, because it merges into the round's latest run and never opens a new round (run_gate.rs:222-237), and the round count and `gate <id> round <n>` reasons depend on rounds being distinct. The narrow list has to be computed once and used both by `emit gate-list` (to print it) and by `run gate` (to check the record against it). Today that shared rule sits in emit.rs only because it was an emitter's helper.
   *Refuted if* a narrow round can be recorded today by some flag I did not find, or if the round count can be kept while merging narrow runs into one round.
2. **The store cannot tell a narrow pass from the final full gate.** `GateRound` has `round`, `seq`, `outcome`, `commands` and `tree`, and no scope (schema.rs:534-546). Once fix rounds narrow, a passing narrow run must not read as "the gate passed" (finish.md, step 10, decides that in prose). The report's gate lines would also misreport it. That forces a `scope` (full | narrow) on the record.
   *Refuted if* the commit condition can be read from something other than the latest gate run's outcome.
3. **Ids are put into rerun templates by hand in two places.** The `rerun:` template is the orchestrator's to add on each dispatch and is never stored (gate.md:44). The base rerun already fills ids into it by hand, with quoting rules (gate.md:90). A narrow round needs the same fill for every failing command. Unless the template is stored with the gate command, the verb cannot emit the narrow list, and the hand-fill spreads to every fix round.
   *Refuted if* a verb can build the narrow list without a stored template (for example by re-reading `rerun:` lines from a stored blocks file). `run gate` does not keep those lines now.

Process cleanup has the same shape:

4. **A timed-out gate on Windows leaves processes, and no pid exists to find them.** On MSYS a `timeout` or `taskkill` on the launch `bash` misses native descendants (verification.md:157). Step 1a runs short commands in the foreground and writes no `cN.pid` (verification.md:135), so after `EXIT=124` the tree has no handle at all. The tree walk is an awk one-liner in prose (verification.md:160). The orchestrator runs it after a stop (gate.md:74), and the agent would have to run it after a timeout. Two callers, one Windows-specific recipe, no test. gate.md:74 also declares locks "the project's", which contradicts "no lock it took is held".
   *Refuted if* a timed-out Step 1a launch on Git Bash leaves no native child in `tasklist` (for example a `dotnet test` testhost or an MSBuild node).
5. **The base tree is hand-made** (gate.md:84-97): `git worktree add`, then linking `node_modules`, copying env files and removing the tree. The intent already gives this to a tomlctl verb. `plan/worktree.rs` is git status reads (worktree.rs:1-2), not git worktrees, and `tomlctl plan gate` is already the approval gate (dispatch.rs:52). So the new verb needs a home and a name that neither of those takes.

Docs:

6. **gate.md is loaded whole for a passing gate.** Lines 7-74 are the list, the dispatch, the record, held commands and a stopped gate. Lines 76-174 are fix rounds, the base rerun, base routing, the round cap and past-the-last-round. SKILL.md:72 indexes it as one file. This work rewrites most of 76-174 (narrow rounds, flaky needs no base, the base verb), and the "fewer lines per run path" goal falls straight out of splitting at line 75. The engine already does this for apply rows and visual passes (SKILL.md:75-76).
7. **The self-edit snapshot enumerates files** (run-milestone.md:258). Any reference split breaks that list. The new shared orchestrator skill lives outside `references/`, so a milestone editing it changes procedure mid-run, which contradicts "runs to the end on the engine it started with". The rule is also stated twice, once in plan-v2 (write-and-prove.md:66) and once in implement (run-milestone.md:244-262).

## The drafted structure

### tomlctl: one gate module

Move the gate code out of `plan/emit.rs` into a new `tomlctl/src/plan/gate/` module:

- `gate/list.rs`: `gate_sets`, `whitespace_round`, `split_carried` and `owed_commands`, moved from emit.rs:209-470. It gains `narrow_list(plan, tasks, milestone, after_round)`, which returns each failing command of round `after_round`'s latest run with its stored rerun template filled with its `failed_ids` (or the whole command when it has no template or an id holds `'`), plus the gate-owned accept checks of that round's fix rows. `emit gate-list` gains `--narrow <n>`. `owed_commands` takes the scope, so `run gate --narrow` checks the record against exactly the narrow list. The whitespace carry stays, and applies only to full runs: a lint-only, whitespace-only fix still saves re-running the passed commands at the final full gate.
- `gate/record.rs` (today's run_gate.rs) and `gate/blocks.rs` (today's gate_blocks.rs) move unchanged, except that a run records `scope`.
- `schema.rs`: `GateRound.scope` (full | narrow; omitted, and read as full, on old rows). The milestone gate entries also gain an optional `rerun` template, written at plan time when the plan has one. This replaces the per-dispatch hand-added `rerun:` of gate.md:44 and the hand-fill of gate.md:90.

### tomlctl: a slug-free gate runner family

Add a new top-level `tomlctl gate` family, separate from `plan`, because the verification agent also serves v1 carriers that have no flow slug (verification.md:3):

- `tomlctl gate reap --run-dir <D>`: for each `cN.pid` with no `cN.exit`, kill the process tree, using a native Toolhelp walk on Windows (windows-sys is already a dependency) and the session kill on POSIX. Then confirm by pid and print the pids killed and any survivors. The verification agent calls it after every `timeout`. The orchestrator calls it after a stopped dispatch, in place of gate.md:74's recipe. Step 1a also writes `cN.pid`, so foreground timeouts are reachable.
- `tomlctl gate base add|remove --at <dir> --rev HEAD`: owns the base tree. It creates a detached worktree with long paths and checkout CRLF settings passed as `-c` options on the command, links dependency directories, copies the untracked env files the gate list names, and always removes the tree (`remove` is idempotent, so a stopped run still cleans up). The base rerun in gate.md then becomes one verb call around the narrow list, which `emit gate-list --narrow` already builds, run in that tree.
- The dotnet failed-test pattern stays an extract.sh line (verification.md:62-67). Moving id extraction into Rust is not forced: the recorder already reads the `.ids` file the agent leaves.

### Engine docs

- **Split gate.md.** `gate.md` keeps the list, dispatch, record, held commands, and stop/timeout (now `gate reap`). A new `gate-fix.md` holds narrow rounds, flaky-means-no-base, the base rerun through `gate base`, base routing, the cap and past-the-last-round. SKILL.md:72 indexes `gate-fix.md` as read only when a block fails. The baseline count for a passing gate is gate.md's 174 lines, of which about 99 move out.
- **One self-edit rule.** It lives in the implement engine's SKILL.md Rules, and plan-v2's write-and-prove.md:66 links to it instead of restating it. The snapshot copies every file under `references/` plus the shared orchestrator skill's directory, and says "read every engine reference from the snapshot" rather than naming files (run-milestone.md:258). Whether a saved Workflow script (claude/workflows) can be launched from a snapshot is unobserved. Settle it with one launch of a copied script by path before the rule promises the Workflow is covered.
- **The shared orchestrator skill** is a new skill, linked from all four engine SKILL.md files the way the `tomlctl` skill is ("invoke before the first ..."). It owns picker form and report frame. The 40 `AskUserQuestion` lines across 18 engine files (counted with `rg -c AskUserQuestion claude/skills/*-v2-engine`) keep only each question's content. The report reshape is print order only. "Needs you" and "decided for you" are already the `needs_person` split on recorded entries (report.md:59 onward). `ReportKind` and the stored shape stay as they are, because glimpse reads them (glimpse/src/model/plan.rs:353).

## Where the present structure holds

- **Plan review convergence.** The loop is approve.md:47, "Repeat until `review_delta` is empty", together with re-checks opened from approval (plan-flow.md:318). The waiver verb already exists with a required reason (approve.rs:221). "At most one re-check, then waive with the Approve label as the reason" is a prose edit in approve.md and plan-flow.md section 10. *Refuted if* `plan stage` or `plan approve` refuses a waived delta after a re-check.
- **Worker edits.** These are: wait for the answer, never park on a write the orchestrator can make, AGENTS.md (plan-worker-lite.md:87) and summary-first notes. They land once in the `plan-worker-procedure` shared block and are parity-checked across both bodies (scripts/shared-blocks.toml:80). No new seam is needed.
- **Workflow escalations.** Each script adds an `escalations` field to its index. review-v2.js:227 is the shape to copy, and implement-v2-milestone.js:39 lacks it. This is a per-script extension.
- **Missing worker agent types.** This is a pre-flight check in run-milestone.md section 1, before the Workflow launch. `WORKER_AGENTS` is duplicated (emit.rs:35, tasks/milestones.rs:21). That is worth sharing if a verb lists them, but it is not forced.
- **CI steps as gates, AGENTS.md constraints, /apply-v2 defaults, flow-store tracking once, ui-capture geometry and render widths.** Each lands in one existing file or verb, and I found no edit that crosses a module.

Coverage: read in full: implement-v2-engine SKILL.md, references/gate.md, finish.md, questions.md, report.md; claude/workflows/implement-v2-milestone.js; verification.md lines 1-202. Read in part: emit.rs 180-410, run_gate.rs 60-259, schema.rs gate and report structs, approve.rs 205-235, plan-flow.md 158-407, approve.md 40-98, write-and-prove.md 60-72, run-milestone.md 240-262, plan/mod.rs, plan/dispatch.rs, worktree.rs 1-60, shared-blocks.toml, plus the heading map of every large engine reference. Alternatives ruled out:
- Porting the whole verification runner into Rust: only reap and base need determinism, and extraction already round-trips through `.ids`.
- Changing `ReportKind` for the new report frame: glimpse reads it, and `needs_person` already carries the split.
- Deleting the whitespace carry: it still saves the final full gate after a whitespace-only lint fix.
- Merging the two worker bodies: the shared-block parity already de-duplicates them.
- Putting the new verbs under `plan gate`: that name is taken by the approval gate.
