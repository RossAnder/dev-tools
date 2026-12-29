Status: done — `plan critique read` and `score` list the notes that were not blind, and `open` names the version that stands

```toml run-note
files_touched = [
  "tomlctl/src/plan/critique.rs",
  "tomlctl/src/plan/critique_score.rs",
  "tomlctl/src/cli/types/mod.rs",
  "tomlctl/tests/plan_critique.rs",
  "claude/skills/tomlctl/references/capabilities.md",
  "claude/skills/tomlctl/references/plan-critique.md",
  "claude/skills/flow-preflight/SKILL.md",
  "claude/skills/implement-engine/references/surface-loop.md",
  "claude/skills/implement-engine/references/finished-look.md",
  "claude/skills/plan-engine/references/ui-directions.md",
  "claude/skills/ui-critique/references/test-set.md",
]

[[provides]]
symbol = "critique::Note"
path = "tomlctl/src/plan/critique.rs"
use = "what read_note returns: what a critic's note says, and whether its critic was not blind"
changed = "read_note returns this in place of the bare Result, which is now its `said`"

[[provides]]
symbol = "critique_not_blind"
path = "tomlctl/src/cli/types/mod.rs"
use = "the capability a carrier requires before it relies on `not_blind` or `version`"
changed = ""

[[reuse]]
need = "find a section of a critic's note"
found = "tomlctl/src/plan/critique.rs read_note"
did = "extended"

[[reuse]]
need = "the version an after-<n> shows"
found = "tomlctl/src/plan/critique.rs Versions::before, whose `judged` is chosen by ReadRounds::version_of"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 89"
result = "pass"
```

## What changed

- `critique.rs`: `read_note` looks for `## Seen by mistake` at the start of a line, in the note's bytes, so a note whose block or text cannot be read still tells it. `read` lists such notes as `not_blind`, for a round of directions too. The `reread` object, which saves nothing, is as it was.
- `critique.rs`, `open`: `version` is printed beside `stands`. It is `landed` of the `Versions` the verb already had. `stands` is the round `version_of` traced to that version, so the two always agree and no second walk was needed. `version` is `null` whenever `stands` is.
- `critique_score.rs`: `not_blind` over the notes of the answered and the planted pairs. No count changes.
- `tests/plan_critique.rs`: five new tests, and one assertion more in the test of a round with nothing to read. They cover a note with the section and one without, a round of directions, notes that cannot be read under `--partial`, the score of a run, and `version` after a build, after an `after-<n>` and with readings laid out.
- The four pages read `not_blind` in place of their grep, and still send the reader to the note for what the critic had learned. In `surface-loop.md`, giving a round up and the restart section take the version from `version`; when it is `null` the build is kept. The paragraphs on what the harness hands a critic went from `surface-loop.md` and from the blindness check of `ui-directions.md`, since their reader does nothing with them. In `test-set.md` the rule to throw out a run that was not blind now stands under "Score it", since `score` prints the key.
- The capability `critique_not_blind` is in the features list, in `capabilities.md`, and in the `plan` and `implement` rows of the pre-flight.

A `critique.json` saved by a binary without this capability has no `not_blind` key, so for such a round the key's absence does not say that the critic was blind.

The installed `tomlctl` needs a reinstall before a carrier's pre-flight passes with the new capability name.
