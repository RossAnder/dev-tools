Status: done — CI parity wording now restates stored gates on update

```toml run-note
files_touched = ["claude/skills/plan-v2-engine/references/elaborate.md", "claude/skills/plan-v2-engine/references/write-and-prove.md"]

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"
```

## What changed

- elaborate.md CI parity: a confirmed step is added on one `plan milestone update` call restating every stored gate (`--gate` / `--external-gate`, read from `items list ... --array milestones --select gates,external_gates`) plus the new one, since the flags replace the whole list.
- write-and-prove.md section 1 CI parity: fold the step into `plan milestone add`, or restate the stored gates on update.
