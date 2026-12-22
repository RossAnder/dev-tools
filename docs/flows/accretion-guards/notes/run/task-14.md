Status: done — the plan rules for precedent, shared capabilities and retirements are in Write, the example extends an existing module, and Prove names the warning

```toml run-note
files_touched = ["claude/skills/plan-engine/references/write-and-prove.md", "claude/skills/plan-engine/references/prove.md", "claude/skills/plan-engine/references/cold-read.md"]

[[deviations]]
what = "the example's second task also gained a precedent entry, src/a.rs, fn fetch"
why = "it is a lite row, so without one the copied example would raise plan/spec-no-precedent"
means = "none suggested; an addition to the detail"

[[deviations]]
what = "the example's file note became (owns: retry delays) on src/backoff.rs, rather than being dropped"
why = "both files now exist, so (new) no longer applies; the owns form shows the shared-capability rule in the example, where dropping the table would leave file_notes unshown"
means = "none suggested; the detail left the new note open"

[[checks]]
command = "tomlctl plan task-check --slug accretion-guards --task 14"
result = "pass"
```

## What changed

- `write-and-prove.md`: three new bullets in the spec rules (precedent and the owner record, one owner for a shared capability, the retirement accept entry), and the registration-file rule now points at the engine's row in the `flow-preflight` skill's table. The decision and contract records, both example tasks and the paragraph after them use `backoff::guard` in `src/backoff.rs`, with the test added to the existing `tests/fetch.rs`. The sentence on `file_notes` lists the `(owns: <concern>)` form.
- `prove.md`, section 4a: `plan/spec-no-precedent` is a warning an entry settles, and a none-found entry is an answer.
- `cold-read.md`: the example record that mirrors the second task greps for `backoff::guard(`.

Both premises held before the first edit. The task check passed all four of its checks.
