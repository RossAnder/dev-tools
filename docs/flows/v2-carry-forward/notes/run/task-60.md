Status: done — a milestone's removed last surface shows in the review delta until a run covering it finishes

```toml run-note
files_touched = ["tomlctl/src/plan/target.rs", "tomlctl/src/review/runs.rs", "tomlctl/tests/review_runs.rs", "claude/skills/tomlctl/references/plan-surface.md"]

[[provides]]
symbol = "plan::target::removed_surfaces"
path = "tomlctl/src/plan/target.rs"
use = "the surfaces keys of milestones whose last surface was taken out since a finished plan run, with the null hash that settles them"
changed = ""

[[provides]]
symbol = "plan::target::review_delta"
path = "tomlctl/src/plan/target.rs"
use = "the plan records changed since the finished runs that covered them"
changed = "a removed last surface is now listed as milestone:<id>.surfaces"

[[reuse]]
need = "find a milestone whose last surface was removed, for the delta and for a run's digest"
found = ""
did = "new"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 60"
result = "pass"
```

## What changed

- `tomlctl/src/plan/target.rs`: added `removed_surfaces`; `review_delta` includes its keys, sorted with the rest.
- `tomlctl/src/review/runs.rs`: `start_digest` now also builds the digest of a run on one milestone, and every run that covers a removed key records it with the hash of JSON null.
- `tomlctl/tests/review_runs.rs`: one test clears the change with a delta-scoped re-check, a full run and a milestone run.
- `claude/skills/tomlctl/references/plan-surface.md`: the "After a review" paragraph names one exception, a row's spec key `surface`.

The first task-check call reported `noise` on a compile error in `tomlctl/src/plan/emit.rs`, a file another task holds; the second call passed every check.
