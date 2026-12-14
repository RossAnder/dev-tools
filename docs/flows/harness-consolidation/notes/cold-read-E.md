Verdict: not as written. Five points stop milestone E: task 69 cannot compile inside its file list, task 68 leaves the refusal's hook point unsettled, task 73 lacks the decisions it cites, tasks 77 and 78 are missing ordering edges, and tasks 69 and 70 run task checks the plan already knows will fail. There are no false premises.

```toml sources
read_at = "b4db80d475fbd8d7b4a5e52bb82cbb3b79f5a00d"
dirty = [".claude/flows/harness-consolidation/tasks.toml"]

[[source]]
path = "tomlctl/src/tasks/schema.rs"
line = 537
claim = "TaskRow holds phase, phase_depth, heading_depth, deps_note and acceptance, which task 69 drops"

[[source]]
path = "tomlctl/src/plan/request.rs"
line = 285
claim = "production code reads row.acceptance; the file is in neither task 69's nor task 70's list, and task 96 changes only names"

[[source]]
path = "tomlctl/src/plan/view.rs"
line = 832
claim = "production code reads row.deps_note (832) and row.acceptance (835); the file is not in task 69's list"

[[source]]
path = "tomlctl/src/plan/drift.rs"
line = 603
claim = "a test constructs TaskRow with phase_depth, heading_depth and deps_note, outside task 69's files; holders.rs:276, lane.rs:702, tasks/closure.rs:132, edges.rs:155, list.rs:127 and milestones.rs:272 do the same"

[[source]]
path = "tomlctl/src/io.rs"
line = 1774
claim = "repo_or_cwd_root is the one root resolver for every verb, cached in a OnceLock"

[[source]]
path = "tomlctl/src/tasks/store.rs"
line = 43
claim = "the tasks store resolves its root itself, outside task 68's files"

[[source]]
path = "tomlctl/src/review/store.rs"
line = 1228
claim = "the review store resolves its root itself, outside task 68's files"

[[source]]
path = "tomlctl/src/flow/active.rs"
line = 205
claim = "the registry resolves its root itself, outside task 68's files"

[[source]]
path = "tomlctl/src/cli/dispatch/tests/carriers.rs"
line = 276
claim = "carrier_invokes_required_skills fails when a skill named in its table has no SKILL.md"

[[source]]
path = "tomlctl/src/cli/dispatch/tests/carrier_capabilities.rs"
line = 28
claim = "every name in a carrier's --require list must be in FEATURES"

[[source]]
path = "tomlctl/src/cli/types/mod.rs"
line = 150
claim = "FEATURES holds tasks_ready_checkpoint until task 70 renames it"

[[source]]
path = "tomlctl/src/cli/dispatch/tests/finding_classes.rs"
line = 16
claim = "the finding-class tables in tasks.md and the task-store skill are held to the source classes as a set"

[[source]]
path = "claude/skills/tomlctl/references/tasks.md"
line = 302
claim = "documents the checkpoint/* and policy/* classes that tasks 69 and 70 remove from source"

[[source]]
path = ".claude/gates.toml"
line = 38
claim = "the dispatch-tests files form runs on any task touching tomlctl/src/** or claude/**/*.md, and workspace-clippy on any .rs task"

[[source]]
path = ".claude/flows/harness-consolidation/tasks.toml"
line = 3566
claim = "milestone E's gates include dispatch-tests, workspace-clippy and verify-shared-blocks"

[[source]]
path = "scripts/shared-blocks.toml"
line = 130
claim = "plan-v2-note-writer and review-v2-store-writer are carried only by claude/agents files"
```

## Unactionable

