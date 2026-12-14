Status: done — review sync-v1, export-v1, the exported status with its link fields and stats --outcomes are cut, with the one store that used them

```toml run-note
files_touched = [
  "tomlctl/src/review/sync.rs",
  "tomlctl/src/review/export.rs",
  "tomlctl/src/review/mod.rs",
  "tomlctl/src/review/fields.rs",
  "tomlctl/src/review/stats.rs",
  "tomlctl/src/review/schedule.rs",
  "tomlctl/src/review/store.rs",
  "tomlctl/src/review/resolve.rs",
  "tomlctl/src/review/query.rs",
  "tomlctl/src/review/digest.rs",
  "tomlctl/src/review/triage.rs",
  "tomlctl/tests/review_triage.rs",
  "tomlctl/tests/review_resolve.rs",
  ".claude/flows/jiggly-exploring-robin",
]

[[deviations]]
what = "Cut retired_links with Finding::retire_link, is_retired and unretire_link, and fields::LINK_FIELDS and FindingStatus::is_syncable"
why = "retired_links held only `<export_ledger>#<exported_as>` entries and retire_link read exported_as; with the link fields gone every one of them is dead v1 export vocabulary. No review store outside jiggly-exploring-robin holds retired_links"
means = ""

[[deviations]]
what = "Moved the `description` helper from export.rs into schedule.rs, its only remaining caller"
why = "schedule.rs imported it from the module this task deletes"
means = ""

[[deviations]]
what = "stats --calibration no longer draws v1-wontfix exemplars (from v1 ledgers or `v1: ` sync reasons); user_dismissal no longer filters the sync prefix; Loaded lost its now-unread path and scope"
why = "Both sources came only from sync-v1 and v1 ledgers; review.md already documents calibration as user dismissals and audit overturns only"
means = ""

[[deviations]]
what = "Tests that seeded the cut status now seed `scheduled`, another settled status: triage_refuses_a_settled_finding and contested_row_merges_and_records_outcome. reopen_retires_the_v1_link became reopen_clears_the_resolution, keeping its reopen-from-resolved assertions without the link fields"
why = "`scheduled` is settled for triage and maps refuted to contested in resolve, as `exported` did, so each test keeps what it guarded"
means = ""

[[tangential]]
kind = "debt"
area = "tomlctl/src/review/fields.rs"
summary = "VERDICT_BY still lists `sync` (also verdict.rs --by help and review.md), though no verb writes a sync verdict any more"
why = "Leftover sync vocabulary; cutting it touches verdict.rs, review.md and capabilities, outside this task"

[[tangential]]
kind = "debt"
area = "claude/skills/tomlctl/references/review.md"
summary = "review stats output shape still names `outcomes?` though --outcomes is cut"
why = "Docs drift; the flag-table lint does not catch an output key"

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 58"
result = "pass"
```

## What changed

- `tomlctl/src/review/sync.rs`, `export.rs`: deleted, with their `mod` lines, `ReviewOp::SyncV1` and `ReviewOp::ExportV1` and their dispatch arms in `mod.rs`.
- `fields.rs`: `FindingStatus::Exported`, `is_syncable`, `LINK_FIELDS`, and the `exported_as`, `export_ledger` and `retired_links` field rows and their projection-table rows are gone; unit tests updated.
- `store.rs`: `retire_link`, `is_retired`, `unretire_link` and `retired_entry` are gone.
- `stats.rs`: `--outcomes` and its v1 link join are gone; calibration reads dismissals and audit overturns only.
- `schedule.rs`: owns `description`; v1 wording dropped.
- `resolve.rs`, `digest.rs`, `query.rs`: `Exported` and `exported_as` dropped from the outcome table, DISPOSITIONS and the `--status` help.
- `triage.rs`: the `retire_link` call on reopen deleted.
- `tomlctl/tests/review_triage.rs`, `review_resolve.rs` (added to this task's files by the replan): fixtures moved off the cut status, as the deviation above says.
- `.claude/flows/jiggly-exploring-robin`: removed with `rm -r`.

This run continued an earlier attempt that left the source cut in place and failed on the two test files. The task check now passes (18 checks). The guard accept check over the review test modules is left to the gate.

Carried from the earlier attempt: it ran `git rm --cached tomlctl/src/review/sync.rs`, so that file's deletion is staged in the index. That matches the intended final state, but the orchestrator should know before it commits that the index is not clean.

Not mine to fix (sibling files): `tomlctl/tests/review_sync.rs`, `review_export.rs` and `review_stats.rs` still use the cut verbs and fields, and `tomlctl/src/cli/types/mod.rs` and `tomlctl/tests/capabilities.rs` still list `review_sync_v1`, `review_export_v1` and `review_plan_outcomes` among capabilities. Other rows hold those files.
