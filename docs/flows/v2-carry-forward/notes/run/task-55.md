Status: done — a Markdown file no longer counts as a test in the size `plan duplicates` prints

```toml run-note
files_touched = ["tomlctl/src/plan/change_size.rs", "tomlctl/tests/plan_duplicates.rs", "claude/skills/tomlctl/references/plan-duplicates.md"]

[[provides]]
symbol = "change_size::is_test"
path = "tomlctl/src/plan/change_size.rs"
use = "whether a changed file counts as a test in a milestone's size"
changed = "a path ending in .md, in any letter case, is never a test"

[[reuse]]
need = "the rule for what counts as a test"
found = "tomlctl/src/plan/change_size.rs is_test"
did = "extended"

[[reuse]]
need = "a test that covers a Markdown file in the size"
found = "tomlctl/tests/plan_duplicates.rs size_of_a_milestones_change_is_read_from_its_commits"
did = "extended"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 55"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^plan_duplicates::size_of_a_milestones/)'"
result = "pass"
```

## What changed

- `tomlctl/src/plan/change_size.rs`: `is_test` answers false for a path whose lowercased form ends in `.md`. The marks and their any-case match are as they were.
- `tomlctl/tests/plan_duplicates.rs`: the first commit of the size test also adds `test-gaps.md`, 100 lines. The totals are now 1,400 added, 1,395 net, 4 new files and 38% tests; counting the Markdown file as a test would give 45%.
- `claude/skills/tomlctl/references/plan-duplicates.md`: the `size` row says a Markdown file is never counted.
