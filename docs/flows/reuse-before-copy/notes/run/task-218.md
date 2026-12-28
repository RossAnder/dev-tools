Status: done — plan approve and the review tier read the design folder's name from `DESIGN_DIR`

```toml run-note
files_touched = [
  "tomlctl/src/plan/authored.rs",
  "tomlctl/src/plan/approve.rs",
  "tomlctl/src/review/tier.rs",
]

[[provides]]
symbol = "plan::authored::DESIGN_DIR"
path = "tomlctl/src/plan/authored.rs"
use = "where a flow's design files sit, relative to its authored directory"
changed = ""

[[reuse]]
need = "the name of a flow's design folder"
found = "tomlctl/src/plan/authored.rs DESIGN_DIR"
did = "extended"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 218"
result = "pass"
```

## What changed

- `tomlctl/src/plan/authored.rs`: `DESIGN_DIR` is `pub(crate)`, so the review modules can reach it. Its value is the same, and its present users see no difference.
- `tomlctl/src/plan/approve.rs`: `COMMITTED_AUTHORED` is `[BRIEF_FILE, DESIGN_DIR]`.
- `tomlctl/src/review/tier.rs`: `named_paths` tests `file.starts_with(DESIGN_DIR)`.

No behaviour changes. The `design/` left in non-test code under `tomlctl/src` is in comments and messages only.
