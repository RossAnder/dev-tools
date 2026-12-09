Status: done — the pool stops on a drain return and counts build tasks against a cap of 2; workers read the drain file last

```toml run-note
files_touched = [
  "claude/workflows/implement-v2-milestone.js",
  "claude/workflows/tests/harness.test.mjs",
  "claude/agents/plan-worker-lite.md",
  "claude/agents/plan-worker-deep.md",
]

[[deviations]]
what = "Reproducer rows share the build cap with every other builds row; none keeps an exclusive start"
why = "The detail asked that reproducer rows keep running alone and only plain writes_build rows move to the cap, but plan emit launch-args sets builds only for a row owning a worker-run accept check that writes the build (tomlctl/src/plan/emit.rs, the builds field of the launch-args task), so every builds row is a reproducer row and the detail conflicted with D10 and the outcome. Asked the user as question I8; the answer picked 'A: reproducers share the cap'."
means = "detail: reproducer rows keep their exclusive start"

[[deviations]]
what = "scripts/shared-blocks.toml left unchanged"
why = "Both worker bodies already sit under the plan-worker-procedure block and the edits kept the block byte-identical; verify-shared-blocks.sh reports parity OK, so the manifest needed no entry"
means = ""

[[tangential]]
kind = "debt"
area = "claude/skills/implement-v2-engine/references"
summary = "replan.md (New tasks), gate-fix.md and run-milestone.md still say the pool runs builds rows one at a time, and the launch-args description does not name max_build_parallel"
why = "The engine text now disagrees with the milestone Workflow, which counts builds rows against a cap of 2 (max_build_parallel); those files were held by sibling tasks"

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 41"
result = "pass"

[[checks]]
command = "bash scripts/verify-shared-blocks.sh"
result = "pass"
```

## What changed

- `claude/workflows/implement-v2-milestone.js`: the return schema accepts an optional `drain` boolean. The first return carrying `drain: true` sets `drained`. After that the pool starts nothing new, the tasks already in flight finish, every row it never started is reported `held`, and the index gains `drained: true` just before `escalations`, which stays the last key. The exclusive slot for `builds` rows and its no-starvation hold are gone. `builds` rows now count against `max_build_parallel` (default 2, validated from 1 to 8 like `max_compile_parallel`) beside the compile cap. The worker prompt mentions `drain: true`. The header comment is updated and `SCRIPT_VERSION` is now 8.
- `claude/workflows/tests/harness.test.mjs`: the two exclusive-slot tests are replaced by tests for:
  - two build tasks running together under the default cap, with a third waiting;
  - `max_build_parallel: 1`;
  - a malformed `max_build_parallel` refusing the launch;
  - a drain return stopping new starts while the task in flight finishes, with the rest reported `held` and `drained: true` placed before `escalations`;
  - `drained` being absent when no worker drained.
- `claude/agents/plan-worker-lite.md` and `plan-worker-deep.md`, with identical edits inside the shared procedure block:
  - Step 11 now checks for `.implement-v2-runs/<slug>/drain.json` as the worker's last act and returns `drain: true` when the file is present. The Return section lists and explains `drain`.
  - The reproducer paragraph says the row counts against a small build cap, so another building row may run beside it.
  - A reproducer `noise` or `not_run` result on the confirm-first call now counts as inconclusive. The worker notes it and goes on with the edit; it no longer reads it as "does not reproduce".

User question I8 was answered with "A: reproducers share the cap".
