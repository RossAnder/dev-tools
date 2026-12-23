Verdict: not as written; tasks 1, 2 and 7 can be carried out, but seven points stop or split tasks 3, 4, 5, 6 and 8, and no premise about the code is false.

```toml sources
read_at = "0f5da302a2a4502c2d8dc624ae134dfcbf22b042"
dirty = [".claude/gates.toml", "docs/flows/ui-design-path/design/"]

[[source]]
path = "claude/skills/ui-capture/fixtures/tui/tui-07.txt"
line = 6
claim = "The broken row is 80 characters wide and ends in letters where the right border should be"

[[source]]
path = "claude/skills/ui-capture/fixtures/tui/tui-02.txt"
line = 7
claim = "The shifted number ends one cell right of the FILES column's edge"

[[source]]
path = "claude/skills/ui-capture/fixtures/tui/tui-04.txt"
line = 22
claim = "A clean grid holds numbers far from any shared right edge"

[[source]]
path = "claude/skills/ui-capture/fixtures/tui/tui-08.txt"
line = 10
claim = "A second clean grid holds such numbers"

[[source]]
path = "docs/flows/ui-design-path/design/capture-report.md"
claim = "The keys of capture.json and of the check's report, with no shape for a report entry"

[[source]]
path = "claude/skills/ui-capture/scripts/geometry-probe.js"
claim = "The upper-case tag table, the scrollWidth rule and the overlap layers the tasks describe"

[[source]]
path = "claude/skills/ui-capture/scripts/render.sh"
claim = "How a state's geometry is merged today, and the self-test tasks 1 to 3 must keep passing"

[[source]]
path = "claude/skills/ui-capture/fixtures/capture.sh"
claim = "The states contract C1 captures, with no size for terminal states today"

[[source]]
path = "claude/skills/ui-capture/SKILL.md"
claim = "The contract task 8 extends: its declaration keys, flags, QML paragraph and Controls section"

[[source]]
path = "tomlctl/src/ui_capture.rs"
claim = "load_paths reads only the paths key and ignores the others"

[[source]]
path = "tomlctl/tests/output_options.rs"
claim = "Every leaf command needs a case naming its row field and a key its fixture guarantees"

[[source]]
path = ".claude/gates.toml"
claim = "The self-test gate is already declared, in an uncommitted edit"
```

## Unactionable

1. **Task 6: the constraint excludes the break the accept check requires.** The detail and the accept entry say tui-07 is
   a break. The constraint says to "report a join only where the neighbouring cell holds a box-drawing character that does
   not meet it". Row 6 of tui-07 ends in `e na`: the cell between the `│` above and the `│` below holds the letter `a`,
   not a box-drawing character, so the constraint sends it to evidence at most. The other break rule does not catch it
   either, since the row is exactly 80 cells wide like every other row. Missing: a rule that covers a border run
   interrupted by text (for example, the same column holding a vertical border directly above and below) while still
   leaving deliberately open borders alone.

2. **Task 6: "one or more cells off the right edge that three or more numbers above or below share" has no upper limit.**
   Read literally it reports numbers in grids that must say nothing. In tui-04 the FILES numbers end at column 78 and the
   ID numbers at column 4, while the `7` of "7 more" ends at 13 and the footer's `25` at 72. In tui-08 the `14` ends at 14
   and the `20` at 72. In tui-02 the planted `4` ends at 79 against 78, but the footer's `5` ends at 72. Missing: how far
   off still counts as the same column, or how a number is assigned to a column.

3. **Tasks 5 and 6: a grid row of the wrong width is both a fault and a break.** The cited section says the `size` fault
   compares "the grid's rows and cells" with `size`, and also lists a "row of the wrong width" under `breaks`. Task 6 calls
   a row wider or narrower than the declared cells a break. The two go to different people ("never handed to a builder"),
   so a worker has to decide whether one long row is a fault, a break or both. Missing: which condition makes the size
   fault for a grid, such as the row count only, or every row differing.

4. **Task 5: the shape of an entry in `faults`, `breaks` and `evidence` is not given.** The task says "Kinds, keys and
   exit codes are in the cited design section", but that section gives only the four top-level keys and the seven fault
   kinds. It does not name an entry's fields (state, kind, locator, detail?), nor any kind for a grid break or for
   evidence. Tasks 6 and 7 add entries, task 8 documents the reader, and the case in `tomlctl/tests/output_options.rs`
   must name fields. Missing: one example report object, with the kind names.

