Status: done — the gate's fix path moved verbatim into gate-fix.md, indexed in SKILL.md as the gate-fix step, every citation retargeted

```toml run-note
files_touched = [
  "claude/skills/implement-v2-engine/references/gate-fix.md",
  "claude/skills/implement-v2-engine/references/gate.md",
  "claude/skills/implement-v2-engine/SKILL.md",
  "claude/skills/implement-v2-engine/references/drain.md",
  "claude/skills/implement-v2-engine/references/finish.md",
  "claude/skills/implement-v2-engine/references/visual.md",
  "claude/skills/implement-v2-engine/references/apply-rows.md",
]

[[checks]]
command = "test -f claude/skills/implement-v2-engine/references/gate-fix.md && grep -q 'gate-fix.md' claude/skills/implement-v2-engine/SKILL.md"
result = "pass"

[[checks]]
command = "grep -q 'gate-fix' claude/skills/tomlctl/references/plan-engine.md && grep -q 'gate-fix' claude/skills/implement-v2-engine/SKILL.md"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"

[[checks]]
command = "diff <(sed -n '83,207p' gate.md at HEAD state) <(gate-fix.md body)"
result = "pass"
```

## What changed

- `references/gate-fix.md` (new): a two-line header (what the file is, that a gate passing first time never reads it, and that the placeholders and the `v2-dialogue` rule are gate.md's), then gate.md's "Fix rounds" section to the end of the file, verbatim. A diff against the original lines shows only three edits, each turning a positional pointer back into gate.md into a link: "as above" (twice, the verification dispatch) became "as [gate.md](gate.md), step 7, does", and "by the rerun above" (the timeout rerun) became "by the rerun of [gate.md](gate.md), step 7". Pointers that stay inside the moved text ("as below", "Gate again" below, the round count below) were left as they were. The heading levels were kept as they were (`###`/`####`), so the moved text stays byte-identical.
- `references/gate.md`: the moved text is gone. A short "Fix rounds" section in its place sends a run holding a `fail` to gate-fix.md. Six pointers that used to say "below" now link to gate-fix.md: "Gate again" (twice), the round count, the round reasons, the routed base failures and "Rerun at base". The opening paragraph names gate-fix.md as read only on a failure.
- `SKILL.md`: the Gate row of the step table says that a failing run goes on in gate-fix.md. The references index lists gate-fix.md as the gate-fix step, read only when a gate block fails, and gate.md's entry no longer claims the fix rounds. The step index's `gate` and `gate-fix` rows point at gate-fix.md, so contract C4 holds.
- `drain.md`: the opening paragraph, the replan's decision-check pointer, the fix-task shape pointer ("Mint the milestone's own failures"), the reproducer pointer and the step 7 summary now name gate-fix.md.
- `finish.md`: "Past the last round" now cites gate-fix.md.
- `visual.md`: the decision check and the gate's narrow fix rounds now cite gate-fix.md.
- `apply-rows.md`: the decision check now cites gate-fix.md.

Citations that still mean gate.md proper were left alone: the verification blocks in finish.md step 8, the visual pass entered from step 7, and drain step 6's "go to gate". A sweep found no file outside the engine citing the implement gate.md's moved sections. The `gate.md` hits in the tomlctl skill and the audit doc name tomlctl's own gate reference.
