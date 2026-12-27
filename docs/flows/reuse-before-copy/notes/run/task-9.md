Status: done — a scheduled fix row carries each finding's owner as precedent, and an extending row may improve it

```toml run-note
files_touched = [
  "tomlctl/src/review/schedule.rs",
  "tomlctl/tests/review_schedule.rs",
  "claude/skills/tomlctl/references/review-apply.md",
]

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 9"
result = "pass"
```

## What changed

- `tomlctl/src/review/schedule.rs`: a new `precedent` function gives a fix row one `extend` or `call` entry per finding with an `owner`, decided by `owns_folded` over the row's files. The spec omits `precedent` when there is none. On a row with an `extend` entry the behaviour constraint names the extended owners.
- `tomlctl/tests/review_schedule.rs`: three cases, an owner inside the row's files, one outside them, and none.
- `claude/skills/tomlctl/references/review-apply.md`: an Owners bullet under `review schedule`.

A row that extends more than one owner lists them comma-separated in the one constraint sentence, since one sentence per owner would contradict each other. The reference says so.
