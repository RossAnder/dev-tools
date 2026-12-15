Status: done — the tomlctl backlog reference pages describe the installed binary's row, conversion, fingerprints, need, take, park, seen and ground filters.

```toml run-note
files_touched = [
  "claude/skills/tomlctl/references/backlog.md",
  "claude/skills/tomlctl/references/backlog-edit.md",
  "claude/skills/tomlctl/references/backlog-queue.md",
  "claude/skills/tomlctl/references/backlog-recipes.md",
  "claude/skills/tomlctl/references/inputs.md",
  "claude/skills/tomlctl/references/write.md",
  "claude/skills/tomlctl/references/output-options.md",
  "claude/skills/tomlctl/references/query.md",
  "claude/skills/tomlctl/SKILL.md",
]

[[checks]]
command = "tomlctl plan task-check --slug flow-steering --task 19"
result = "pass"
```

## What changed

Written from `--help` and from running the installed binary in a scratch repository; the design file was not read.

- `backlog.md` went from 599 to 552 lines. `cluster`, `compact` and the duration grammar moved to `backlog-queue.md`, and `backlog.md` points to them. It now covers the new `add` flags (`--set`, `--set-file`, kinds, default `unsorted`), the conversion on first write with its `converted` envelope key and git-directory backup, the `fingerprint` envelope key on `add` and `add-many`, the `list` filters `--need`, `--unsorted` and `--touching`, `triage --take` and `--park`, the `parked` status, and the store shape, id derivation and frozen contracts in terms of `fingerprints` and `problem`.
- `backlog-edit.md` documents `edit` with `--set`, `--set-file`, `--clear` and the content fields, adds a `backlog seen` section, and adds `take` and `park` to the `triage --ndjson` rows.
- `backlog-queue.md` receives `cluster` and `compact`, and states that `next` skips `waiting`, `parked` and `promoted` rows and that `--fill` offers only `ready` or unsorted rows.
- `backlog-recipes.md`: the `get` template, grep fields, triage record file, edit recipe and list recipes use the new names and flags.
- `output-options.md`, `query.md`, `inputs.md`, `write.md` and `SKILL.md` replace `dedup_id`, `context` and the old kinds. `write.md`'s date keys already listed `parked` and `taken`, so that line is unchanged.

The two accept checks pass. The only remaining `dedup_id` is in the conversion paragraph, where it names the old key.

## Differences between the installed binary and its docs

- `backlog add --help` still describes a `--context` flag, and `backlog edit --help` still lists `--context` and `--context-file` as old names for `problem`. The pages do not name them, because the accept check forbids it. Call this a documented gap, not a decision.
- `--help` for `triage --allow-closed` says only `complete`, and the old text said `review` or `complete`. I followed `--help` and did not test a flow at `review`.
- The `triage --ndjson` take row is `take = true` and was confirmed in a TOML record file and in JSON.

## Process note

I appended the moved sections to `backlog-queue.md` with a shell heredoc and made one `sed -i` replacement in `backlog.md`. Both were mechanical, and every other change went through the Edit tool.
