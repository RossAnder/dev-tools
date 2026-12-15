Status: done — all ten findings fixed; two extra files granted by request Q6

```toml run-note
files_touched = [
  "tomlctl/src/plan/view.rs",
  "tomlctl/tests/plan_view.rs",
  "claude/skills/tomlctl/references/plan.md",
  "tomlctl/src/backlog/relate.rs",
  "claude/skills/tomlctl/references/backlog.md",
  "tomlctl/src/cli/types/backlog.rs",
  "tomlctl/src/backlog/dispatch.rs",
  "tomlctl/src/backlog/fields.rs",
  "tomlctl/tests/backlog_edit.rs",
  "claude/skills/tomlctl/references/backlog-edit.md",
  "tomlctl/README.md",
  "tomlctl/src/backlog/schema.rs",
  "glimpse/src/actions.rs",
  "tomlctl/src/backlog/triage.rs",
  "claude/skills/backlog-capture/SKILL.md",
  "tomlctl/src/ledgers.rs",
  "glimpse/CLAUDE.md",
]

[[deviations]]
what = "glimpse's undo covers duplicate_of only for a move that does not end at dismissed, not for every move"
why = "a dismiss keeps the field, so restoring it on undo could revert a later relate; focus beside it follows the same rule"
means = "add duplicate_of to the touched list beside focus"

[[deviations]]
what = "list entries are trimmed only in Given::settled, not also in Given::from_flag"
why = "every list passes through settled, so one place covers --set, --tags and JSON arrays"
means = "trim each entry in Given::from_flag after splitting"

[[deviations]]
what = "backlog relate --remove needs its subject to be a live row; only --to may be compacted or gone"
why = "a mistyped subject is then reported as not found, and a relates-to edge whose other end is gone can be removed by naming the live item as the subject"
means = "let --remove take off an edge whose other end is compacted or gone"

[[tangential]]
kind = "defect"
area = "tomlctl/src/backlog/relate.rs"
summary = "a cycle of three or more duplicates edges can still dismiss every item in it"
why = "the new refusal compares only the two items named, so A duplicates B, B duplicates C, C duplicates A leaves the problem with no live row"
proposal = "follow duplicate_of and supersedes from the surviving item and refuse an edge whose chain ends at the item being dismissed"

[[checks]]
command = "tomlctl plan task-check --slug flow-steering --task 36"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-fail-fast -E 'test(/^backlog::(relate|triage|schema|fields)::/) + test(/^ledgers::/) + test(/^plan_view::/) + test(/^backlog_edit::/)'"
result = "pass"

[[checks]]
command = "cargo test --manifest-path glimpse/Cargo.toml actions::tests"
result = "pass"
```

## What changed

- `plan/view.rs`: the human view prints the defer reason only for a deferred milestone, and prints a
  dropped one's drop reason. The digest leaves a milestone finished by its drop out of `milestones`
  and counts it under `counts.milestones.dropped`. `references/plan.md` names the count, and now also
  describes the `milestones[]` key, which its table lacked.
- `backlog/relate.rs`: an edge that would leave a pair dismissed by each other is refused, and so is a
  second `duplicates` or `supersedes` edge from one item. Each refusal names the command to run
  instead. `--remove` takes an edge off and moves no status. The missing-id message is corrected.
- `backlog/schema.rs`: a move to any status but `dismissed` drops `duplicate_of`.
- `backlog/triage.rs`: the flag form refuses text that belongs to another mode. Both forms now always
  carry `advisories`, with a line only for rows that moved; the test pinning the flag form's whole
  envelope was updated and renamed for it.
- `backlog/fields.rs`: list entries lose their outer spaces, the refusal for relation fields names
  `--remove`, and the `Writer` comment names `focus`.
- `glimpse/src/actions.rs`: undoing a reopen puts `duplicate_of` back.

## Request Q6

Both paths were granted by the orchestrator.

- `tomlctl/src/ledgers.rs`: the restore facade refuses a whole undo naming a field outside its list,
  so `duplicate_of` was added there, with a test that reopens a duplicate and restores it.
- `glimpse/CLAUDE.md`: its list of the backlog fields glimpse writes names `duplicate_of`.

The narrow runs passed 163 tomlctl tests and 21 glimpse tests. The full suites and the accept check
are the gate's and were not run here.
