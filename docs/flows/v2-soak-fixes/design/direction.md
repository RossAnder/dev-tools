# Direction

## Overarching

Seams first, then features, then prose. The soak's 54 findings land in three milestones. Milestone A builds the four seams that the soak fixes would otherwise edit in two or three places each, and lands the tomlctl quick wins beside them. Milestone B builds every tomlctl feature on those seams and installs the binary. Milestone C rewrites the engines, Workflow scripts, agent bodies and dialogue rule against that installed binary.

What it optimises for:
- **Gate time spent only on unproved work.** Credit, proofs and narrow closes are preferred to reruns, but never at the cost of a wrong verdict. When attribution is in doubt, the command stays unchecked and is not blamed.
- **Correct attribution on every stack the soak ran:** cargo/nextest, dotnet VSTest and MTP, vitest and bun, and pytest.
- **No improvisation:** every situation the soak's orchestrators improvised gets a written procedure, or a verb that makes the situation mechanical.
- **Consumers poll files, not sessions.** Progress for a gate and for a milestone is a documented JSON file with a shared envelope, so glimpse or a Claude Code mod can display it without asking Claude.

What it gives up:
- No history for untracked flow stores: they are local only, with no backup ref.
- The drain takes effect at the next worker return, not instantly.
- The closing full run is skipped on a covered narrow pass. A fix row that breaks a test that passed earlier is then caught by the next milestone's gate, not this one's.

Every task must stay consistent with these:
- Write a fixture or test that replays the soak's failure shape, so the old behaviour fails it.
- Never widen what a gate proves. A milestone still commits only on a passing or user-accepted gate.
- Keep run-list free of flow-store reads. The plan side computes what the runner needs, such as `expected_s`, and passes it in through `list.toml`; `--resume` reads only the prior run directory.
- Keep the v2-only stance: no v1 carrier compatibility.
- Never print a store field or verb name in a question to the user.

## Milestone A

A builds the seams and lands the fixes that do not depend on the new behaviour.

**The seams:**
- `gate::run_dir` owns `list.toml`, the outcome vocabulary, `result.json` and the id files, with typed readers and writers. `plan/gate/run_dir.rs` and `plan/gate/record.rs` call it rather than parsing with their own codecs.
- `plan task-check` writes its own `task-result.json`, typed as `TaskResult` and read through one function.
- `runner::path_scope` replaces the two copies of `scope_dir`, `workspace_root` and `join_rel`, and knows cargo and `package.json` workspaces.
- `flow::tracking` owns the tracking mode, the runs root and the lock directory, both self-ignoring ([tracking.md](tracking.md)).

Each seam keeps behaviour identical except where its task says otherwise, and the existing suite is its proof.

**The quick wins:**
- commit-paths
- audit
- tasks, backlog, review and output-shaping papercuts
- plan check of index-changing git commands
- drift's ancestor check
- `milestone add --before`
- the base `--at` separator

## Milestone B

B makes the runner and the plan side behave as the brief's gate and progress outcomes say, all on A's seams:
- incremental results, resume and progress
- transients and retries
- rerun budget
- dotnet reports, flakiness and proofs
- multi-runner wrappers
- rerun de-duplication
- narrow-list ownership and build carry-over
- base attribution
- the closing-run rule and accepting a narrow run
- the bun base tree
- task-check coverage
- the milestone progress feed and drain request
- untracked mode in approve, commit-paths, report, stage and the gates config
- review wave-result input

Every new verb or flag lands with its flag table in `claude/skills/tomlctl/references/`, which the dispatch tests check. B ends by installing tomlctl and glimpse.

## Milestone C

C changes only text and scripts the harness runs:
- the engines' references
- the saved Workflow scripts and their tests
- the worker and inspector agents
- `v2-dialogue`
- `backlog-capture`
- the carriers' capability lists

It names only verbs and flags that B installed. Each procedure states the situation in the words an orchestrator meets it in, then the verbs to run. A procedure that needs no new verb still goes in the reference where that situation arises, so the orchestrator finds it at the step it is on. The reference-size cut moves conditional sections into their own files behind an explicit trigger, and drops no rule.
