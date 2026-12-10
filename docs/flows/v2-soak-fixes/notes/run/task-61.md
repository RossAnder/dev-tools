Status: done — xtask honours cargo's install.root, reports the restore outcome truthfully, and place has tests

```toml run-note
files_touched = ["xtask/src/main.rs"]

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 61"
result = "pass"

[[checks]]
command = "cargo test --manifest-path xtask/Cargo.toml"
result = "pass"
```

## What changed

xtask/src/main.rs:
- `bin_dir` now reads `[install] root` from the `.cargo/config.toml` or `config` files above the repo root and under the cargo home (nearest wins), between CARGO_INSTALL_ROOT and CARGO_HOME. A small line scanner, `install_root_setting`, does the read because xtask has no dependencies.
- `place`'s failed-move error now says "the old one is back", "the old copy is left at <aside path>" or "nothing was installed", according to what happened.
- Added tests for `place` (replace and fresh install) and for `install_root_setting`.

The task check ran no checks, because no gate's files form covers xtask. I ran the xtask tests by hand: 7 passed. rustfmt --check printed no diff.
