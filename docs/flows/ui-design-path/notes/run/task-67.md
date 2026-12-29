Status: done — the fan-out check ignores `.implement-runs/`, a resumed session keeps finished directions, and grades.md covers passage areas and looks

```toml run-note
files_touched = [
  "claude/skills/plan-engine/references/ui-directions.md",
  "claude/skills/plan-engine/scripts/fanout-check.sh",
  "claude/skills/plan-engine/scripts/fanout-check.test.sh",
  "claude/skills/plan-engine/references/open-and-challenge.md",
  "claude/skills/design-language/references/grades.md",
]

[[provides]]
symbol = "fanout-check.sh"
path = "claude/skills/plan-engine/scripts/fanout-check.sh"
use = "compare the repository before and after an agent launch"
changed = "a change under .implement-runs/ is no longer reported, whether or not git ignores the directory"

[[reuse]]
need = "leave a path out of the fan-out captures"
found = "claude/skills/plan-engine/scripts/fanout-check.sh specs"
did = "extended"

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 67"
result = "pass"
```

## What changed

- `fanout-check.sh`: `.implement-runs` is excluded from the status, diff and untracked captures, and the header names it. It is not among the paths HEAD may move through, so a commit that touches it still fails the check.
- `fanout-check.test.sh`: case 14 has the directory become ignored between the two captures. Case 15 has a file written there with no `.gitignore`, as when no direction is built.
- `open-and-challenge.md`, section 3: the list of what the check leaves out has the directory. It stands fifth, so "the first four items" in the paragraph on HEAD still names the same paths.
- `ui-directions.md`: the resume table has a line for a round with `key.toml` and no critique, which leads to step 10 as `not-read` and on to step 11 when no critic can be heard. The line below it now covers only folders of directions with neither file. Section 2 says how to find the grade of a surface held to an area's passage.
- `grades.md`: the opening says what `design show --path` does not see, and the placeholder cell of "The critic asks" says that looks count at every grade.

The precedence written in both pages, files first and then passages, is that of `area_of` in `tomlctl/src/plan/surface_brief.rs`.
