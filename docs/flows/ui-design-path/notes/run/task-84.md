Status: done — every project config reads a path entry by `PathGlob` in generated.rs, as a glob and as the path it spells out

```toml run-note
files_touched = [
  "tomlctl/src/generated.rs",
  "tomlctl/src/design/mod.rs",
  "tomlctl/src/design/looks.rs",
  "tomlctl/src/ui_capture.rs",
  "tomlctl/src/capture/shapes.rs",
  "claude/skills/tomlctl/references/owners.md",
]

[[provides]]
symbol = "generated::PathGlob"
path = "tomlctl/src/generated.rs"
use = "one path entry of a config: whether it matches a repo-relative path, as a glob or as the path it spells out"
changed = "moved from the design module; its matching is the same, and `length` is a method"
owns = "matching repo-relative path globs from a config"

[[provides]]
symbol = "generated::PathGlobs"
path = "tomlctl/src/generated.rs"
use = "the path entries of one config key, asked of a file (`is_match`) or of a file or folder (`touches`)"
changed = "an entry of generated.toml, gates.toml, owners.toml or ui-capture.toml also matches the path it spells out, and `touches` also accepts a folder that holds that path"

[[provides]]
symbol = "ui_capture::Shape::fixture"
path = "tomlctl/src/ui_capture.rs"
use = "the fixtures of one `[[shapes]]` entry"
changed = "a fixture entry also matches the path it spells out, and the `missing` fault names the entry as written, a leading `./` or trailing `/` included"

[[reuse]]
need = "one rule for a config's path entry"
found = "tomlctl/src/design/mod.rs PathGlob::matches; tomlctl/src/generated.rs PathGlobs and path_glob"
did = "extended"

[[reuse]]
need = "whether a folder holds the spelled-out path"
found = "tomlctl/src/plan/claims.rs owns_folded"
did = "called"

[[tangential]]
kind = "debt"
area = "claude/skills/tomlctl/references"
summary = "generated.md (`inputs`), gates-config.md (`paths`), design.md (the paragraph on paths and globs) and the ui-capture skill (`paths`, `shapes`) do not say that an entry also matches the path it spells out"
why = "a reader of those pages may escape a bracket that needs no escape"
proposal = "say it once in each, as the `paths` row of owners.md does"

[[tangential]]
kind = "question"
area = "tomlctl/src/generated.rs"
summary = "a path whose brackets are no valid glob, such as `web/[my-app]/a.css` with its reversed range `y-a`, is still refused as a glob that does not parse"
why = "a real path can be refused until its bracket is escaped, as before this change"

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 84"
result = "pass"
```

## What changed

- `generated.rs`: `PathGlob` moved here from the design module. `PathGlobs` now holds a list of `PathGlob` in place of a `GlobSet`, so both match through `PathGlob::matches`. `touches` also accepts a folder that owns an entry's spelled-out path. `path_glob` is private now that no other module calls it. A new test covers bracketed and escaped entries, letter case, the folders above them and a bracket still read as a class.
- `design/mod.rs`, `design/looks.rs`: use the shared `PathGlob`; the design module's own is gone. What `design.toml` matches is unchanged.
- `ui_capture.rs`, `capture/shapes.rs`: the `[[shapes]]` fixtures go through `PathGlob` too, which needed no new option.
- `owners.md`: the `paths` cell says a path may be written as it is, that an escape still works, and when one is still needed.
- `tests/design.rs` needed no edit: its test of a token file with brackets already covers the design side.

## What present users see

Nothing an entry matched has stopped matching, since the glob half is built as before and the spelled-out path is only added. What is new:

- `generated.toml`: a row that edits `web/[slug]/a.css`, or a folder above it, now touches a generator whose `inputs` names that path.
- `gates.toml`: a `files` or `fix` form now applies to such a file.
- `owners.toml`: an entry whose `paths` names such a path is now found for it. The escaped globs tomlctl writes itself match as before.
- `ui-capture.toml`: such a path in `paths` now counts as a UI path in the plan check and the review survey.

The spelled-out path is the whole entry, so `web/[slug]/**` still reads its bracket as a class; that bracket needs the escape.

The integration tests over these configs (`tomlctl/tests/`) were not run here; they are left to the milestone's gate.
