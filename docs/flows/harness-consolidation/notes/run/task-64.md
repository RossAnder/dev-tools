Status: done — docs/plans and the plan-corpus gate are gone; the two design keepers now live in docs/design/

```toml run-note
files_touched = [
  "docs/plans",
  "docs/design/v2-planning.md",
  "docs/design/review-system-v2.md",
  ".githooks/pre-commit",
  "scripts/gate-stamp.sh",
  ".claude/gates.toml",
  "tomlctl/tests/tasks_corpus.rs",
  "tomlctl/tests/it.rs",
  "tomlctl/Cargo.toml",
  "CLAUDE.md",
  "claude/skills/plan-v2-engine/references/open-and-challenge.md",
]

[[tangential]]
kind = "debt"
area = "scripts/doc-diff-gate.sh"
summary = "EXCLUDE_RE still excludes (^|/)docs/plans/, and its comment names docs/plans as harness flow output, though the directory no longer exists"
why = "The exclusion is now dead and its comment describes a directory that is gone; a later cleanup should drop or repoint it"

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 64"
result = "pass"
```

## What changed

- `docs/plans/v2-planning.md` and `docs/plans/review-system-v2.md` were moved with `mv` to `docs/design/` and their bytes are unchanged; `git diff --no-index` against HEAD showed no difference. Then `docs/plans/` was deleted whole. That also deleted four git-ignored local `*.premerge.md` files inside it, which were untracked and never committed.
- `tomlctl/tests/tasks_corpus.rs` was deleted, and its `[[test]]` target was removed from `tomlctl/Cargo.toml`.
- `tomlctl/tests/it.rs`: the header sentence naming `tasks_corpus` was dropped, and so was the `tasks_corpus` exemption in `every_test_file_is_a_module_of_this_binary`. I continued from task 93's edits already in the file.
- `scripts/gate-stamp.sh`: `plan-corpus` was removed from `STEPS`, and its `COMMAND` and `ROOTS` entries were removed too, so `command plan-corpus` now exits 2.
- `.githooks/pre-commit`: the `docs/plans/**/*.md` trigger and its comment were removed.
- `.claude/gates.toml`: the `plan-corpus` `[[gate]]` entry was removed. I staged the new file at `.implement-v2-runs/harness-consolidation/gates.toml` and asked for the write in request Q11, item w1. The orchestrator granted it and copied the file into place.
- `CLAUDE.md`: the hook paragraph now describes one path-gated test step, `plan-corpus` is gone from the gate-stamp step list, and the `tasks_corpus` Build & test bullet is removed.
- `claude/skills/plan-v2-engine/references/open-and-challenge.md`: its citation now points to `docs/design/v2-planning.md`.

The remaining `docs/plans` strings in tomlctl src and tests are temp-dir fixture paths and never read the real directory. References in `docs/ideas` and the flow notes are left for milestone F, as the detail says.
