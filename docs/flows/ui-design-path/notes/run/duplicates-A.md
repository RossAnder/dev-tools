Verdict: Seven duplicates, the largest being the measuring rules written in both `claude/skills/ui-capture/scripts/geometry-probe.js:653` and `claude/skills/ui-capture/scripts/geometry-walker.js:691`; no entry of `tomlctl owners list` is written again.

```toml sources
read_at = "3495715c81f857afc0dec36b74d0d8d996df8380"
dirty = [
  "claude/skills/ui-capture/SKILL.md",
  "claude/skills/ui-capture/fixtures/capture.sh",
  "claude/skills/ui-capture/fixtures/self-test.sh",
  "claude/skills/ui-capture/references/report.md",
  "claude/skills/ui-capture/scripts/geometry-probe.js",
  "claude/skills/ui-capture/scripts/geometry-walker.js",
  "claude/skills/ui-capture/scripts/render.sh",
  "claude/skills/tomlctl/references/capture.md",
  "tomlctl/src/capture/mod.rs",
  "tomlctl/src/capture/shapes.rs",
  "tomlctl/src/ui_capture.rs",
  "tomlctl/tests/capture_check.rs",
  ".claude/flows/ui-design-path/plan.toml",
  ".claude/flows/ui-design-path/tasks.toml",
]

[[source]]
path = "claude/skills/ui-capture/scripts/geometry-probe.js"
line = 653
claim = "stacked, sharing, strayBlocks and strayNumbers of the web probe; its two out-of-window tests are at 621 and 939, its two side distances at 868 and 913, its two paint tests at 185 and 494"

[[source]]
path = "claude/skills/ui-capture/scripts/geometry-walker.js"
line = 691
claim = "the same helpers and alignment rules in the QML walker"

[[source]]
path = "claude/skills/ui-capture/scripts/render.sh"
line = 393
claim = "drive repeats the set-up of render, and drive_js at 308 repeats steps of driver_js at 242"

[[source]]
path = "claude/skills/ui-capture/fixtures/self-test.sh"
line = 25
claim = "compare_geometry and compare_capture each read a named list from the page and compare it as a multiset"

[[source]]
path = "claude/skills/ui-capture/fixtures/capture.sh"
line = 26
claim = "the declared size of each shipped terminal grid"

[[source]]
path = "tomlctl/tests/capture_check.rs"
line = 369
claim = "the same grid sizes, written again in a test"

[[source]]
path = "tomlctl/src/capture/mod.rs"
line = 252
claim = "read_states reads and parses a JSON file, telling absent from unreadable"

[[source]]
path = "tomlctl/src/capture/shapes.rs"
line = 71
claim = "read_json does the same reading and parsing"

[[source]]
path = "claude/skills/ui-capture/SKILL.md"
line = 49
claim = "the naming rule for a sized and themed state, and the shapes declaration at 22 and 35"

[[source]]
path = "claude/skills/ui-capture/references/report.md"
line = 11
claim = "the same naming rule again"

[[source]]
path = "claude/skills/tomlctl/references/capture.md"
line = 73
claim = "the same shapes declaration and example again; lines 4-5 give the ui-capture skill as owner of what a command writes"

[[source]]
path = "tomlctl/src/ui_capture.rs"
line = 72
claim = "the config reader uses io::parse_toml_reason, the owner recorded as O10"

[[source]]
path = ".claude/flows/ui-design-path/plan.toml"
line = 305
claim = "decision D12 rejects one set of rules over boxes collected on each stack"

[[source]]
path = ".claude/flows/ui-design-path/tasks.toml"
line = 1988
claim = "task 8 asks SKILL.md itself to hold the overlay mark per stack and the output naming"
```

## Answer

Copies found, each with its one home:

1. Probe and walker: constants, box arithmetic, stacking and stray rules. Home: a new `scripts/geometry-common.js`. Needs a plan, and bears on decision D12.
2. `render.sh`: `drive` repeats `render`'s set-up, and `drive_js` repeats steps of `driver_js`. Home: shared shell functions and one shared JavaScript prelude there.
3. `geometry-probe.js`: three tests written twice inside the file. Home: one function each, there.
4. `self-test.sh`: list extraction and multiset comparison, twice. Home: one comparer there.
5. Terminal grid sizes, in `capture.sh` and a Rust test. Home: one sizes file under `fixtures/`.
6. Reading a JSON file, in `capture/mod.rs` and `capture/shapes.rs`. Home: one helper in `capture/mod.rs`.
7. Output naming and the `[[shapes]]` example, in two documents each. Home: `ui-capture/SKILL.md`.

Of the owner records, only O10 (the one-line TOML parse error) touches these files, and the change calls that owner.
Items 3 to 7 are small edits. Item 1 is the only one where a copy can make the two stacks judge differently.

