Status: done — the planning example names its test files and an elaboration reads the owner record before naming precedents

```toml run-note
files_touched = ["claude/skills/plan-engine/references/write-and-prove.md", "claude/skills/plan-engine/references/elaborate.md"]

[[reuse]]
need = "the command that reads the owner record"
found = "claude/skills/plan-engine/references/write-and-prove.md section 1, Owner record"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 39"
result = "pass"
```

## What changed

- `claude/skills/plan-engine/references/write-and-prove.md`: each of the two example rows in section 3 gained one `precedent` entry, `extend tests/backoff.rs` and `extend tests/fetch.rs`. The paragraph under the example now points at the rule on a behaviour's test instead of restating when a new test file is right.
- `claude/skills/plan-engine/references/elaborate.md`: section 3 gained one sentence telling the session to read the owner record, linked to section 1 of write-and-prove.md, before it names a precedent.

Both files already carried uncommitted edits from earlier tasks of this milestone, which are left in place.
