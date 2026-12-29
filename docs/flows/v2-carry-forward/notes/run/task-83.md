Status: done — one function gives the targets of a one-milestone review, used by the verb and the run

```toml run-note
files_touched = ["tomlctl/src/review/recheck.rs", "tomlctl/src/review/runs.rs"]

[[provides]]
symbol = "review::recheck::milestone_targets"
path = "tomlctl/src/review/recheck.rs"
use = "give the plan targets a review of one milestone covers, removed last surface included"
changed = ""
owns = "the plan targets a one-milestone review covers"

[[reuse]]
need = "the digest of a one-milestone review"
found = "tomlctl/src/plan/target.rs milestone_digest and removed_surfaces"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 83"
result = "pass"
```

## What changed

- `tomlctl/src/review/recheck.rs`: added `milestone_targets`; `ReviewRecheckTargetsArgs::run` loads the finished plan runs when a review store exists and calls it.
- `tomlctl/src/review/runs.rs`: `start_digest` returns `milestone_targets` for a run on one milestone and no longer imports `milestone_digest`. The task check applied a formatting fix to this file.

The verb now reads the review store before it builds the milestone digest, so when both are unreadable the store's error is the one reported. No successful output changes.
