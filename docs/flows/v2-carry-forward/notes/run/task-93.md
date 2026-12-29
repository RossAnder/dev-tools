Status: done — the audit sample and the statistics sort a finding into its audit class by one function

```toml run-note
files_touched = ["tomlctl/src/review/verdict.rs", "tomlctl/src/review/digest.rs", "tomlctl/src/review/stats.rs", "tomlctl/tests/review_digest.rs", "claude/skills/tomlctl/references/review.md", "claude/skills/review-engine/references/triage-and-close.md"]

[[provides]]
symbol = "review::verdict::AuditClass"
path = "tomlctl/src/review/verdict.rs"
use = "sort a finding into its audit class from its kind, route and verdicts"
changed = "the audit sample goes by the verifying side's verdict: a later orchestrator verdict no longer moves a finding to another group or out of the sample, and a finding with no verifier, panel or checker verdict is no longer sampled"

[[provides]]
symbol = "review::verdict::deciding_verifier"
path = "tomlctl/src/review/verdict.rs"
use = "the verifying side's decision on a finding and the verdict that decided it"
changed = ""

[[reuse]]
need = "sort a finding into its audit class"
found = "tomlctl/src/review/stats.rs AuditClass, deciding_verifier"
did = "extended"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 93"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^review_digest::digest_audit_sample/)'"
result = "pass"
```

## What changed

- `verdict.rs`: `VERIFYING`, `deciding_verifier` and `AuditClass` moved here from `stats.rs`. `AuditClass::of` now takes the kind, route and verdicts and finds the deciding verifier itself; an undecided finding is `Other`.
- `stats.rs`: uses the moved items. Its output is unchanged.
- `digest.rs`: `audit_sample` picks its three groups by `AuditClass`.
- `review_digest.rs`: added `digest_audit_sample_goes_by_the_verifying_call`.
- `review.md`, `triage-and-close.md`: the sample goes by the verdict of the verifier, the panel or the checker, by the majority of its seats for a panel.

What a sample shows differently:

- A defect the verifier confirmed and the orchestrator refuted afterwards is offered as a confirmed defect, not a refuted one. The reverse case is offered as refuted.
- A checker-decided cleanup with a later orchestrator verdict is now sampled.
- A finding whose only verdicts are the orchestrator's has no verifying call and is not sampled.
