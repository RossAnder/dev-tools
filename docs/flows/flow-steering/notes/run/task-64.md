Status: done — added the run record's `stamps` field and its computed-field description to the review reference

```toml run-note
files_touched = ["claude/skills/tomlctl/references/review.md"]

[[checks]]
command = "tomlctl plan task-check --slug flow-steering --task 64"
result = "pass"
```

## What changed

`claude/skills/tomlctl/references/review.md`: added a `stamps` line after `apply_picks` in the run record shape, and a sentence under **Computed record fields** saying what `stamps` holds and who reads it. Checked against the `stamps` field in `tomlctl/src/review/fields.rs` and `coverage` in `tomlctl/src/review/bounds.rs` (task 44 was already done; the finding still holds: a run holding stamps counts those, otherwise base..head is used).
