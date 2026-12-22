Status: done — the stale-tomlctl refusal says the install command runs in the dev-tools checkout

```toml run-note
files_touched = ["claude/workflows/implement-milestone.js"]

[[checks]]
command = "tomlctl plan task-check --slug accretion-guards --task 56"
result = "pass"
```

## What changed
- `claude/workflows/implement-milestone.js`: the `no conflicts key` problem message in `argProblems` now reads "run `cargo xtask install tomlctl` in the dev-tools checkout, emit the args again and relaunch".
