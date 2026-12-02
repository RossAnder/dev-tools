Status: done — gate.md now passes the verification agent's blocks.txt for a normal round

```toml run-note
files_touched = ["claude/skills/implement-v2-engine/references/gate.md"]

[[checks]]
command = "grep -q 'blocks.txt' claude/skills/implement-v2-engine/references/gate.md"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"
```

## What changed
gate.md, "Record the gate run": replaced the write-the-reply-to-a-scratch-file step with `--blocks <run_dir>/blocks.txt`, and said a refused file names its line and goes back to the verification agent. The `--rerun` and `--base` procedures are unchanged.
