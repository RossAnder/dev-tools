Status: done — xtask named in the workspace-clippy and new fmt-xtask gate steps; CLAUDE.md defers capability lists to the carriers

```toml run-note
files_touched = ["CLAUDE.md", ".githooks/pre-commit", "scripts/gate-stamp.sh"]

[[deviations]]
what = "Besides the finding's text, CLAUDE.md line 13 now reads 'Then a staged glimpse...' instead of 'Last, ...', and 'the one lockfile both crates share' became 'the one lockfile the workspace shares'"
why = "With fmt-xtask after fmt-glimpse and the clippy sentence after both, 'Last' was already wrong and 'both crates' no longer holds with three members"
means = "F77/F131 edit text"

[[tangential]]
kind = "debt"
area = ".claude/gates.toml"
summary = "gates.toml declares fmt-glimpse (cheap tier, files form over glimpse/**/*.rs) but has no matching fmt-xtask entry, so a v2 task check never formats xtask/src and a milestone gate cannot be written as `gate-stamp.sh run fmt-xtask` with a declared files form"
why = "Without it, worker task checks on xtask files run nothing (as this task's check showed for its own files) and the new step is reachable only through the hook"

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 74"
result = "pass"

[[checks]]
command = "bash -n .githooks/pre-commit && bash -n scripts/gate-stamp.sh"
result = "pass"

[[checks]]
command = "bash scripts/gate-stamp.sh command fmt-xtask"
result = "pass"

[[checks]]
command = "cargo fmt --manifest-path xtask/Cargo.toml -v -- --check"
result = "pass"
```

## What changed

- `scripts/gate-stamp.sh`: `fmt-xtask` added to `STEPS` after `fmt-glimpse`, with `COMMAND[fmt-xtask]='cargo fmt --manifest-path xtask/Cargo.toml -- --check'` and `ROOTS[fmt-xtask]='xtask'`. The verbose run confirmed that command formats only `xtask/src/main.rs` and currently passes.
- `.githooks/pre-commit`: after the fmt-glimpse block, a staged `xtask/*.rs` path now runs `gate fmt-xtask`, with a one-line comment saying xtask is a separate package neither earlier fmt check covers.
- `CLAUDE.md`:
  - Developer setup hook paragraph: adds the fmt-xtask step, and adds xtask to the workspace-clippy trigger and to the workspace list (F77, F131).
  - Step table: lists `fmt-xtask` (`xtask/`) and adds `xtask/` to the workspace-clippy roots.
  - Planning v2 Flow tracking: now says "requires `flow_tracking` among the capabilities its step 3 lists" (F104).
  - Implement v2 Deploy: the hand-copied capability list is replaced with a pointer to `claude/commands/implement-v2.md` step 3 (F104). I checked that both carriers' step 3 hold the `--require` lists.

The task check ran nothing (no gates.toml files form covers these paths) and exited 0. So I checked by hand: bash syntax on both scripts, the step's printed command, and the xtask fmt command itself.
