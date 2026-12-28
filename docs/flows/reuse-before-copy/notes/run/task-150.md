Status: done — path containment, verdict prose flags and store date stamps each go through the one io.rs helper

```toml run-note
files_touched = ["tomlctl/src/io.rs", "tomlctl/src/review/verdict.rs", "tomlctl/src/inputs.rs", "tomlctl/src/concern_owners.rs"]

[[provides]]
symbol = "io::restamp_today"
path = "tomlctl/src/io.rs"
use = "stamp a store's root date key, usually io::LAST_UPDATED, with today"
changed = ""

[[provides]]
symbol = "io::path_under_root"
path = "tomlctl/src/io.rs"
use = "whether a path that may not exist yet lies under a root"
changed = "a path with a `..` after a missing directory is reported as not contained"

[[reuse]]
need = "the canonical form of a path that may not exist yet"
found = "tomlctl/src/io.rs canonical_anchored"
did = "called"

[[reuse]]
need = "read a prose flag or its -file twin"
found = "tomlctl/src/io.rs read_prose"
did = "called"

[[reuse]]
need = "stamp a store's last_updated"
found = "tomlctl/src/io.rs restamp_today"
did = "extended"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 150"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(a_refused_write_past_a_missing) | test(containment_admits_a_missing_leaf) | test(/^review_verdict::/)'"
result = "pass"
```

## What changed

- `tomlctl/src/io.rs`: `path_under_root` and `ensure_parent_under_claude` call `canonical_anchored` instead of climbing by hand. `restamp_today` and `LAST_UPDATED` are `pub(crate)`. One new unit test checks that a refused write to `.claude/new/../../outside/f.toml` creates no directory, and the containment test gained a `..` past a missing directory.
- `tomlctl/src/review/verdict.rs`: `single` reads `--rationale` and `--fix-sketch` through `read_prose`.
- `tomlctl/src/inputs.rs` and `tomlctl/src/concern_owners.rs`: the write closures stamp through `restamp_today`.

## What users see changed

- Containment: a `..` in the part of a path that does not exist is refused, and a refused write no longer leaves directories outside `.claude/`. This only tightens the boundary: the resolved path must still start with the canonical root, symlinks are still resolved on the existing part, and `guard_write_path`'s later checks are untouched. On Windows the system may resolve such a `..` itself, in which case the resolved path is what is judged.
- `review verdict`: a blank `--rationale` or `--fix-sketch` is refused by flag name, and a missing file behind either `-file` flag is `not_found`.
- The inputs and owners stores: a `last_updated` held as a string stays a string when stamped, where it was turned into a date before.

The accept check is the gate's and was not run here. The two `review verdict` refusals above have no new test: `tomlctl/tests/review_verdict.rs` is not among this task's files.
