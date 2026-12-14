Status: done — glimpse's Review, Optimise and Plan-review surfaces and the code only they reached are gone; keys are Tasks 1, Backlog 2, Inbox 3, Plan 4

```toml run-note
files_touched = [
  "glimpse/src/actions.rs",
  "glimpse/src/app.rs",
  "glimpse/src/cli.rs",
  "glimpse/src/flows.rs",
  "glimpse/src/keys.rs",
  "glimpse/src/ledger.rs",
  "glimpse/src/nav.rs",
  "glimpse/src/runtime.rs",
  "glimpse/src/source.rs",
  "glimpse/src/source/mode.rs",
  "glimpse/src/source/scan.rs",
  "glimpse/src/state.rs",
  "glimpse/src/surface.rs",
  "glimpse/src/watch.rs",
  "glimpse/src/writer.rs",
  "glimpse/src/view/details.rs",
  "glimpse/src/view/footer.rs",
  "glimpse/src/view/header.rs",
  "glimpse/src/view/items.rs",
  "glimpse/src/view/legend.rs",
  "glimpse/src/view/mod.rs",
  "glimpse/src/view/selector.rs",
]

[[deviations]]
what = "The item list keeps the Category and Effort columns in ItemColumn and draws them at zero width, so they never show"
why = "ItemColumn lives in config.rs, which this task does not hold, and a configured `columns` list naming them must still parse"
means = "delete code only removed surfaces reach"

[[deviations]]
what = "The promoted status class keeps the theme's `item_parked` token for its colour; the label and legend read `promoted`"
why = "Renaming the token changes a user-facing theme key and touches theme.rs and theme/sets.rs, outside the task's files"
means = "rename StatusClass::Parked to Promoted, labelled promoted"

[[deviations]]
what = "The flow selector lists flows only; with ledger-only flows and flow-less scopes gone, a selector row is a FlowEntry and the selector row enum was removed"
why = "Every other selector entry existed only to reach a removed surface"
means = ""

[[deviations]]
what = "The watcher's flow wake no longer names the file that changed, and the per-scope ledger watches and `Wake::Scope`/`Wake::NewScope` are gone"
why = "The file name only chose which flow ledger feed to re-read; no flow ledger feed remains, so the field had no reader"
means = ""

[[tangential]]
kind = "debt"
area = "glimpse/src/theme.rs"
summary = "Theme::severity and the severity_critical/warning/suggestion tokens, and Field::with_other in form.rs, are now dead code (two dead_code warnings)"
why = "Only the removed finding surfaces used them; removing the tokens retires user-facing theme keys, so it needs its own change with README and theme/sets.rs"

[[tangential]]
kind = "debt"
area = "glimpse/CLAUDE.md"
summary = "glimpse/CLAUDE.md and README.md still describe the review, optimise and plan-review surfaces, flow-less ledger scopes, per-scope miss streaks and Wake::NewScope"
why = "The docs now misdescribe the watcher, the selector and the write model"

[[tangential]]
kind = "debt"
area = "glimpse/src/config.rs"
summary = "ItemColumn::Category and ItemColumn::Effort can still be configured but are never filled"
why = "A config naming them gets an always-empty column; they could be dropped or warned about"

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 53"
result = "pass"

[[checks]]
command = "cargo test --manifest-path glimpse/Cargo.toml --bins (scratch workspace over HEAD tomlctl)"
result = "pass"
```

## What changed

- `ledger.rs`: `Kind` holds only `Backlog`; the finding and plan-review row builders, severities, efforts and the code/file anchors are gone. `StatusClass::Parked` is now `Promoted` (`promoted` maps to it; `resolved` to Done, `dismissed` to Declined).
- `surface.rs`: `Surface` is Tasks, Backlog, Inbox, Plan, keyed 1 to 4; groups and sorts lost severity, category, effort and file. Saved arrangements of removed surfaces are ignored when a state file is read (`state.rs` test `a_saved_state_naming_removed_surfaces_keeps_the_rest`).
- `keys.rs`: digits map through `Surface::from_digit`; `digits_one_to_four_switch_the_kept_surfaces` covers them.
- `actions.rs`, `writer.rs`: transition and classify writes, their forms, confirm dialogs and companion tables are gone; backlog triage, tier, focus and restore remain on `LedgerRef::Backlog`.
- `app.rs`, `runtime.rs`, `view/selector.rs`: scope switching, scope listings and ledger-only flows are gone; feeds are backlog, inputs and the flow's authored files.
- `watch.rs`, `source.rs`, `source/mode.rs`, `source/scan.rs`, `flows.rs`: flow-less ledger watch scopes, scope miss streaks, scope scans and the per-flow ledger file stats are gone; a flow is listed only with a task store.
- Views (`details`, `footer`, `header`, `items`, `legend`, `mod`) and `cli.rs`: drop the removed surfaces, columns and keys; footer and legend read `1-4`.
- Tests moved from review fixtures to backlog rows throughout.

## Checks

The task check exited 0. On the first call, the workspace clippy and both accept tests reported `noise`: sibling edits under `tomlctl/src/review/` did not compile. On the second call only `c26` was still noise, for the same reason. The lint and `c25` passed. To test glimpse apart from that breakage, I built it against HEAD's tomlctl in a scratch workspace. All 770 unit tests pass there, including both accept tests. Clippy is clean there apart from the two dead-code warnings above, which name files this task does not hold.

Process slips: I applied one rename in `ledger.rs` with `sed -i`, and rewrote one test in `view/selector.rs` with a scripted edit, before switching back to the Edit tool. Both diffs show only the intended change.

`glimpse/tests/cli.rs` still has review-ledger cases. They belong to another row and were not touched.