5. **Task 4: "Text.truncated is evidence only" has nowhere to go.** `walk` returns geometry in the four-kind shape and a
   report "in the shape of one capture.json value". The capture.json table has no key for shortened text, and the check
   lists none under evidence. Missing: the key that holds it, or a statement that it is only used to suppress an overflow
   report and is not written.

6. **Task 3: `looks` is undefined at the input end and has no check.** The options "may carry must_fit, theme and a list of
   token values", with no option name or value format for the tokens. It is not said which elements are measured, or whether
   default values such as a radius of 0 or a transparent colour count; a literal reading reports those nearly everywhere.
   render.sh gains only `--must-fit`, so nothing in the milestone passes tokens, and neither accept entry exercises
   `looks`. Missing: the option's shape, the default values to ignore and a fault page, or a statement that `looks` waits
   for a later task.

7. **Task 8: `themes` is named and not defined.** The detail asks for "`themes` for a project with more than one theme".
   It does not give the value's type, whether a flag selects a theme, whether every state is captured once per theme, or how
   a themed output is named. The cited sections give only the per-state `theme` key and the `@<w>x<h>` suffix for sizes.
   This is a contract other projects will implement, given to a lite worker. Missing: those four answers.

## False premises

None. Checked and true: the tag table is looked up without case folding; the overflow rule compares scrollWidth with
clientWidth; a long input value and a two-line clamp are reported today, and a 12 px spill is too; an inline svg over text
is not reported today; `load_paths` ignores other keys; the integrity and one-line parse helpers exist; the nine grids are
as counted; no cell-width code exists; a `.pragma library` script can read a Text's `contentWidth` under qmltestrunner
offscreen.

## Check commands

| Task | Command | Printed |
|---|---|---|
| 1 | `bash claude/skills/ui-capture/scripts/render.sh --self-test` | `self-test: pass`, 1.5 s |
| 1 to 4 | `bash claude/skills/ui-capture/fixtures/self-test.sh` | exit 127, no such file; correct, task 1 creates it |
| 1 | `grep -qF 'REPLACED_TAGS[el.tagName]' claude/skills/ui-capture/scripts/geometry-probe.js` | exit 0 |
| 2 | `grep -qF 'el.scrollWidth - el.clientWidth' claude/skills/ui-capture/scripts/geometry-probe.js` | exit 0 |
| 3 | `fixtures/capture.sh --out <scratch>` | exit 0, 20 states, no capture.json; the accept's `test -s` therefore fails for the missing change |
| 5 | `grep -q '"capture_check"' tomlctl/src/cli/types/mod.rs` | exit 1, correct before the change |
| 5 | installed `tomlctl capture check --dir <scratch>` | `unrecognized subcommand 'capture'`, exit 2, correct before the change |
| 8 | the five greps over SKILL.md | each exits 1, correct before the change |

The C1 check cannot catch point 1: it needs only one break, and web-05 already supplies six geometry entries. Only task 6's
own test covers tui-07.

## Smaller observations, not counted

- `capture-report.md` describes `content` as "height and width", while its example and `size` are width first. The example
  settles it.
- `probe` may not be left out, but a terminal state has no measuring script. Task 3 says only that terminal states get a
  size.

## Coverage

Read: the worker view and file list of tasks 1 to 8; the ui-capture skill, its scripts, its nine grids, `panel.html`,
`scrolled-list.html` and `states.txt`; parts of `defects.md`; `tomlctl/src/ui_capture.rs`, `cli/types/owners.rs`, and the
places in the cited tomlctl files where the `owners` group is registered; parts of `tests/output_options.rs`;
`.claude/gates.toml` and `.claude/ui-capture.toml`. The probe claims were tested on four scratch pages and the QML claim on
one scratch TestCase.

Not checked: the cargo nextest accepts of tasks 5 to 7, the dispatch-tests gate and the C1 command, which need a build and
code that does not exist yet; that a negative-margin footer is reported today; that the earlier scratch rule missed the 12 px
spill; the 92 reports over 37 screens; and that a PanelWindow does not load offscreen.
