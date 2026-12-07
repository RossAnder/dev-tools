Status: done — plan milestone add and update moved whole into references/plan-milestone.md; plan.md is 534 lines

```toml run-note
files_touched = ["claude/skills/tomlctl/references/plan.md", "claude/skills/tomlctl/references/plan-milestone.md", "claude/skills/tomlctl/SKILL.md"]

[[checks]]
command = "test \"$(wc -l < claude/skills/tomlctl/references/plan.md)\" -le 545 && test -f claude/skills/tomlctl/references/plan-milestone.md && grep -q 'plan-milestone.md' claude/skills/tomlctl/SKILL.md && grep -q '^## `plan milestone add`' claude/skills/tomlctl/references/plan.md"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"

[[checks]]
command = "diff of plan.md lines 301-378 (before the edit) against plan-milestone.md lines 15-92"
result = "pass"
```

## What changed

- `claude/skills/tomlctl/references/plan-milestone.md` (new): a title, a lead paragraph naming the two
  verbs, the shared `--slug` and write bundle in plan.md, and tasks-store.md for the keys, a
  `## Contents` list, then the `plan milestone add` and `plan milestone update` sections moved whole.
  A diff of the old plan.md lines 301-378 against the new file's lines 15-92 showed them identical. The
  relative links inside them (plan-engine.md, plan-probes.md, tasks-store.md) resolve unchanged from the
  same directory.
- `claude/skills/tomlctl/references/plan.md`: both headings kept, so `plan.md#plan-milestone-add` and
  `#plan-milestone-update` still resolve; each is now a three-line stub that says what the verb does
  and links to its section in plan-milestone.md. The lead names the new file. The two Contents entries
  now link straight to the new file's sections. Check classes are unchanged. 600 lines went down to 534.
- `claude/skills/tomlctl/SKILL.md`: plan.md's References line says the milestone verbs' flag tables
  live in plan-milestone.md, and the new file has its own line in the References list.

The dispatch subset passed (56 tests): skill reference line ceiling, markdown link resolution, flag
table lint (the moved tables keep their backticked verb headings) and the finding-class gate, which
still reads Check classes from plan.md.
