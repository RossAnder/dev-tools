Status: done — three assertions added to the workflow harness tests

```toml run-note
files_touched = ["claude/workflows/tests/harness.test.mjs"]

[[reuse]]
need = "stubs and argument builders for reproduce-mode runs"
found = "claude/workflows/tests/harness.test.mjs reproduceArgs, reproduceResponder, LEDGER, runtime"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 213"
result = "pass"

[[checks]]
command = "node --test claude/workflows/tests/harness.test.mjs"
result = "pass"
```

## What changed

`claude/workflows/tests/harness.test.mjs`:

- A new test checks that every reproduce prompt for a slug store opens with the `ledger:` line, over one verifier unit and one checker unit.
- A new test checks that reproduce mode refuses the milestone id `fix_1` without starting an agent.
- The plan-review single and batch re-verify test now asserts what each prompt asks the verifier to return.

The hand run of the file passed all 63 tests.
