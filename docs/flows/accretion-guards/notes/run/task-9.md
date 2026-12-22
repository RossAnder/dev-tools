Status: done — launch-args gives each dispatched task its title and the ids of the dispatched tasks it conflicts with

```toml run-note
files_touched = ["tomlctl/src/plan/emit.rs", "tomlctl/tests/plan_emit.rs", "claude/skills/tomlctl/references/plan-engine.md"]

[[checks]]
command = "tomlctl plan task-check --slug accretion-guards --task 9"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^plan_emit::launch_/)'"
result = "pass"
```

## What changed

- `tomlctl/src/plan/emit.rs`: each `args.tasks[]` entry gains `title` and `conflicts`. Conflicts are
  computed over the final dispatch set with `claims::owns_folded` in either direction, so a row left
  out of the launch is never listed. Tasks joined by a `needs` edge are listed too, since the spec
  names every other dispatched task with an overlapping file.
- `tomlctl/tests/plan_emit.rs`: a new `launch_conflicts` test covers a folder against a file beneath
  it in another letter case, a near-miss name, a needs edge and a done row. The existing test that
  compares a whole task entry now expects the two keys.
- `claude/skills/tomlctl/references/plan-engine.md`: both keys documented in the output table.

The new keys sit inside `args`, so `args_sha256` covers them. The argument checks in
`claude/workflows/implement-milestone.js` reject no unknown task key, so the script accepts the
new args as it stands.