1. **Task 69: the field strip cannot compile inside the task's files.**
   - The Detail drops the row fields phase, phase_depth, heading_depth, deps_note and acceptance (`tomlctl/src/tasks/schema.rs:537-546`).
   - Those fields are also read outside the 16 files task 69 lists:
     - `plan/request.rs:285` reads `row.acceptance` in production code.
     - `plan/view.rs:832` and `:835` read `row.deps_note` and `row.acceptance` in production code.
     - These test modules build a `TaskRow` with the fields: `plan/drift.rs:603`, `plan/holders.rs:276`, `plan/lane.rs:702`, `tasks/closure.rs:132`, `tasks/edges.rs:155`, `tasks/list.rs:127` and `tasks/milestones.rs:272`.
   - The constraint "Touch no file outside this task's files" forbids fixing any of them. The crate stops compiling, so neither the workspace-clippy task check nor the gate's `cargo test --lib -- tasks::` can pass.
   - Most of those files belong to task 70, which needs 69. `plan/request.rs` belongs only to task 96, which changes names alone and never drops the `acceptance` read. No task removes it.
   - Missing: add these files to task 69's list, or say that 69 keeps the fields in memory and only stops reading and writing them. Then name the task that removes `request.rs:285`.

2. **Task 68: where the refusal hooks in is left open.**
   - The Detail says to "Call it once per process where a verb resolves the repo root for a verb-owned store (cache the verdict beside the root in io.rs)".
   - Every verb resolves its root through the one function `io::repo_or_cwd_root` (`io.rs:1774`), and 62 files call it. That includes the config reads and the gate, json and sweep verbs, which decision D36 says must never refuse.
   - The places where a verb-owned store resolves its root are outside task 68's files: `tasks/store.rs:43`, `review/store.rs:1228`, `flow/active.rs:205` and the four other calls in that file, `plan/store.rs:41`, and the `backlog/*` calls.
   - So the worker has to invent a choke point inside `io.rs`, for example a path-based check in the read and write helpers. The plan does not settle which one.
   - That choice also decides whether task 72's `migrate_support` (which may touch only `lib.rs` and `migrate_support.rs`) can get past the refusal. Task 72 states that it skips the refusal but owns no `io.rs` change that would let it.
   - Missing: name the `io.rs` function or functions the check goes into, or add the store modules to the file list.

3. **Task 73: the decisions it cites are not in its view.**
   - The Detail reads "notes/migration-inventory.md; decisions D5, D6, D7 and D35".
   - The view carries only D7 in full. D5 and D35 appear only as one-line "reaching this task through task 74" pointers with no text, and D6 is absent.
   - The task must "sort flows into v1 and v2" and report "what it would discard", which is D5's rule. Neither the v1/v2 classification rule nor the discard set is stated in the view.
   - A worker has to reconstruct them from `notes/migration-inventory.md` and the README. Per the cold-read rule I did not read that note, so I cannot say whether it settles them.
   - Missing: bind D5, D6 and D35 to task 73, or state the classification rule in its Detail.

4. **Tasks 77 and 78 lack ordering edges.**
   - `carriers.rs:276` (`carrier_invokes_required_skills`) fails whenever a skill named in its table has no `SKILL.md`.
   - Task 78 moves the skill directories but does not edit `carriers.rs`. Task 77 rewrites the table in `carriers.rs` to the new skill names but does not move the directories. Task 77 needs 16 and 91, task 78 needs 16 and 56, and neither needs the other.
   - Whichever lands first fails the dispatch-tests task check until the other lands.
   - Task 77 also writes `tasks_ready_milestone` into the `--require` lists. `carrier_capabilities` checks those lists against `FEATURES` (`cli/types/mod.rs:150` still holds `tasks_ready_checkpoint`). Task 77 does not need 70, so it fails whenever it runs before 70.
   - Missing: 77 needs 70 and 78, or 77 and 78 are made coupled.

5. **Tasks 69 and 70: the view says nothing about task checks the plan knows will be red.**
   - Milestone E's gates include dispatch-tests (`tasks.toml:3566`), and its files form runs on any `tomlctl/src/**` task (`.claude/gates.toml:38`).
   - `finding_classes` compares the documented and emitted class sets in both directions. Task 69 removes the `policy/*` classes and task 70 renames the `checkpoint/*` ones, but the documentation keeps them until task 83 and the `flow-contract-task-store` skill sweep (task 107) land: `claude/skills/tomlctl/references/tasks.md:302-308` and `flow-contract-task-store/SKILL.md:266`.
   - Task 70's flag rename also leaves `--checkpoint` documented while the CLI drops it, which `command_lint` refuses.
   - D26 shows the planner knows this. The workers' views do not say the red is expected, nor whether to mark the task done, failed or parked.
   - Missing: one sentence in 69 and 70 naming the expected `finding_classes` and `command_lint` failures and how to record them.

