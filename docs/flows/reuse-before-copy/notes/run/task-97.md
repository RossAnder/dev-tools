Status: done — one `site_path` takes the position off a site, a citation and a backlog item's evidence

```toml run-note
files_touched = [
  "tomlctl/src/convert.rs",
  "tomlctl/src/backlog/normalise.rs",
  "tomlctl/src/review/bounds.rs",
  "tomlctl/src/review/fields.rs",
  "tomlctl/src/review/reconcile.rs",
]

[[deviations]]
what = "citation_path gives empty text for a citation that is a position alone, such as `:44`, instead of passing on the whole text site_path returns"
why = "path_problem refuses an empty path but not `:44`, so calling site_path alone would have started accepting a citation that names no file. The alternative, a rule in path_problem, would have reached every path field."
means = "citation_path takes `#id` off first and then calls site_path"

[[provides]]
symbol = "convert::site_path"
path = "tomlctl/src/convert.rs"
use = "the path of a `path:line` site, less a line, range, column or comma list"
changed = "takes the place of review::fields::instance_path; a comma list on a finding's instance is now taken off too"

[[provides]]
symbol = "review::fields::citation_path"
path = "tomlctl/src/review/fields.rs"
use = "the path a verdict's citation names, for its path check"
changed = "a citation with a column or a comma list is read as its bare path, and `#id` comes off before the position"

[[provides]]
symbol = "backlog::normalise::evidence_components"
path = "tomlctl/src/backlog/normalise.rs"
use = "the path components of the file an evidence entry names"
changed = "a suffix that does not start with a digit, such as `:-5`, stays, and `:44` alone gives one component where it gave none"

[[reuse]]
need = "take a position off a path"
found = "tomlctl/src/review/fields.rs instance_path, moved to convert.rs as site_path"
did = "extended"

[[tangential]]
kind = "debt"
area = "tomlctl/src/backlog/evidence.rs"
summary = "classify recognises a source pointer in an evidence file name by its own rule, which takes a line or a column but no range or comma list"
why = "a name such as `a.rs:3-9` is not classed as a source pointer, though the same position is recognised everywhere else"
proposal = "class a name as a source pointer when site_path returns less than the whole name"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 97"
result = "pass"
```

## What changed

- `convert.rs`: `site_path` and its test, which holds every case of the old `instance_path` test plus the comma list.
- `review/fields.rs`: `instance_path` is gone and `edited_paths` calls `site_path`. `citation_path` takes `#id` off and then calls it. A new test checks that a citation and an instance of one site give the same path.
- `review/bounds.rs` and `review/reconcile.rs`: call `site_path`.
- `backlog/normalise.rs`: `evidence_components` splits what `site_path` gives. The cases in `backlog/check.rs` are unchanged.

`parse_citation` in `review/query.rs` is left as it was.

## Citations, which verdicts are checked with

A column or a comma list on a verdict's citation is now part of the accepted form. The old reader did not refuse most of these: it checked the path with some of the position still on it (`a.rs:12` for `a.rs:12:7`, and all of `a.rs:1,5-9`). The path is now checked bare. So a comma list after a one-letter file name, once refused as a drive prefix, passes, and one after a path that ends in `..` is refused. `review show` still prints no excerpt for a comma list, since `parse_citation` reads a line or a range only.

## Checks

The first task check could not compile the crate, on errors only in files another task holds. The second passed all ten checks.
