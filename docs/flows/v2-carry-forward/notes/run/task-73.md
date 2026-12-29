Status: done — `recheck-targets --milestone` lists a removed last surface, as the run it precedes digests it

```toml run-note
files_touched = ["tomlctl/src/review/recheck.rs", "tomlctl/src/review/mod.rs", "tomlctl/tests/review_runs.rs", "claude/skills/tomlctl/references/review.md"]

[[provides]]
symbol = "ReviewRecheckTargetsArgs::run"
path = "tomlctl/src/review/recheck.rs"
use = "print the plan targets a re-check, or a review of one milestone, covers"
changed = "with --milestone it also reads an existing review store, and lists milestone:<id>.surfaces when the last surface was removed since a finished plan run digested it; a review store that cannot be read now fails the call"

[[reuse]]
need = "find the last surfaces removed since a finished run"
found = "tomlctl/src/plan/target.rs removed_surfaces"
did = "called"

[[reuse]]
need = "the finished plan runs a removal is measured against"
found = "tomlctl/src/review/store.rs Store::digested_plan_runs"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 73"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^review_runs::(recheck_milestone|removing_a_last)/)'"
result = "pass"
```

## What changed

- `tomlctl/src/review/recheck.rs`: the `--milestone` arm loads the review store when there is one and adds the keys `removed_surfaces` returns, the same call `start_digest` makes. A flow with no review store works as before. The module doc and the flag's help no longer say the review store is never read.
- `tomlctl/src/review/mod.rs`: the verb's help names the removal.
- `claude/skills/tomlctl/references/review.md`: the `--milestone` entry says when the `surfaces` key is listed.
- `tomlctl/tests/review_runs.rs`: `removing_a_last_surface_is_in_the_delta_until_a_run_covering_it_finishes` now also removes the surface, checks that the printed targets hold its key, and compares them with the digest the milestone run records. It extends that test rather than repeating its setup in a new one. Two small helpers, `milestone_targets` and `digest_keys`, serve it and the existing milestone test.

The three selected tests passed. The new assertions were not run against the code before the fix.
