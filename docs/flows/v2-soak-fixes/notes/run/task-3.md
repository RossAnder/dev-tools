Status: done — one gate::runner::path_scope with per-family workspace hooks replaces the record's and task-check's copies

```toml run-note
files_touched = ["tomlctl/src/gate/runner/mod.rs", "tomlctl/src/gate/runner/cargo.rs", "tomlctl/src/gate/runner/js.rs", "tomlctl/src/plan/gate/record.rs", "tomlctl/src/plan/task_check.rs"]

[[deviations]]
what = "The adapter hook is `Adapter::path_scope(recognised, base, root) -> Option<PathScope>`, returning both the scope dir and the workspace root, rather than a hook answering only the workspace root"
why = "cargo's scope dir is itself the workspace root of the manifest's package while a JS command's scope dir is its member, so the family has to say both; a root-only hook would leave the cargo special case in path_scope"
means = "workspace root from an adapter hook"

[[deviations]]
what = "The JS hook claims a command run by vitest, jest or bun, or a command with no runner whose base directory holds a package.json; a cargo command (cargo runner, words starting `cargo`, or any --manifest-path) is claimed first by the cargo hook"
why = "cheap tools such as eslint or tsc carry no runner, so a JS command cannot be told by runner alone; the package.json test is the cheapest signal and easy to tighten later"
means = ""

[[deviations]]
what = "A recognised cargo command with no --manifest-path now reports a workspace root (nearest [workspace] up from its base, else the base); its scope dir is unchanged"
why = "gives later consumers a workspace root for every cargo command without changing the cargo scope the constraint pins"
means = ""

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 3"
result = "pass"
```

## What changed

- `tomlctl/src/gate/runner/mod.rs`: new `PathScope { dir, workspace_root }`, `pub(crate) fn path_scope(command, config, root)`, a shared `nearest_up` walk, and `join_rel` moved here as `pub(crate)`. `path_scope` takes the command's base (cd, then --cwd; an unrecognised command keeps its cd, the union of the two old copies, so the record now also honours an unrecognised command's cd where it used to return the root), then asks each adapter's new `path_scope` hook, defaulting to the base for both fields. Three tests named `path_scope_*` cover cargo manifests and workspaces, package.json and pnpm-workspace.yaml members, and commands no family owns.
- `tomlctl/src/gate/runner/cargo.rs`: the cargo hook, carrying the old `[workspace]` search unchanged as `workspace_root`.
- `tomlctl/src/gate/runner/js.rs`: the JS hook: scope dir is the member (cd or --cwd) exactly as before; workspace root is the nearest directory up to the repo root whose package.json has a `workspaces` key or that holds pnpm-workspace.yaml, else the member.
- `tomlctl/src/plan/gate/record.rs`, `tomlctl/src/plan/task_check.rs`: deleted `scope_dir`, `workspace_root` and `join_rel`; both now call `runner::path_scope(..).dir` and `runner::join_rel`.

The first two task-check calls failed on a compile error in `tomlctl/src/tasks/list.rs`, a sibling task's in-flight edit; once that task finished, the call passed (9 pass, including clippy, the cli::dispatch subset and the `path_scope` nextest filter: 3 passed).
