Status: done — the slug-free `tomlctl gate` group with `gate base add` and `gate base remove`, tests, output cases and its reference

```toml run-note
files_touched = ["tomlctl/src/gate/mod.rs", "tomlctl/src/gate/base.rs", "tomlctl/src/lib.rs", "tomlctl/src/cli/types/cmd.rs", "tomlctl/src/cli/dispatch.rs", "tomlctl/tests/gate_base.rs", "tomlctl/tests/it.rs", "tomlctl/tests/output_options.rs", "claude/skills/tomlctl/references/gate.md", "claude/skills/tomlctl/SKILL.md"]

[[deviations]]
what = "A relative --at is resolved from the repo root, not the working directory"
why = "the design leaves it open; the in-process test runner cannot change directory, and every other path the verb takes (--link, --copy) is repo-relative already"
means = "design/gate.md#gate-base (unstated)"

[[deviations]]
what = "gate base remove refuses an --at that is the repo root, holds it, or holds a .git directory of its own"
why = "remove deletes whatever is left at --at; without the guard a mistyped --at would recursively delete the main tree"
means = "design/gate.md#gate-base"

[[deviations]]
what = "remove deletes the leftover directory before git worktree prune, not after"
why = "pruning first leaves a registration behind when git worktree remove failed, since its directory still exists at prune time"
means = "detail: worktree remove --force and worktree prune, then delete <dir>"

[[deviations]]
what = "add refuses a --link naming a file, a --copy naming a directory, a --link whose path the checkout already holds, an --at that exists and is not an empty directory, and any absolute or `..` path"
why = "the design names only the missing-path case; these would otherwise produce a broken junction, a silent overwrite, or a path outside either tree"
means = "design/gate.md#gate-base"

[[tangential]]
kind = "other"
area = "tomlctl/src/cli/types/mod.rs"
summary = "SUBCOMMANDS does not list `gate` yet, so `tomlctl capabilities` omits it from `subcommands` (its `commands` tree, which is clap-reflected, has it)"
why = "left to the plan's capability-registration task, which owns that file; no current test compares the two"

[[checks]]
command = "cargo clippy --manifest-path tomlctl/Cargo.toml --all-targets"
result = "pass"

[[checks]]
command = "rustfmt --edition 2024 --check tomlctl/src/gate/base.rs tomlctl/tests/gate_base.rs (plus stdin form for the other edited .rs files)"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-tests=fail -E 'test(/^gate_base::/)'"
result = "not-run"
```

## What changed

- `tomlctl/src/gate/mod.rs`: `pub(crate) fn dispatch(op: GateOp)`, routing `gate base add|remove` to `base.rs`; a later leaf such as `reap` adds a match arm here and a variant in `cmd.rs`.
- `tomlctl/src/gate/base.rs`: `add` resolves `--rev` to a sha, runs `git -c core.autocrlf=false -c core.longpaths=true worktree add --detach <at> <sha>`, links each `--link` directory (Windows `cmd /c mklink /J`, POSIX symlink) and copies each `--copy` file, and reports absent paths under `missing`. `remove` walks the tree without following links and removes each symlink or junction as a link (`fs::remove_dir` on Windows, falling back to `remove_file`), runs `git -c core.longpaths=true worktree remove --force`, deletes anything left with `remove_dir_all`, then `git worktree prune`; an absent tree prints `removed: false`. Every git call clears `GIT_DIR` and its siblings so a calling hook cannot redirect it. Paths handed to git and mklink drop the `\\?\` prefix through the crate root's `strip_verbatim_drive`. No flow store is read or written.
- `tomlctl/src/cli/types/cmd.rs`: `Cmd::Gate { op: GateOp }`, `GateOp::Base`, `GateBaseOp::{Add, Remove}` with `GateBaseAddArgs` / `GateBaseRemoveArgs`.
- `tomlctl/src/cli/dispatch.rs`: the one-call `Cmd::Gate` arm. `tomlctl/src/lib.rs`: `mod gate;`.
- `tomlctl/tests/gate_base.rs` (registered in `tests/it.rs`): link resolves to the main tree's directory, copy lands, missing paths reported, LF checkout under a repo-level `core.autocrlf=true`, remove leaves no worktree and keeps the linked directory's contents, remove clears a junction/symlink add did not make, remove twice succeeds, remove refuses the main tree, and (Windows only) a tracked file at a path over 260 characters is checked out and removed with no worktree left.
- `tomlctl/tests/output_options.rs`: cases for both leaves (`.git()`), with a `base-tree` fixture path; `add` is keyed on `rev`, since each write runs in its own fixture copy and the absolute `at` differs between runs.
- `claude/skills/tomlctl/references/gate.md`: flag tables and output for both leaves. `SKILL.md`: one References bullet.

The `gate_base::` accept check builds and is the gate's to run, so I did not run it. The tests are untested by me beyond compiling under clippy `--all-targets`.
