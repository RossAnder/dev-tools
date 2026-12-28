Status: done — plan check no longer reads a new extensionless file as a folder holding UI capture paths

```toml run-note
files_touched = ["tomlctl/src/generated.rs", "tomlctl/src/plan/check.rs", "tomlctl/tests/plan_check.rs"]

[[provides]]
symbol = "generated::PathGlobs::touches_unguessed"
path = "tomlctl/src/generated.rs"
use = "whether a files entry falls under config globs, opening a folder only when a trailing slash or the disk says it is one"
changed = ""

[[reuse]]
need = "match a files entry against the capture globs without guessing that it is a folder"
found = "tomlctl/src/generated.rs PathGlobs::touches"
did = "extended"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 212"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^plan_check::.*(ui_|check_ui)/) or test(/generated::tests/)'"
result = "pass"
```

## What changed

- `tomlctl/src/generated.rs`: `PathGlobs::touches_unguessed` sits beside `touches`. Both call one private body, `touches_when`, and differ only in which path kinds open as a folder. `touches` answers as before, so generators and owners see no change.
- `tomlctl/src/plan/check.rs`: `ui_scope_findings` and the capture-path test in `ui_findings` call the new method.
- `tomlctl/tests/plan_check.rs`: `Makefile`, `.gitignore` and `bin/tool` under `**/*.vue` leave the plan clean, and a row naming `Makefile` keeps its exemption from `plan/ui-accept-structural`. The existing `web/` under `web/*.vue` case still warns.

A new folder named without a trailing slash, such as `web` before it exists, is no longer read as a folder by these two UI checks. It counts once it is written `web/` or is on disk. This follows from the fix the finding specifies.

The finding's own reproducer was not run here: it belongs to the gate.
