Status: done — a finding can carry `owner` and `owner_concern`, and `review reconcile` records the owner when it resolves one

```toml run-note
files_touched = [
  "tomlctl/src/review/fields.rs",
  "tomlctl/src/review/reconcile.rs",
  "tomlctl/tests/review_reconcile.rs",
  "claude/skills/review-method/SKILL.md",
  "claude/skills/tomlctl/references/review-apply.md",
  "claude/skills/tomlctl/references/review.md",
]

[[checks]]
command = "tomlctl plan task-check --slug accretion-guards --task 4"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- review::fields::tests"
result = "pass"
```

## What changed

- `tomlctl/src/review/fields.rs`: `owner` (a repo-relative path) and `owner_concern` (at most 80 characters, refused without `owner`) beside `fix_files`, on the same kinds and with the same readers. The projection matrix test and a new validation test cover them.
- `tomlctl/src/review/reconcile.rs`: once the review store is written, each finding the call resolved that has an owner is appended to the owner record, and the output gains `owners` and `owner_errors`. A refused append leaves the finding resolved and the exit code 0.
- `tomlctl/tests/review_reconcile.rs`: five `reconcile_appends_owner*` tests: the entry's content, replacement by concern, the summary fallback, no owner or not resolved, and a refused write.
- `claude/skills/review-method/SKILL.md`: both fields in the defect and cleanup tables, and a paragraph on wording the concern.
- `claude/skills/tomlctl/references/review-apply.md` and `review.md`: the two output keys, the entry's composition, and the two fields.

## Choices within the spec

- The pure `reconcile()` collects the entries in its report as it resolves, and appends nothing. They come from the findings the write itself held, rather than being looked up again from the printed list.
- Paths drop the `:line` position an `instances` entry may carry, are deduplicated, and have glob characters escaped, because the owner record reads `paths` as globs: an unescaped `src/[id]/c.rs` would match the wrong files.
- Whitespace runs in the concern are collapsed, because the record refuses a concern of more than one line.
- `owner_errors` entries are `{finding, error}`.

## Limits

- A refused append is not retried, since the next reconcile no longer sees the finding as scheduled. The reference says to record it by hand with `owners add`, the verb another task of this milestone adds.
- `--no-create` does not stop reconcile creating `.claude/owners.toml`: `concern_owners::append` takes no such option.
