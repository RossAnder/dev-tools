Status: done — `.claude/gates.toml` loader (working tree and HEAD) with unit tests, and its reference page linked from the tomlctl SKILL.md

```toml run-note
files_touched = ["tomlctl/src/gates_config.rs", "tomlctl/src/lib.rs", "claude/skills/tomlctl/references/gates-config.md", "claude/skills/tomlctl/SKILL.md"]

[[deviations]]
what = "load_at_head resolves the blob with `git rev-parse --verify --quiet HEAD:./.claude/gates.toml` and reads it with `git cat-file blob`, instead of a single `git show HEAD:<path>`"
why = "rev-parse exits 1 with no output for both a missing path and an unborn HEAD, so an absent file is told apart from a git failure (exit 128) without parsing stderr; `git show` fails the same way for both. The git call also clears GIT_DIR and the other discovery variables, as test_support::git_command does, so a run from inside a git hook still reads the repo at `root`."
means = "Model the loader on tomlctl/src/generated.rs"

[[deviations]]
what = "Entries carry no id, so a refusal names an entry as `gate[<index>] (match \"<regex>\")` or `transient[<index>]` with the key"
why = "The documented shape has no id key; the index and match together are what a reader can find in the file. Alternative weighed: index alone, which is harder to find in a long file."
means = "naming the entry"

[[deviations]]
what = "Beyond the refusals the detail lists, the loader also refuses an unknown top-level key, a blank or non-string optional key, a non-positive or non-integer timeout_s, a non-boolean build_lock, an empty `paths` array and a bad `paths` glob or `transient` regex"
why = "Each is the same refuse-by-name rule generated.rs applies to its own keys. `paths` given without a `files` or `fix` form is accepted, since the design does not forbid it."
means = "Model the loader on tomlctl/src/generated.rs"

[[deviations]]
what = "`#![allow(dead_code)]` at the module head"
why = "The readers (runner recognise, gate-list, task-check, plan check, audits) are other tasks; without the allow the new accessors warn under clippy. plan/claims.rs uses the same allow."
means = ""

[[checks]]
command = "cargo clippy --manifest-path tomlctl/Cargo.toml --all-targets"
result = "pass"

[[checks]]
command = "rustfmt --edition 2024 --check tomlctl/src/gates_config.rs"
result = "pass"

[[checks]]
command = "rustfmt --edition 2024 --check < tomlctl/src/lib.rs"
result = "pass"

[[checks]]
command = "test -f claude/skills/tomlctl/references/gates-config.md"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-tests=fail -E 'test(/gates_config::/)'"
result = "not-run"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "not-run"
```

## What changed

- `tomlctl/src/gates_config.rs` (new): `CONFIG`, `Tier`, `Gate` (every documented key, plus `matches(command)` and `covers(path)`), `GatesConfig` (`entries()`, `lookup(command)` returning the first `[[gate]]` in file order whose `match` finds a match, `is_transient(text)`, `is_empty()`), `load(root)` for the working tree and `load_at_head(root)` for the file as committed at HEAD. An absent file, a HEAD without it, and an unborn HEAD all read as an empty config. Unit tests under `gates_config::tests::*` cover every key, the lookup order, path matching, each refusal naming its entry, and both HEAD cases against a temporary git repo.
- `tomlctl/src/lib.rs`: `mod gates_config;`.
- `claude/skills/tomlctl/references/gates-config.md` (new): the file shape, the key table, the `files`/`fix` placeholder rules, what the loader refuses, the working-tree-or-HEAD rule and the readers.
- `claude/skills/tomlctl/SKILL.md`: a References entry for the new page, after `generated.md`.

No verb calls the loader yet, so no output changes in any project.

## Checks not run

The narrow nextest run, and the dispatch-tests subset CLAUDE.md asks for after a `claude/**/*.md` edit, both failed to compile, twice. The only errors were in `tomlctl/src/gate/base.rs` (`resolve_at` given `&Option<PathBuf>`), a sibling's in-flight edit. Before that break, `cargo clippy --all-targets` compiled this module and its tests clean. The gate runs both checks.
