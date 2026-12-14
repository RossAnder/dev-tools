Status: done — plan-story verifier removed from hook and gates, lumina dropped, doc gate's id rule now LEDGER_DENY='[FU]'

```toml run-note
files_touched = [".githooks/pre-commit", "scripts/verify-plan-story-blocks.sh", "scripts/doc-diff-gate.sh", ".claude/gates.toml", ".claude/commit-conventions.toml"]

[[deviations]]
what = "Kept the ISO datetime pre-strip and its negative control in doc-diff-gate.sh. Reworded their comments to say the strip matters only when LEDGER_DENY includes T"
why = "With [FU] the T00:00:00Z false positive no longer happens, so the strip does nothing for now. Removing the code was outside the task's action. Rewording the comments kept them true without changing behaviour"
means = ""

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 39"
result = "pass"
```

## What changed

- `.githooks/pre-commit`: dropped the line that ran `scripts/verify-plan-story-blocks.sh`.
- `scripts/verify-plan-story-blocks.sh`: deleted.
- `scripts/doc-diff-gate.sh`:
  - Dropped `[.]lumina` from `EXCLUDE_RE`.
  - Rewrote the prefix comment. `F<n>` is a review finding and `U<n>` a unit. Task ids are bare numbers or refs and are not matched.
  - Set `LEDGER_DENY='[FU]'`.
  - Replaced the stale "four of five leak classes / R<n>" blind-spot note.
  - Rewrote the G3, G4, G4b and tab-case self-test specimens on F22 and U7 ids.
  - The gnu-awk-resolver shared block is untouched.
- `.claude/gates.toml`: the verifier match is now `^bash scripts/verify-shared-blocks\.sh$`, and the header comment names only the shared-block verifier. This was written through request Q2, item w1, which was granted.
- `.claude/commit-conventions.toml`: dropped the `lumina`, `web`, `lumina-web` and `lumina-story-blocks` scopes and their map lines, and removed the lumina wording from the advisory note. This was written through request Q2, item w2, which was granted.

## Checks

The task check passed 4 of 4. I also ran `bash scripts/doc-diff-gate.sh --self-test` once by hand before the task check. It passed. That run duplicated an accept check the task check also runs.

The plan's milestone gates don't name `verify-plan-story-blocks.sh`, so narrowing the match affects no gate command.
