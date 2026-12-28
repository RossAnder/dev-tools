Status: done — `cargo xtask migrate` reads each repository's own git status whatever GIT_DIR and GIT_WORK_TREE say

```toml run-note
files_touched = ["xtask/src/migrate/classify.rs", "tomlctl/src/git_stdin.rs", "tomlctl/src/migrate_support.rs", "xtask/tests/migrate.rs"]

[[provides]]
symbol = "migrate_support::git_at"
path = "tomlctl/src/migrate_support.rs"
use = "start git for one repository from outside tomlctl, cleared of the variables that name another"
changed = ""

[[reuse]]
need = "start git for one root, clear of inherited repository variables"
found = "tomlctl/src/git_stdin.rs git_at"
did = "extended"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 125"
result = "pass"

[[checks]]
command = "cargo test --locked -p xtask --test migrate"
result = "pass"

[[checks]]
command = "cargo test --locked -p xtask --bins migrate::classify"
result = "pass"
```

## What changed

- `tomlctl/src/git_stdin.rs`: `git_at` is `pub`. Its body is unchanged, so its present users see no difference.
- `tomlctl/src/migrate_support.rs`: re-exports `git_at`; the module header mentions it.
- `xtask/src/migrate/classify.rs`: `dirty_paths` starts its status call from `migrate_support::git_at(root)` with the same arguments. The `Command` import moved into the test module, its only remaining user, and the module header's list of what tomlctl is called for is brought up to date.
- `xtask/tests/migrate.rs`: `a_dirty_repo_is_blocked_though_the_environment_names_a_clean_one` runs `--apply` over a dirty repository with both variables naming a clean one, and expects it blocked, unchanged and with no backup. Run before the fix, it failed with the dirty repository reported `ready` and then migrated.

## Checks

All 8 tests of `xtask/tests/migrate.rs` pass, and so do the 17 unit tests the `migrate::classify` filter selects. The unit tests failed to build twice first, on type errors only in `tomlctl/src/plan/check.rs` and `tomlctl/src/review/survey.rs`, which other running tasks held.
