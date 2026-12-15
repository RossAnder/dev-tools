Status: done — glimpse's action menu takes, parks, reopens and rejects directions, and undo puts each one back

```toml run-note
files_touched = [
    "glimpse/src/actions.rs",
    "glimpse/src/writer.rs",
    "glimpse/src/app.rs",
    "glimpse/CLAUDE.md",
    "glimpse/README.md",
]

[[deviations]]
what = "A parked item of any kind offers taken, open, dismissed and resolved."
why = "The detail says \"a parked item\" without naming a kind, and the command line can park any kind. Limiting the moves to parked directions would leave other parked items with no move in glimpse; leaving out dismiss and resolve would make rejecting a parked item two moves."
means = ""

[[deviations]]
what = "Taking leaves out a row that is already open, ready and taken, and says \"nothing to change\" when no row is left. The menu still offers the move."
why = "Such a take changes at most the date, and on the same day nothing, so no read would clear the row's saving mark. The tier edit already leaves out unchanged rows the same way. Hiding the move instead would take it away from a mixed selection."
means = ""

[[checks]]
command = "tomlctl plan task-check --slug flow-steering --task 16"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path glimpse/Cargo.toml --no-fail-fast -E 'test(/^(actions|writer|runtime|app|view::form|view::tests)::/)'"
result = "pass"
```

## What changed

- `actions.rs`: the moves offered now depend on the row's kind as well as its status. An open direction lists `taken`, `parked`, `dismissed`, `resolved`; other open items are unchanged. A mixed selection offers what every row shares. A move carries the status it lands on apart from its menu label, since a taken item ends `open`. Undoing a take also restores `need` and `waits_on`. The capture form reads its kinds from tomlctl, without `unsorted`.
- `app.rs`: a move that asks for nothing is written as soon as it is picked, with no form.
- `writer.rs`: only tests changed. They run a take, a park, a reopen and a dismissal, each with its undo, through the real tomlctl write path, and check the stored row comes back exactly.
- `CLAUDE.md`, `README.md`: what glimpse may now write, that item text is still not among it, and the new moves.

`runtime.rs` needed no edit: its tests use rows without a kind, whose menu is unchanged.

`taken` is the first entry on a direction, so `m` then `Enter` takes it at once; `u` undoes that.

The narrow run covered 167 tests. The whole glimpse suite is left to the gate.
