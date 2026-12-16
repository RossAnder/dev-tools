Status: done — review can now write a handover edit, always tiered as the user's, and never its `done`

```toml run-note
files_touched = [
  "tomlctl/src/plan/records.rs",
  "tomlctl/src/review/tier.rs",
  "tomlctl/src/review/apply.rs",
  "claude/skills/tomlctl/references/review-dispositions.md",
]

[[deviations]]
what = "The records.rs refusal case was retargeted to a missing handover (H9) and the accepted-edit case was added as a new test, a_record_edit_writes_a_handover_key_but_never_done, instead of editing the existing case in place"
why = "the seeded plan in that test has no handover, so the old H1 case was refused because the record did not exist, not because of the kind. A separate test seeds a handover and covers the accepted edit, the refused `done` and a rejected blank `action` together"
means = "flip the records.rs refusal test (near 1038) to an accepted edit"

[[checks]]
command = "tomlctl plan task-check --slug trustworthy-flow-runs --task 4"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/plan::records::tests::/)'"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/review::(apply|tier)::tests::/)'"
result = "pass"
```

## What changed

- `tomlctl/src/plan/records.rs`: `record_edit` now accepts `RecordKind::Handover`, with HANDOVER_KEYS as its key set. A `done` key is refused first, with a message that names `plan handover done <id>`. `write_key` writes through `upsert_handover(plan, 1, &row, None)`, so `plan handover set`'s validation applies (the reason vocabulary, a non-empty action). The docs for RecordEdit and apply_review_edit now name handovers. Test changes: the refusal case now targets a missing H9, and the new test `a_record_edit_writes_a_handover_key_but_never_done` was added.
- `tomlctl/src/review/tier.rs`: removed the clause that forced every handover target to Advisory. `is_user` now includes `RecordTarget::Handover`, so a handover edit is `user`, or `question` when it has no `new` or is advisory (D3). Updated the module doc. Replaced `a_handover_target_caps_at_advisory` with `a_handover_edit_is_the_users`.
- `tomlctl/src/review/apply.rs`: removed the handover refusal in `plan_row`. Handover joins the Decision|Contract arm of `target_edit`, whose inner match gains `RecordTarget::Handover => RecordKind::Handover`. Removed the stale "no verb writes a handover yet" arm. The test fixture plan gains handover H1. The new test `an_accepted_handover_edit_is_written` checks three things: F5 is refused without `--user-accepted`; F6 (`done`) is refused even with it; and an accepted F5 writes `done_when`, keeps the other keys and resolves the finding.
- `claude/skills/tomlctl/references/review-dispositions.md`: the tier list puts `handover:*` under question/user and drops it from advisory. The apply refusal list now names only a `handover:H<n>.done` target.

Tiers already stamped on stored findings are left as they are, because `stamp` still never overwrites them. The other docs that the handover-review note lists (plan-records.md:47, plan-risk.md, plan-flow.md:239) are outside this task's files and still say handovers are checked but never applied. Per Milestone A's direction those are B's to update (task 22 is bound by D3).
