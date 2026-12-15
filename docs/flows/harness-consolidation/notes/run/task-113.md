Status: done — sweep defaults to excluding docs/flows; references and tests updated

```toml run-note
files_touched = ["tomlctl/src/sweep.rs","tomlctl/src/cli/types/cmd.rs","tomlctl/tests/sweep.rs","claude/skills/tomlctl/references/query.md","claude/skills/review-lenses/methods/sweep.md","claude/skills/research-methods/references/codebase-review.md"]

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 113"
result = "pass"
```

## What changed
sweep.rs default exclude is now `.claude/**` and `docs/flows/**`; the unit test uses docs/flows and asserts docs/plans is swept; ScannedFile::line and its test were deleted. cmd.rs help, tests/sweep.rs fixture (backlog.toml), query.md and the two method docs updated.