## False premises

None.

Minor points, not counted:
- Several task files are labelled `edit` but do not exist yet: `tomlctl/tests/layout_stamp.rs`, `tomlctl/src/migrate_support.rs`, `xtask/src/migrate/*`, `xtask/tests/*`, the plain-named commands, skills and Workflows, and `themes/claude/kanso-zen.json`. Each Action makes clear they are created or moved.
- Task 80 does not name the new block names. Dropping `-v2` (`plan-note-writer`, `review-store-writer`) is the evident convention.
- Task 81's accept runs the script with `sh`. On this machine `/bin/sh` is bash, but the handover runs it with `bash`, and the plan never says whether the script must be POSIX.

## Check commands

The read-only forward checks ran on the present tree (HEAD b4db80d4):
- **Discriminate as expected (exit 1 now, since the change is missing):** every forward check of tasks 68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 80, 82, 83, 84, 96, 97, 98, 99, 100, 101, 102, 103 and 107.
- **Pass vacuously now (exit 0):** the checks of tasks 104, 105 and 106 (both of 106's checks). They run `! rg ...` over `claude/skills/plan-engine`, `dialogue`, `implement-engine`, `review-engine`, `review-method` and `review-lenses`, which do not exist yet. `rg` exits 2 on a missing path, and `!` turns that into a pass. They only discriminate once task 78's moves land, which all three need, so the risk is low. They would still pass if a directory were missing.
- **Guards run as written:**
  - `node --test claude/workflows/tests/` printed tests 54, pass 54, fail 0 (task 79).
  - `bash scripts/verify-shared-blocks.sh` exited 0 (task 80).
- **Not run:**
  - The cargo build and test guards, which belong to the gate and need a build.
  - Task 81's `mktemp` checks, because `scripts/link-claude.sh` does not exist yet.

Premise probes checked and holding at HEAD:
- `REVIEW_STORE_FILE = "review-v2.toml"`
- `repo_or_cwd_root` and `patterns()` exist
- tasks `SCHEMA_VERSION = 7` and `table_array(root, "checkpoints")`
- review `SCHEMA_VERSION = 2`
- `"tasks_ready_checkpoint"`
- xtask has no `[dependencies]` and has `task == "install"`
- the six `-v2` carriers and the seven `v2` skill directories exist

Coverage:
- Old-name sweep:
  - Every `tomlctl/src` file holding "checkpoint" is in task 70's list.
  - Every `-v2` hit under `plan/`, `gate/`, `agents/record.rs`, `store_guard.rs` and `review/reconcile.rs` is in task 96's list.
  - Every `tomlctl/tests` file holding `-v2`, checkpoint or `schema_version` is owned by 68, 76 or 97-103.
  - Every `claude/skills` directory holding v2 text is owned by 83 or 104-107.
- Design: every task cites `design/direction.md#milestone-e`, which exists.

Coverage line: I read the worker views and file lists of tasks 68-84 and 96-107. I checked their premises against `tomlctl/src` (layout, io, tasks/schema, review/store, plan/*, cli/types, dispatch tests), `glimpse/`, `xtask/`, `claude/{commands,skills,workflows,agents}`, `scripts/shared-blocks.toml`, `.gitignore`, `.claude/gates.toml`, milestone E's gates in `tasks.toml`, and the referenced `docs/ideas/consolidation` surveys. I did not check:
- `notes/migration-inventory.md` and `notes/structure-challenge.md`, which tasks 72-74 lean on; the cold-read rule kept me out of them.
- Whether `plan::records::run_abandon` (`pub(super)`) has to be widened for task 72. It looks reimplementable through `plan::store::mutate`, which is crate-visible.
