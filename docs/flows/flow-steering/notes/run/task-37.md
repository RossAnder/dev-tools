Status: done — all ten findings are fixed, with one extra test file granted by request

```toml run-note
files_touched = [
  "claude/skills/plan-engine/references/approve.md",
  "claude/skills/tomlctl/references/plan.md",
  "claude/skills/tomlctl/references/backlog.md",
  "tomlctl/src/plan/approve.rs",
  "tomlctl/src/backlog/schema.rs",
  "tomlctl/src/lib.rs",
  "tomlctl/src/cli/types/backlog.rs",
  "tomlctl/tests/plan_lifecycle.rs",
  "tomlctl/tests/plan_approve.rs",
  "glimpse/src/surface.rs",
  "glimpse/src/config.rs",
  "glimpse/src/theme.rs",
  "glimpse/src/view/items.rs",
  "glimpse/src/view/details.rs",
  "glimpse/src/view/legend.rs",
]

[[checks]]
command = "tomlctl plan task-check --slug flow-steering --task 37"
result = "pass"

[[checks]]
command = "cargo nextest run --no-fail-fast --manifest-path tomlctl/Cargo.toml -E 'test(/^plan_lifecycle::/) | test(/^plan_approve::/) | test(/^backlog_read::/)'"
result = "pass"

[[checks]]
command = "cargo test --manifest-path glimpse/Cargo.toml --bins item_tokens_default_to_palette_colours"
result = "pass"
```

## What changed

- `approve.md`, step 4 (F150): a paragraph before the stop rule says a diff moving `schema_version` from 1 to 2 is this planning's own conversion, that the renamed keys and kinds and the added tags never stop the step, and that only items changed in another way are judged. The close reports the count and the backup. The conversion table is linked, not restated.
- `plan/approve.rs`, `plan.md`, `plan_lifecycle.rs`, `plan_approve.rs` (F196): each handover in `plan gate` carries `blocks`, `[]` when it holds nothing back. The finding still held after the earlier change to `gate_report`, which touched only milestones. The lifecycle test sets `blocks` on H1 after the tasks exist, because `handover set` refuses a task id the store lacks.
- `schema.rs`, `lib.rs`, `surface.rs` (F103): `NEEDS` is public, exported as `BACKLOG_NEEDS`, and glimpse ranks needs by it.
- `theme.rs`, `view/items.rs`, `view/details.rs`, `view/legend.rs` (F104): `Theme::item_status` takes a `StatusClass` and matches it exhaustively; `class_name` is gone and no colour changed. The theme test also covers `Parked`.
- `config.rs`, `view/items.rs`, `surface.rs` (F105): the stale doc comments are corrected or deleted.
- `cli/types/backlog.rs` (F118, F119, F140): the `--touching` comment and the `focus --dry-run` help are corrected, and `--need` takes its values from `NEEDS`.
- `backlog.md` (F120, F169): the stderr sentence is deleted and the `--kind` row says what `add` stores.

## Request

Q7 asked for `tomlctl/tests/plan_approve.rs`, whose gate report test compares each handover object in full. Ruling: granted. The one line added there expects `"blocks": []`.
