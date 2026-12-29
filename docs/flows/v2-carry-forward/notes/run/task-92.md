Status: done — the audit sample and the hold on plausible cleanup settle a finding's verdict through `verdict::settle`

```toml run-note
files_touched = ["tomlctl/src/review/digest.rs", "tomlctl/src/review/select.rs", "tomlctl/src/review/verdict.rs", "tomlctl/src/review/resolve.rs", "tomlctl/src/review/triage.rs", "tomlctl/tests/review_digest.rs", "claude/skills/tomlctl/references/review.md", "claude/skills/tomlctl/references/review-apply.md", "claude/skills/review-engine/references/triage-and-close.md"]

[[provides]]
symbol = "review::verdict::verdicts_of"
path = "tomlctl/src/review/verdict.rs"
use = "the verdicts on one finding in store order, as settle and tier::stamp take them"
changed = ""

[[reuse]]
need = "a finding's standing verdict"
found = "tomlctl/src/review/verdict.rs settle"
did = "called"

[[reuse]]
need = "who decided the standing verdict"
found = "tomlctl/src/review/stats.rs deciding_verifier"
did = "followed"

[[reuse]]
need = "the verdicts on one finding, from the store"
found = ""
did = "new"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 92"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^review_digest::/) | test(/^review_schedule::/) | test(/^review::verdict::/)'"
result = "pass"
```

## What changed

- `tomlctl/src/review/digest.rs`: `audit_sample` takes the verdict and who decided it from `settle`, with the audit's own verdicts left out through `counts`. `judgement` is gone.
- `tomlctl/src/review/select.rs`: the hold on a cleanup verified only plausible reads `settle`, counting every verdict. `latest_verdict` is gone.
- `tomlctl/src/review/verdict.rs`: `verdicts_of` collects a finding's verdicts, replacing two filters here; the comment on `settle` names the two new readers.
- `tomlctl/src/review/resolve.rs`, `tomlctl/src/review/triage.rs`: the same filter, moved to `verdicts_of`. No change in behaviour.
- `tomlctl/tests/review_digest.rs`: `digest_audit_sample_counts_the_seats_of_a_panel` covers a panel refuting two to one, a panel standing two to one, and an audit overturn that moves nothing. Before the change it failed with the two panel findings swapped.
- `review.md` and `triage-and-close.md` describe the standing verdict; the Selection bullet of `review-apply.md` now says the same of the hold.

## Request

Q7 asked for `review-apply.md`, `resolve.rs` and `triage.rs`, all three as reuse items. All were granted.

## For the reader

- A panel-routed defect that the orchestrator refuted while it was blocked on evidence is sampled by its seats, as `review stats` counts it, and no longer by that refutation.
- No test covers the hold on a cleanup whose verdicts include `unsettled` or a panel's; the existing `review_schedule` tests pass.
- The first round of edits to the three original source files and the two pages was made with a Python replacement script, against the rule that files are changed with Edit and Write. The diff was then read in full: it holds only the intended lines, and no line endings changed. Later edits used Edit.
