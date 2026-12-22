Status: done — every carrier and engine runs its flow-preflight row, and the list-parity test is gone

```toml run-note
files_touched = [
  "claude/commands/plan.md",
  "claude/commands/implement.md",
  "claude/commands/apply.md",
  "claude/commands/backlog.md",
  "claude/commands/review.md",
  "claude/commands/optimise.md",
  "claude/commands/review-plan.md",
  "claude/skills/review-engine/SKILL.md",
  "claude/skills/review-engine/references/plan-flow.md",
  "claude/skills/backlog-clear/SKILL.md",
  "tomlctl/src/cli/dispatch/tests/carrier_capabilities.rs",
  "tomlctl/src/cli/dispatch/tests/carriers.rs",
]

[[deviations]]
what = "The carrier skill map also holds an entry for the flow-preflight skill itself, requiring it to invoke tomlctl and dialogue"
why = "With both names gone from every carrier's entry, nothing else would fail if the pre-flight skill dropped one of those invocations"
means = "the detail's map update, which names the carriers only"

[[checks]]
command = "tomlctl plan task-check --slug accretion-guards --task 13"
result = "pass"
```

## What changed

- `plan.md`, `implement.md`, `apply.md`: the Pre-flight section is one line that runs the engine's
  row and stops the command on any failure. The spliced stop instruction went with its list. The
  line on where launch failures surface stays in `plan.md` and `implement.md`.
- `backlog.md`: the same line, with the skill's path beside it for a harness with no skill tool. Its
  separate `dialogue` and `tomlctl` invocations are gone; the rule against piping output stays.
- `review.md`, `optimise.md`, `review-plan.md`: the same line for their rows, ahead of the
  `review-engine` invocation.
- `review-engine/SKILL.md`: Stage 0 points at the carrier's pre-flight and starts at the flow
  resolve; its output rules stay.
- `plan-flow.md` section 1: a run from `/plan` runs the `review-plan` row; under `/review-plan` the
  carrier already has.
- `backlog-clear/SKILL.md`: runs its row, with a relative link to read when there is no skill tool.
- `carrier_capabilities.rs`: one test, that every name in the pre-flight table is one tomlctl
  reports. It fails when it finds no names, so a changed table layout cannot pass it empty.
- `carriers.rs`: each flow carrier must invoke `flow-preflight`.

I compared each removed list at HEAD with the rows that replace it, and no name was lost. The
checkpoint's review enters through the `/review` carrier, so it still gets the pre-flight.

Two pointers to the old lists remain in files this task does not hold: the registration-file rule in
`claude/skills/plan-engine/references/write-and-prove.md` (task 14's detail covers it) and the
carrier step 3 mentions in the root `CLAUDE.md` (task 24's detail covers them).

The first milestone B install and link step makes the new skill and the newest capability names live.
A flow command started in a new session before then needs `cargo xtask install tomlctl` and
`bash scripts/link-claude.sh` run first.
