Status: done — glimpse lists what each backlog item needs next, hides parked rows with the closed ones, and shows the four detail sections

```toml run-note
files_touched = [
    "glimpse/src/ledger.rs",
    "glimpse/src/surface.rs",
    "glimpse/src/config.rs",
    "glimpse/src/view/items.rs",
    "glimpse/src/view/details.rs",
    "glimpse/tests/fixtures/backlog.toml",
    "glimpse/src/nav.rs",
    "glimpse/src/view/legend.rs",
    "glimpse/src/cli.rs",
    "glimpse/README.md",
]

[[deviations]]
what = "The list, the need grouping and the need sort treat an item as unsorted when it has no `need` or its kind is `unsorted`, so an `unsorted`-kind row with a stored need reads `unsorted`. The details panel shows the stored need as it is, and no need when there is none."
why = "The design defines unsorted that way. Reading only an absent `need` would show the stored need in the list, but would put a row the design calls unsorted among the sorted ones."
means = "\"reading `unsorted` for an item nobody has sorted\" in the task detail"

[[deviations]]
what = "The closed classes are named once, in `StatusClass::is_closed`, which both the list and the jump now call."
why = "Adding the parked class to each of the two separate lists was the alternative, and the two could drift apart."
means = "\"nav.rs lists the closed classes by name\" in the task detail"

[[deviations]]
what = "The order of the needs (ready, decision, investigation, waiting) is a constant in `surface.rs`."
why = "tomlctl keeps its own list private to the crate, and exporting it means editing `tomlctl/src/lib.rs`, which another task holds. The cost is a second copy; a need missing from it still shows, ranked after the known ones."
means = ""

[[tangential]]
kind = "debt"
area = "glimpse/src/surface.rs"
summary = "glimpse holds its own copy of the backlog need vocabulary because tomlctl does not export `NEEDS`"
why = "Kinds and tiers are exported as `BACKLOG_KINDS` and `BACKLOG_TIERS`; a need added to tomlctl would sort after the known ones in glimpse until the copy is updated."

[[checks]]
command = "tomlctl plan task-check --slug flow-steering --task 15"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path glimpse/Cargo.toml --no-fail-fast -E 'test(/^(ledger|surface|config|nav|cli|writer|actions|state)::tests::/) or test(/^view::(items|details|legend|tests)::/) or test(/^app::tests::.*(column|backlog|group|sort|queue|filter)/)'"
result = "pass"
```

## What changed

- `ledger.rs`: rows read `need`, `waits_on`, `problem`, `proposal`, `value`, `settled_by`, `parked` and `park_reason`, in place of `context`. `Parked` is a status class of its own, and the park reason joins the companions.
- `surface.rs`: need is a grouping and a sort, after kind in both cycles; the defaults are unchanged. Unsorted items come last in either sort direction. The filter searches the four prose fields.
- `config.rs`, `view/items.rs`: a `need` column after kind, shown by default. A parked row draws `◌` in the declined style. A promoted row keeps its glyph, class key and colour.
- `view/details.rs`: Problem, Proposal, Value and Would settle it, each only when filled, where Description was. Need and what it waits on sit beside kind.
- `nav.rs`: a jump to a parked row shows the closed rows.
- `view/legend.rs`: a parked row in the items section. The group sample now reads `debt`, since `bug` is no longer a stored kind.
- `cli.rs`: only its tests changed; `--group` and `--sort` take `need` from the surface's own lists.
- `tests/fixtures/backlog.toml`: rewritten in the version 2 format, with a direction that has all four detail fields and a parked row that is waiting. Existing ids are kept, since the writer tests use them.
- `README.md`: the column, grouping, sort, glyph, filter and details text. The Writing section is untouched.

A column list saved by an earlier glimpse run hides the need column until it is ticked with `C`, as the tier and rank columns already behaved.

The narrow run covered 224 tests, including the writer, app and view tests that read the changed fixture or column list. The whole glimpse suite is left to the gate.