## Findings

- **Library/API or file**: `claude/skills/ui-capture/scripts/geometry-probe.js:653` `stacked`, and `claude/skills/ui-capture/scripts/geometry-walker.js:691` `stacked`
- **Source**: both files read in full; a scratch `qmltestrunner` run on Qt 6.12.1, in which a `.pragma library` script used a plain JavaScript file through `.import` (3 passed)
- **Evidence-grade**: high for the copies, medium for the home
- **Finding**: needs-plan: the stack-neutral measuring helpers and alignment rules are written in both scripts; move them to one `scripts/geometry-common.js` that both use.
- **Details**: The bodies of `box`, `rectText`, `pastLine`, `isInside`, `stacked` and `sharing` are the same. `clipTo` differs only in a null guard. The constants and the `NUMBER` pattern, the stray-block thresholds and the stray-number decision are the same rule. The shared file should define one namespace object, so that no helper becomes a global of the page. `render.sh` would embed both files, and a project would load or copy two files instead of one. `faultAt`, `coveredBy`, `contentSize` and `checkOverlap` differ by stack and stay apart.
- **Counter**: Decision D12 rejects "one set of rules over boxes collected on each stack", because rules need facts only a stack has; if that is meant to cover pure arithmetic and thresholds too, or a one-file script is a requirement, the copies are deliberate. Neither the plan text, the task spec nor the task's run note says so.
- **Instances**: probe / walker lines: constants 16-24 / 18-22 and 31-33; `round` 44 / 85; `rectText` 48 / 102; `box` 132 / 89; `clipTo` 137 / 107; `pastLine` 824 / 124; `isInside` 971 / 119; `stacked` 653 / 691; `sharing` 665 / 703; `strayBlocks` 685-699 / 721-738; `strayNumbers` 740-755 / 761-775; report assembly 445-458 / 69-80; fault wording 958-966 / 560-570. Sweep: `function <name>\(` for each name over both files, then a side-by-side read. Complete.
- **Impact on plan / report**: a later correction to one script, such as pending task 34 on the walker, can leave the other behind. Files: both scripts, the new file, `render.sh`, `ui-capture/SKILL.md`.

- **Library/API or file**: `claude/skills/ui-capture/scripts/render.sh:393` `drive` and `:308` `drive_js`
- **Source**: `render.sh` read in full, and its version at `HEAD`
- **Evidence-grade**: high
- **Finding**: The new drive mode repeats the capture mode's set-up in shell and in page script; give each repeated step one function in `render.sh`.
- **Details**: `drive` repeats the size parsing, the HTML file check, the browser lookup, the names of the working copies beside the page and the viewport check. `drive_js` repeats the removal of its own script elements, the error text clean-up, the `uiCapture` mark with the viewport text, and the wait for load. `dump_framed` and `dumped` are already shared, so the pattern exists.
- **Counter**: The two modes' messages differ on purpose, so a shared viewport check must take its wording as an argument; if that makes the helper longer than the two copies, leave that one step.
- **Instances**: `drive` / `render` lines: 395-396 / 444-445; 398 / 446; 400-402 / 451-453; 405-409 / 457, 464-467; 430-431 / 509-510. `drive_js` / `driver_js` lines: 313-315 / 254-258; 322 / 286; 317-318 / 263, 283; 339-340 / 299-300. Found by reading; complete for this file.
- **Impact on plan / report**: one file, no change of behaviour. `fixtures/self-test.sh` covers both modes.

- **Library/API or file**: `claude/skills/ui-capture/scripts/geometry-probe.js:621` `inWindow` and `:939` `whollyOut`
- **Source**: the file read in full, and its version at `HEAD`
- **Evidence-grade**: high
- **Finding**: Three tests are written twice in the probe; write each once at the top level of the script.
- **Details**: `inWindow` is the exact negation of `whollyOut`. The distance a side stands out of the window is worked out at 868 in `faultAt` and again at 913 in `outermostOut`. `isPaintedBox` at 185 repeats the background test of `hasGround` at 494, without its `background-clip: text` exception.
- **Counter**: `faultAt` returns 0 for the bottom side where `outermostOut` treats every side but left and right as the top; `outermostOut` is only called with a side `faultAt` reported, so one function serves both. For the third pair, calling `hasGround` from `isPaintedBox` changes the answer for an empty element with `background-clip: text`, which draws nothing.
- **Instances**: 621 and 939; 868 and 913; 185 and 494. Found by reading; complete for this file.
- **Impact on plan / report**: one file. If a report changes, `PROBE_VERSION` and `WEB_PROBE` in `tomlctl/src/capture/mod.rs:28` rise together.

