Status: done — the eight files ask for counts in the coverage note, and a pattern's sites are recorded as the sweep method says

```toml run-note
files_touched = [
  "claude/skills/review-lenses/lenses/algorithm.md",
  "claude/skills/review-lenses/lenses/contrarian.md",
  "claude/skills/review-lenses/lenses/plan-grounding.md",
  "claude/skills/review-lenses/methods/history-idiom.md",
  "claude/skills/review-lenses/methods/steelman.md",
  "claude/skills/review-lenses/methods/sweep.md",
  "claude/skills/review-lenses/methods/trace.md",
  "claude/agents/review-sweeper.md",
]

[[provides]]
symbol = "Recording the result"
path = "claude/skills/review-lenses/methods/sweep.md"
use = "where a cleanup and a defect each record the sites of one pattern"
changed = "a defect names the files of its other sites in fix_files; the coverage note's shape is left to review-method"

[[reuse]]
need = "recording every site of one pattern"
found = "claude/skills/review-lenses/methods/sweep.md Recording the result"
did = "extended"

[[reuse]]
need = "what a coverage note and a rule-out file hold"
found = "claude/skills/review-method/SKILL.md Coverage note"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 165"
result = "pass"
```

## What changed

- `algorithm.md`: a finding carries every site the way the sweep method records them, with no field named.
- `sweep.md`: the Defect bullet names `fix_files`; the coverage bullet no longer asks for sweeps by name.
- `steelman.md`: counts of directions and rivals; a direction whose rationale held goes in the rule-out file with its evidence as the `reason`.
- `contrarian.md`: the confirmations bullet points to the steelman method's Coverage section; for advisories over three, the note gives the number left out.
- `trace.md`: a cleared trace is counted, and the cleared candidate goes in the rule-out file with the reason.
- `plan-grounding.md`: the note counts probes, goals, citations, lists and premises; cleared candidates go in the rule-out file.
- `history-idiom.md`: inconclusive patterns and their searches are counted. They are not sent to the rule-out file, because an inconclusive history has not judged the code deliberate or harmless, which is what review-method defines a rule-out as.
- `review-sweeper.md`: step 12 asks only for the counts. The `thin` rule that names ungrepped `NAMES` entries is kept.

The rule-out rules sit in review-method's "Rule-outs" subsection of its Coverage note section, not under "Store writes" as the task detail says; "Store writes" only links there. No page edited here cites either heading for it.
