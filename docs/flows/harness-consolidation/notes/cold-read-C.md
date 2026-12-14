Verdict: a worker could not carry milestone C out as written: 3 unactionable points (tasks 41, 42 and 48), 0 false premises.

```toml sources
read_at = "86f3e39f52ed4e788c854f094a322032594d8ce6"
dirty = [".claude/gates.toml", ".claude/flows/harness-consolidation/tasks.toml"]

[[source]]
path = "tomlctl/src/cli/dispatch/tests/finding_classes.rs"
line = 28
claim = "PROSE lists claude/commands/review-plan.md, which task 41 deletes"

[[source]]
path = "tomlctl/src/cli/dispatch/tests/finding_classes.rs"
line = 514
claim = "prose_class_names_exist_in_the_source pushes '<doc>: not readable' for a missing PROSE file and asserts the list is empty"

[[source]]
path = ".claude/gates.toml"
line = 43
claim = "the dispatch-tests files form (cargo test --lib -- cli::dispatch::tests) covers claude/**/*.md and tomlctl/src/**"

[[source]]
path = ".claude/flows/harness-consolidation/tasks.toml"
line = 2350
claim = "milestone C gates include bash scripts/gate-stamp.sh run dispatch-tests"

[[source]]
path = "tomlctl/src/cli/dispatch/tests/skills.rs"
line = 1252
claim = "skill_markdown_links_resolve fails on any relative link under claude/skills that points at a missing path"

[[source]]
path = "claude/skills/tomlctl/SKILL.md"
line = 49
claim = "links ../../agents/flow-bootstrap.md, which task 42 deletes and task 52 (no needs relation to 42) removes"

[[source]]
path = "docs/ideas/consolidation/survey-2-agents-infra.md"
line = 189
claim = "plan-review-lead's survey items are renames plus the open question on its ledger: correlation key"

[[source]]
path = "scripts/shared-blocks.toml"
line = 158
claim = "review-v2-store-writer is carried by the seven agents task 48 lists; plan-review-lead is not a carrier"

[[source]]
path = "tomlctl/src/cli/dispatch/tests/skills.rs"
line = 408
claim = "blocks_verify_reproduces_shell_hashes pins the forbidden-working-tree-ops hash (const at :545); task 1 moves it to blocks.rs"
```

## Unactionable

1. **Task 41: its own task check fails, and the fix is in a file it may not touch.** The action deletes `claude/commands/review-plan.md`. `finding_classes.rs:28` lists that file in `PROSE`, and `prose_class_names_exist_in_the_source` (`finding_classes.rs:514-525`) records `claude/commands/review-plan.md: not readable` and fails its assert. Milestone C gates on `dispatch-tests` (`tasks.toml:2350-2355`). The files form of that gate (`.claude/gates.toml:43-52`) matches both the deleted `.md` files and `carriers.rs`, so `tomlctl plan task-check --task 41` runs `cli::dispatch::tests` and exits 1. The `PROSE` edit belongs to task 42, which needs 41, and the constraint "Touch no file outside this task's files" rules out the edit here. Until task 42 lands, the same failing test also hits the check of every other C task that touches `claude/**/*.md` or `tomlctl/src/**`, which is tasks 44, 45 and 47–52 if they run in that window. Missing: either `finding_classes.rs` in task 41's files with the `review-plan.md` row dropped there, or a stated rule that this failure is expected. This is the same shape the review already fixed for tasks 15, 16 and 32.

2. **Task 42: its check depends on task 52, but the plan never orders the two.** Task 42 deletes `claude/agents/flow-bootstrap.md`. `claude/skills/tomlctl/SKILL.md:49` still links `../../agents/flow-bootstrap.md`, and `skill_markdown_links_resolve` (`skills.rs:1251-1287`) fails on that broken link. Task 42's files include `skills.rs` and `finding_classes.rs`, so its task check runs `cli::dispatch::tests`. Task 52 removes the link, but 52 has no Needs and 42 needs only 41. The rolling pool can therefore finish 42 before 52, and 42's check then fails on a file it does not own. Missing: `Needs: 52` on task 42, or the link removal folded into 42. No other kept skill links to a cut skill, check or command; I checked with `rg` over `claude/skills`.

