Status: done — `backlog seen` records a repeat on a known item and makes its new wording find that item

```toml run-note
files_touched = [
    "tomlctl/src/backlog/seen.rs",
    "tomlctl/src/backlog/mod.rs",
    "tomlctl/src/backlog/dispatch.rs",
    "tomlctl/src/cli/types/backlog.rs",
    "tomlctl/src/backlog/add.rs",
    "tomlctl/src/backlog/edit.rs",
    "tomlctl/tests/backlog_write.rs",
    "tomlctl/tests/output_options.rs",
]

[[deviations]]
what = "A compacted item is refused, with a message saying it was compacted"
why = "The spec does not say. A compacted row holds no count or date to raise, and edit, triage and focus refuse one the same way. Adding only the fingerprint was the alternative, and would have reported a count the row does not store."

[[deviations]]
what = "`--area` without `--summary` or `--summary-file` is refused"
why = "The area only says where the new wording was met. Ignoring it would drop what the caller gave; pairing it with the item's own summary would guess."

[[deviations]]
what = "The answer is always a `rows` list of id and seen_count, for one id as for a batch"
why = "`backlog edit` answers this way, so one template reads both forms."

[[deviations]]
what = "A batch may name one id on several lines, and each line counts as a repeat"
why = "Meeting one problem under two wordings is the case the verb exists for. `edit` refuses a repeated id because two edits could contradict each other; two repeats cannot."

[[deviations]]
what = "Two of edit's refusal messages are worded without the word edit"
why = "`seen` now raises them too. Their conditions and error kinds are unchanged."

[[tangential]]
kind = "debt"
area = "claude/skills/tomlctl/references/backlog.md"
summary = "The backlog reference has no section for `backlog seen`, and the page is at 599 of the 600 lines its gate allows"
why = "Whoever documents the verb has to cut or split the page first."

[[checks]]
command = "tomlctl plan task-check --slug flow-steering --task 5"
result = "pass"

[[checks]]
command = "cargo clippy --manifest-path tomlctl/Cargo.toml --all-targets"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-fail-fast -E 'test(/^backlog::/) | test(/^(backlog_write|backlog_edit|backlog_convert|output_options|output_nesting|capabilities)::/)'"
result = "pass"
```

## What changed

- `seen.rs`: the verb. Each repeat optionally teaches the item a wording, then raises its count, refreshes `last_seen` and adds evidence and tags. All rows of a batch are checked before the lock and land in one write, or none do; a refusal names its line.
- `add.rs`: the bump takes only what a repeat adds, not a whole capture, so `seen` can call it. `add` behaves as before.
- `edit.rs`: the fingerprint append takes the wording as arguments, and the live-row lookup is its own function. Both are shared with `seen`. `edit` behaves as before apart from the two messages.
- `mod.rs`, `dispatch.rs`, `cli/types/backlog.rs`: the verb and its flags.
- Tests: `backlog_write.rs` covers both accept checks, the refusals and the batch form; `output_options.rs` has a case for each form.

## Request

Q3 asked for two files outside the task, because the spec has `seen` share helpers that were private to them. `tomlctl/src/backlog/add.rs`: granted. `tomlctl/src/backlog/edit.rs`: granted.

## Notes for later tasks

- A wording given to `seen` is stored only as a fingerprint, so it is not scanned for credentials and cannot be read back.
- `seen` on a dismissed or resolved item raises its count and leaves the decision alone. Nothing reports such an item as worth reopening.

## Checks

The wider test run passed 478 of 478.
