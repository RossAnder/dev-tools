Status: done — gate base add gains --overlay, a pre-worktree pre-flight, --dry-run, a default tree under the user cache directory with reuse and --fresh, and gate base remove resolves the same default.

```toml run-note
files_touched = ["tomlctl/src/gate/base.rs", "tomlctl/src/cli/types/cmd.rs", "tomlctl/tests/gate_base.rs", "claude/skills/tomlctl/references/gate.md"]

[[deviations]]
what = "An overlay drops a directory entry that `git ls-files --ignored --directory` lists but `git check-ignore` does not itself ignore"
why = "Probed on git 2.56.1: ls-files lists an untracked directory holding only ignored content (samples/b/) beside its ignored contents (samples/b/build/); linking the parent would be a link that is not of an ignored path and nests the child link. The check-ignore filter keeps only truly ignored directories, and the listed contents still arrive. The alternative, trusting every trailing-slash entry, would have linked a directory git does not ignore."
means = "detail: a wholly ignored directory is linked, a file is copied"

[[deviations]]
what = "--dry-run exits 1 when anything is refused, after printing its object"
why = "The design says Prove runs it as a gate probe, and a probe judges by exit code; the spec names only the printed keys. Easy to unwind."
means = "design/verify.md#base-tree --dry-run"

[[deviations]]
what = "An ignored file an overlay lists whose path the revision holds is refused, as an overlaid directory is"
why = "Copying it would change checked-out content of the base; the spec names only the link and overlay-root checks. One `git cat-file --batch-check` process answers every path."
means = "detail: pre-flight of every link, copy and overlay"

[[deviations]]
what = "A reuse refuses, naming --fresh, when the default path holds a directory that is no registered worktree, or when a link path in the reused tree is already occupied by an ignored directory"
why = "Deleting an unknown directory or ignored content silently would be a hard-to-notice data loss; --fresh is the explicit way. A failure in a reused tree leaves the tree in place, since removing it would throw away the build output the reuse exists to keep; a failure after creating a new tree removes it."
means = "detail: reuse"

[[deviations]]
what = "--fresh also works with --at (removes the given tree through the same safety checks as gate base remove, then creates it)"
why = "The flag's meaning does not depend on where the tree is; with --at and no --fresh an occupied path is still refused as today."
means = "detail: --fresh"

[[tangential]]
kind = "debt"
area = "tomlctl/src/io.rs"
summary = "clippy reports `this if guard returns a bool literal and is followed by another` at io.rs, unrelated to this task"
why = "the workspace clippy gate may flag it if run with -D warnings"

[[checks]]
command = "cargo clippy --manifest-path tomlctl/Cargo.toml --all-targets"
result = "pass"

[[checks]]
command = "rustfmt --edition 2024 --check tomlctl/src/gate/base.rs tomlctl/tests/gate_base.rs tomlctl/src/cli/types/cmd.rs"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-tests=fail -E 'test(/^gate_base::/)'"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"
```

## What changed

- `tomlctl/src/gate/base.rs`: `add` now resolves the revision, then runs `preflight` before anything is created: every `--link` and `--overlay` path is typed at the revision with one `git cat-file --batch-check` (a link the revision holds is refused naming `--overlay`; an overlay it lacks is refused naming `--link`; an overlay naming a file there is refused). Overlays list `git --literal-pathspecs ls-files -z --others --ignored --exclude-standard --directory -- <dir>` in the main tree, keep only directories `git check-ignore -z --stdin` confirms, drop entries under a kept directory, and refuse any listed path the revision holds. `--dry-run` prints `{linked, overlaid, copied, missing, refused}` and exits 1 on any refusal. Without `--at` the tree is `default_base_root(root)/<name>` (`pub(crate)`; `<cache>/tomlctl/base/<16 hex of sha256 of canonical root>`; cache = `XDG_CACHE_HOME` / `HOME/.cache`, `LOCALAPPDATA` on Windows, no new crate); an existing registered tree there is reused (unlink all links, `reset --hard`, `clean -f -d`, `checkout --detach <rev>`, `clean -f -d` again, all with `core.autocrlf=false` and `core.longpaths=true`), then links, overlays and copies are made again. `--fresh` removes first. A failure while provisioning a new tree removes it. `remove` resolves the same default from `--name` when `--at` is absent; its body moved into `remove_tree`, shared with `--fresh` and the rollback. The output gains `reused` and `overlaid`. Junctions on Windows are unchanged; no file symlink is ever made. The refusal text keeps "is already a path of the checkout".
- `tomlctl/src/cli/types/cmd.rs`: `GateBaseAddArgs.at` becomes `Option`, plus `--name` (conflicts with `--at`), `--fresh`, `--dry-run`, `--overlay`; `GateBaseRemoveArgs.at` becomes `Option` plus `--name`.
- `tomlctl/tests/gate_base.rs`: new `overlay_*`, `preflight_*` (link refused naming --overlay with no worktree, overlay refused naming --link, dry run reporting and exiting 1, dry run exiting 0), `default_root_*` (placement and --name, remove with no --at, bad name refused) and `reuse_*` (revision moved with ignored output kept and overlay remade; tracked change discarded and unignored leftovers removed with links refreshed; --fresh recreating). Tests point `XDG_CACHE_HOME`/`LOCALAPPDATA` at a temp dir.
- `claude/skills/tomlctl/references/gate.md`: the `gate base add` and `gate base remove` sections describe the new flags, default root, reuse, pre-flight, dry-run output and exit code. The synopsis shows `--at` and `--name` on separate lines because command_lint parses each fenced line and rejects a `|` alternation.

The accept checks are marked Run by: gate; the gate_base nextest filter was run as the task's own narrow test, which CLAUDE.md allows a sub-agent, and all 21 pass on Linux. The Windows-only paths (junction removal on reuse, LOCALAPPDATA) were not exercised here.
