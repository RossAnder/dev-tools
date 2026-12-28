Status: done — the project settings path is written once, as `layout::SETTINGS_FILE`

```toml run-note
files_touched = [
    "tomlctl/src/layout.rs",
    "tomlctl/src/migrate_support.rs",
    "tomlctl/src/flow/tracking.rs",
    "tomlctl/src/plan/holders.rs",
    "xtask/src/migrate/mod.rs",
    "xtask/src/migrate/apply.rs",
    "xtask/src/migrate/discard.rs",
    "xtask/src/migrate/report.rs",
    "xtask/src/migrate/classify.rs",
]

[[provides]]
symbol = "layout::SETTINGS_FILE"
path = "tomlctl/src/layout.rs"
use = "the repo-relative path of the project's Claude Code settings file"
changed = ""

[[reuse]]
need = "the repo-relative path of the project's settings file"
found = "xtask/src/migrate/mod.rs SETTINGS"
did = "extended"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 245"
result = "pass"
```

## What changed

- `tomlctl/src/layout.rs`: added the public constant `SETTINGS_FILE` beside `REGISTRY_STORE`.
- `tomlctl/src/migrate_support.rs`, `tomlctl/src/flow/tracking.rs`, `tomlctl/src/plan/holders.rs`: use it in place of their own spellings of the path.
- `xtask/src/migrate/mod.rs`: removed `SETTINGS` and repointed the doc link of `PLANS_DIRECTORY_KEYS`.
- `xtask/src/migrate/{apply,discard,report,classify}.rs`: use `layout::SETTINGS_FILE`. The task check reformatted `apply.rs`.
