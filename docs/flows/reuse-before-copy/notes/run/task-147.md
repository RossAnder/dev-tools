Status: done — a gate holds its `paths` as a `PathGlobs`, and gates_config.rs builds no glob set over paths

```toml run-note
files_touched = ["tomlctl/src/gates_config.rs", "tomlctl/src/generated.rs"]

[[provides]]
symbol = "generated::PathGlobs"
path = "tomlctl/src/generated.rs"
use = "a config's path globs: `touches` for a row's entry, `is_match` for a known file's canonical path, `is_empty`"
changed = "derives Debug; nothing else"

[[provides]]
symbol = "gates_config::Gate::covers"
path = "tomlctl/src/gates_config.rs"
use = "whether a gate's `files` and `fix` forms apply to a path"
changed = ""

[[reuse]]
need = "compile a gate's `paths` globs and match a canonical path against them"
found = "tomlctl/src/generated.rs PathGlobs"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 147"
result = "pass"
```

## What changed

- `tomlctl/src/gates_config.rs`: `Gate::paths` is a `PathGlobs`, built by `PathGlobs::new`, and
  `covers` still puts the path in its canonical form before asking `is_match`. The file's own
  `GlobSet` build is gone. A new test pins the refusal of a glob that does not parse: the gate,
  `paths` and the glob.
- `tomlctl/src/generated.rs`: `PathGlobs` derives `Debug`, which `Gate` needs.

## The root

`PathGlobs::new` takes a root that only `touches` reads, and no gate calls `touches`. `load` and
`load_at_head` both have the real root, so it is passed down through `parse`, `read` and
`parse_gate`, as the generators config does. A placeholder root would have saved three parameters,
but a later `touches` on a gate would then have looked entries up in the wrong place without saying
so. The tests go through a small `parse` with a root that does not exist, as the generated-file
tests do.

## What a user sees changed

Which paths a gate covers, the refusal of a glob that does not parse, and `path_globs` are as before.
The one difference is a set of globs that each parse but cannot be compiled together: its message
now has no colon after `paths`, as in the other configs that use `PathGlobs`.