- **Library/API or file**: `claude/skills/ui-capture/fixtures/self-test.sh:25` `compare_geometry` and `:51` `compare_capture`
- **Source**: the file read in full
- **Evidence-grade**: high
- **Finding**: Both functions extract a JSON list from the page and compare it with the report as a multiset; use one Node script for both.
- **Details**: The extraction differs only in the element id (29-30 and 55-56). The matching loop takes each entry out of a list and reports what is left on either side (36-44 and 67-75), by equality in one and by prefix in the other.
- **Counter**: Geometry entries match exactly and capture entries by prefix, so a shared matcher must take the test as an argument; a prefix match alone would let `#a` pass for `#ab`.
- **Instances**: the two functions named; complete for this file.
- **Impact on plan / report**: one file, test code only.

- **Library/API or file**: `claude/skills/ui-capture/fixtures/capture.sh:26` `tui_size`, and `tomlctl/tests/capture_check.rs:369` in `grid_faults_in_the_shipped_grids_are_found`
- **Source**: `tomlctl sweep -e '80x12' -e '\{ 12 \} else \{ 24 \}'`: two hits, coverage complete
- **Evidence-grade**: high
- **Finding**: The sizes of the nine shipped grids are declared in the script and again in the test; put them in one file that both read.
- **Details**: The web fixtures already do this with `fixtures/web/states.txt`, one `<name> <size>` line per state. The file must sit outside `fixtures/tui/`, or have another extension, since `capture.sh` takes every `tui/*.txt` for a grid.
- **Counter**: If the test is meant to state the sizes independently as its expectation, the copy is a check; the test has no comment saying so, and a wrong size there would fail as a `size` fault.
- **Instances**: the two sites named; complete.
- **Impact on plan / report**: adding a grid then takes one edit. Files: `capture.sh`, `capture_check.rs`, one new sizes file such as `fixtures/tui-sizes.txt`.

- **Library/API or file**: `tomlctl/src/capture/mod.rs:252` `read_states` and `tomlctl/src/capture/shapes.rs:66` `read_json`
- **Source**: both files read in full; `tomlctl/src/json.rs:217` read for an existing helper
- **Evidence-grade**: high
- **Finding**: Both read a file, parse it as JSON, and tell absent from unreadable with a text reason; keep that in one helper in `capture/mod.rs`.
- **Details**: A helper returning `Result<Option<JsonValue>, String>` serves both: `read_states` then checks for an object, and `read_json` turns `None` into its `not-read` evidence. The existing `read_json_file` in `json.rs` is private and returns tagged errors for a failing command, so it is not the home.
- **Counter**: The shared part is about eight lines; if a third caller is wanted before extracting, this can wait.
- **Instances**: `mod.rs:253-260` and `shapes.rs:71-85`. Sweep: `fs::read\(` and `from_slice\(&` under `tomlctl/src`; within the change, complete.
- **Impact on plan / report**: two files, no change of behaviour.

- **Library/API or file**: `claude/skills/ui-capture/SKILL.md:49`, `claude/skills/ui-capture/references/report.md:11` and `claude/skills/tomlctl/references/capture.md:73`
- **Source**: the three files read in full; task 8 in the flow's task store
- **Evidence-grade**: high
- **Finding**: Two contract facts are stated in full twice; keep them in `ui-capture/SKILL.md` and point there.
- **Details**: The naming of sized and themed outputs is at `SKILL.md:46-49` and again at `report.md:11`; the example `library-02+dark@800x600` can move with it. The `[[shapes]]` declaration, with the same example, is at `SKILL.md:22-24` and `:35` and again at `capture.md:73-80`. The comparison rules at `capture.md:82-87` belong to the check and stay.
- **Counter**: Task 8 asks for the naming in `SKILL.md`, so that is the home; if a project is meant to read `report.md` alone, its copy is there on purpose, though `SKILL.md:116` sends a reader to it for that naming and should change with it.
- **Instances**: the pairs named. Found by reading the changed documents; complete for them.
- **Impact on plan / report**: `report.md`, `capture.md` and one row of `SKILL.md`.

Coverage: read in full the change to every listed file and every untracked one; ran `owners list` with every path, the scratch QML import and the sweeps above; no build or test suite was run. Ruled out: `WEB_PROBE` and `QML_PROBE` against the script constants (a test holds them equal); `path_glob` (extracted from code already in the file); the character width tables (`tomlctl` depends on no width crate, and glimpse's `char_width` is on the wrong side of the dependency); stacking-context against containing-block tests in the probe (different CSS rules); the overlay mark in both `SKILL.md` and `report.md`, and the key list in the review check (task 8 asks for them); flag tables and capability rows in several documents (the repository's convention); shared markup among fault pages (each page stands alone); the two missing-directory tests and the `contents` helper in `capture_check.rs` (a few lines of test code each).
