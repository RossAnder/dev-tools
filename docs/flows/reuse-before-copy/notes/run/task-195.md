Status: done — the backlog stamps through io.rs, and the check on a new folder's place is written once

```toml run-note
files_touched = ["tomlctl/src/io.rs", "tomlctl/src/backlog/schema.rs", "tomlctl/src/backlog/add.rs", "tomlctl/src/backlog/compact.rs", "tomlctl/src/backlog/relate.rs", "tomlctl/src/backlog/edit.rs", "tomlctl/src/backlog/reconcile.rs", "tomlctl/src/backlog/seen.rs", "tomlctl/src/backlog/focus.rs", "tomlctl/src/backlog/triage.rs"]

[[provides]]
symbol = "io::restamp"
path = "tomlctl/src/io.rs"
use = "stamp a store's root date key, usually io::LAST_UPDATED, with a day the caller gives"
changed = ""

[[provides]]
symbol = "io::restamp_today"
path = "tomlctl/src/io.rs"
use = "stamp a store's root date key with today"
changed = "a root that is no table is refused, where it was skipped in silence"

[[reuse]]
need = "stamp the backlog's last_updated with a given day"
found = "tomlctl/src/io.rs restamp_today"
did = "extended"

[[reuse]]
need = "whether a folder that does not exist yet lies under .claude/"
found = "tomlctl/src/io.rs path_under_root"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 195"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --lib -E 'test(restamp_writes_the_day) | test(a_refused_write_past_a_missing) | test(containment_admits_a_missing_leaf) | test(/^backlog::/)'"
result = "pass"
```

## What changed

- `tomlctl/src/io.rs`: `restamp` takes the day, refuses a root that is no table and keeps a date held as text as text. `restamp_today` keeps its signature and calls it. `ensure_parent_under_claude` asks `path_under_root`. One new unit test covers `restamp` for a date, a text, a missing key and a root that is no table.
- `tomlctl/src/backlog/schema.rs`: `stamp_root` and `FIELD_LAST_UPDATED` are gone.
- The other backlog files: each stamp call and test uses `io::restamp` and `io::LAST_UPDATED`, with the same day as before.

## What users see changed

- A backlog store edited by hand to hold `last_updated` as text keeps it as text when a verb stamps it, where it was turned into a date before.
- The refusal of a root that is no table reads `root is not a table`, without the name `backlog.toml`. A parsed TOML file always has a table for its root, so no command should reach it.

## Security

`ensure_parent_under_claude` guards directory creation. `path_under_root` makes the same comparison the function wrote out: the folder's `canonical_anchored` form must start with the canonical `.claude/`, and either side having no canonical form means no. The later checks in `guard_write_path` are untouched. The one difference is order: the repository root is now resolved before the folder, so a root that cannot be resolved is reported even for a folder with a `..` past a missing directory. That path was already refused. The tests that a refused write creates nothing outside `.claude/` and that containment refuses an escape both pass.