3. **Task 48: the action names `plan-review-lead`, but its files leave it out.** The action says to "remove the remaining v1 mentions survey-2 lists for ... plan-review-lead", and the accept check greps `claude/agents/plan-review-lead.md`. That file is not in task 48's files, and the constraint forbids touching it. The survey-2 section on it (`survey-2-agents-infra.md:189-194`) lists only renames, which the detail says to skip, plus `:26 ledger:`, the agent-correlation key, which it marks as an open cross-area question. The worker has to guess whether that key is a "v1 mention" to remove, and whether it may edit the file at all. Missing: a line saying `plan-review-lead` needs no change in C, or the file and the `ledger:` decision added to the task. Today the accept check passes for that file with no edit.

## False premises

None. The files, symbols and line references all check out against HEAD, with one forward reference:
- `carriers.rs` and `blocks.rs` do not exist at HEAD. Task 1 (milestone A) creates both, and `tasks.toml:38-46` file-notes them `(new)`, so this is not a false premise.
- The nine v1 command rows are at `skills.rs:1525-1621`, inside `carrier_invokes_required_skills`.
- The four blocks task 44 edits are carried only by `implement-deep` and `implement-lite` (`shared-blocks.toml`).
- Every accept-check hit in the implement and research agents falls inside text the owning task may edit.
- `backlog-capture/SKILL.md:103,109,126-135` holds the `cheap-in-file` text task 44 names. The second policy paragraph starts "Mint instead", not "A `cheap-in-file` line...", but it is the only other paragraph that names the field, so the target is clear.
- `codebase-review.md:38` holds the 'its own ledger or plan record' line.
- `documentation-conventions/SKILL.md:3` and `documentation-conventions.toml.example:62` hold the text task 51 replaces.
- `tomlctl/SKILL.md:49` and `:70` are task 52's targets. Line 50 (envelope build) has to stay, and its accept check allows that.
- The `skill_states_the_enforced_contract` helpers task 42 names are at `skills.rs:680-800`. `quoted` has other callers (`:550`, `:612`, `:1097`, `:1350`, `:1409`), and the task's "whichever of them nothing else calls" covers that.
- The survey-1 and survey-2 work lists are at `docs/ideas/consolidation/survey-{1,2}-*.md`, which the Intent's folder reference makes findable.

## Check commands (run at 86f3e39f)

All the read-only accept checks exit non-zero on the present tree, so each one fails before its change is made:
- 41 `for f in ...; do test ! -e claude/commands/$f.md || exit 1; done` printed nothing, exit 1.
- 42 `test "$(ls -d claude/skills/flow-contract-* | wc -l)" -eq 3 && ...` printed nothing, exit 1 (17 dirs today).
- 44a `! rg -q '/implement Phase|...|cheap-in-file' implement-{deep,lite}.md` exit 1.
- 45a `! rg -q '/review Agent|...|ledger' research-{deep,lite}.md` exit 1.
- 45b, the guard `bash scripts/verify-shared-blocks.sh`, printed `shared-block parity: OK` with exit 0, as a guard should.
- 46 compound check exit 1.
- 47 `! rg -q ... verification.md` exit 1 (`:45` "v2 gate").
- 48 compound check exit 1 (the store-writer block's `import-plan` in seven carriers).
- 49 `! rg -qi 'ledger|lumina' ...` exit 1.
- 50 `! rg -q '/tdd|...' ...` exit 1.
- 51 `! rg -q 'plan-output-format|docs/plans' ...` exit 1.
- 52 `! grep -q 'agents/flow-bootstrap.md' ...` exit 1.

Not run: task 44's gate check, `bash scripts/verify-shared-blocks.sh && cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests::blocks`. It needs a crate build, so it is left to the orchestrator. Its filter matches no test at HEAD, where the hash tests live under `cli::dispatch::tests::skills::`. It starts matching only once task 1 has created the `blocks` module, which milestone A does.

## Coverage

I read the worker view and the files list for tasks 41, 42, 44, 45, 46, 47, 48, 49, 50, 51 and 52. I checked their premises against:
- `finding_classes.rs`, `skills.rs` (carrier table, hash test, link test, helpers), `.claude/gates.toml`, the milestone C record in `tasks.toml` and `scripts/shared-blocks.toml`
- the implement, research, plan-worker, plan-investigator, verification and review agents
- `backlog-capture`, `research-methods`, `backlog-clear`, `test-author`, `documentation-conventions`, `tomlctl/SKILL.md` and `references/flow.md`
- survey-2's agent and shared-blocks sections, and `design/direction.md#milestone-c`, which every task cites

Not checked:
- whether milestones A and B land the prerequisites C assumes (task 1's split; tasks 15, 16, 17, 23 and 32 dropping the pins and references to cut skills and checks)
- any cargo test or clippy run
