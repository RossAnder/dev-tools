Status: done — the retirement check sees untracked files, the example's fetch test sits with the task that wires fetch, and the copied feature list is gone

```toml run-note
files_touched = [
  "claude/skills/plan-engine/references/write-and-prove.md",
  "claude/skills/plan-engine/references/cold-read.md",
  "tomlctl/tests/capabilities.rs",
]

[[checks]]
command = "tomlctl plan task-check --slug accretion-guards --task 53"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(=capabilities::readme_feature_transcriptions_match_capabilities_features)'"
result = "pass"
```

## What changed

- `claude/skills/plan-engine/references/write-and-prove.md`:
  - The retirement rule's example is `! git grep --untracked -qw old_retry -- src tests`, with the reason beside it.
  - In the example batch, the first task holds `tests/backoff.rs`, states its outcome about `backoff::guard` and is accepted by `test(guard_waits)`. The second task holds `tests/fetch.rs` and the `test(retry_after)` entry. The paragraph after the example says why each test sits where it does.
  - The registration bullet names two places for a new capability, without `tomlctl/tests/capabilities.rs`.
- `claude/skills/plan-engine/references/cold-read.md`: the re-issued `accept` list of the second task carries the moved `test(retry_after)` entry, since an update replaces the whole list.
- `tomlctl/tests/capabilities.rs`: `capabilities_features_contains_every_plan_feature` and its list are deleted. `readme_feature_transcriptions_match_capabilities_features` now also fails when the binary advertises a feature name twice. The parity section's header and that test's doc comment match.

The task check's clippy form does not compile the integration tests, so the changed test was run by hand.
