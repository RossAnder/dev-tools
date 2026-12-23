Verdict: Yes, seven duplicates: one repeated shell procedure (`claude/skills/ui-capture/fixtures/self-test.sh:166` copies `test_plan_page` at line 154), one repeated picture viewer with no home to share (`claude/skills/design-language/assets/specimens.html:136`), and five facts written twice in the design-language prose.

```toml sources
read_at = "de9e6b390ec9017dd6bfdff6dd78625890f59313"
dirty = ["claude/skills/ui-capture/fixtures/self-test.sh", "claude/skills/design-language/SKILL.md", "claude/skills/design-language/assets/specimens.html", "claude/skills/design-language/references/document.md", "claude/skills/design-language/references/grades.md", "claude/skills/design-language/references/session.md", "claude/skills/design-language/references/specimens.md"]

[[source]]
path = "claude/skills/ui-capture/fixtures/self-test.sh"
line = 166
claim = "`test_specimens` runs the same steps as `test_plan_page` at line 154; `expect_drive` at line 118 is a third, older form"

[[source]]
path = "claude/skills/design-language/assets/specimens.html"
line = 136
claim = "the full-size picture dialog; its two CSS rules are identical to those of page.html, and the comment at line 8 describes the pair format"

[[source]]
path = "tomlctl/src/plan/page.html"
line = 65
claim = "the committed full-size picture dialog; its script is at line 77"

[[source]]
path = "tomlctl/src/plan/page.rs"
line = 40
claim = "page.html is compiled into tomlctl with include_str"

[[source]]
path = "claude/skills/design-language/references/specimens.md"
line = 36
claim = "Filling the page: the pair format a second time"

[[source]]
path = "claude/skills/design-language/references/document.md"
line = 56
claim = "the parts table format; also line 82 on new patterns, line 115 on reference entries, line 135 on an existing document"

[[source]]
path = "claude/skills/tomlctl/references/design.md"
line = 147
claim = "The table of parts: the committed statement of the format"

[[source]]
path = "claude/skills/design-language/references/grades.md"
line = 35
claim = "what is a fault in a new pattern; line 5 says only the user changes a grade"

[[source]]
path = "claude/skills/design-language/references/session.md"
line = 77
claim = "what to save of each reference; also line 38 on the draft and line 165 on one area"

[[source]]
path = "claude/skills/design-language/SKILL.md"
line = 46
claim = "the rules list, lines 46 to 52, and the one-area rule at line 35"
```

## Answer

1. Driving a stored page: `self-test.sh:166-178` and `:154-163`. Home: one helper in `self-test.sh`.
2. Full-size picture viewer: `specimens.html:127-128,136-137,164,202-213,348` and `tomlctl/src/plan/page.html:52-53,65-66,74,77-87`. There is no home both can load.
3. Format of the parts table: `document.md:32,56-80` and `tomlctl/references/design.md:147-162`. Home: `design.md`.
4. When a new pattern is at fault: `document.md:82` and `grades.md:35`. Home: `grades.md`.
5. Format of a specimen pair: `specimens.html:9-16` and `specimens.md:38-57`. Home: `specimens.md`.
6. What is kept of a reference: `session.md:77` and `document.md:115-122`. Home: `document.md`.
7. Session rules stated in `SKILL.md:35,46,48,51,52` and again in the references. Homes are in the record below.

Item 1 is the only one in code with a clear fix. Items 3 to 7 are small prose cuts. The Rust and pre-flight changes duplicate nothing.

## Findings

- **Library/API or file**: `claude/skills/ui-capture/fixtures/self-test.sh:166` `test_specimens`
- **Source**: `self-test.sh:154-163` and `:166-178`, read side by side
- **Evidence-grade**: high
- **Finding**: `test_specimens` repeats `test_plan_page` step for step; move the steps to one helper.
- **Details**: Both make a directory under `$tmp`, copy one page in, run `$RENDER --drive` with a script from `drive/`, compare the output, call `fail` and print the log. Even the comment "The renderer writes its working copies beside the page." is copied (lines 156 and 170). A helper such as `drive_page <name> <page> <script> <want>` leaves each test its page, script and expected text. Owners entry O16 already names this file as the owner of testing the capture scripts.
- **Counter**: Wrong if the two tests are expected to diverge; nothing in either suggests it. `expect_drive` (line 118) also runs `--drive`, but writes its script inline and checks an exit code, so it need not be folded in.
- **Instances**: `self-test.sh:test_plan_page`, `self-test.sh:test_specimens`; sweep `RENDER. --drive`; complete
- **Impact on plan / report**: one small edit in one file.

- **Library/API or file**: `claude/skills/design-language/assets/specimens.html:136` `dialog` and `picture()`
- **Source**: `diff` of `page.html:65-66` against `specimens.html:136-137` prints no difference
- **Evidence-grade**: high
- **Finding**: The click-to-see-full-size viewer is written again, and no existing home can serve both pages.
- **Details**: The dialog element with its label, its two CSS rules, the borderless zoom button and the open and close script match in behaviour. `page.html` is a template compiled into `tomlctl` (`page.rs:40`), while `specimens.html` is copied by hand and must work alone from disk, so neither can load the other. Owners entry O37 gives the local comparison pages to `tomlctl/src/plan/page.rs`. The neutral `light-dark` palettes share variable names but hold different values, so they are not copies.
- **Counter**: A shared block in `scripts/shared-blocks.toml` could hold the CSS alike in both files, as it does for the two geometry scripts; it would put markers into every generated page for two rules.
- **Instances**: `tomlctl/src/plan/page.html`, `claude/skills/design-language/assets/specimens.html`; `fixtures/drive/plan-page.html` is generated output of the first; sweeps `showModal`, `cursor: zoom-out`; complete
- **Impact on plan / report**: no change; leaving both copies is reasonable.

- **Library/API or file**: `claude/skills/design-language/references/document.md:56` "Choosing a part"
- **Source**: `document.md:32,56-80`; `claude/skills/tomlctl/references/design.md:147-162`
- **Evidence-grade**: high
- **Finding**: The table format that `tomlctl` parses is stated in full a second time; link to `design.md#the-table-of-parts` for it.
- **Details**: Both give the exact heading, the four columns, one row per job, the part as a file stem in backticks with the same `SegmentedControl.svelte` example, and the `Internal:` line. The advice in `document.md` on wording a job, on misuse and on pairs people confuse is its own and stays, as may its fuller example.
- **Counter**: Wrong if authors are meant to write the table without opening the `tomlctl` reference; but `document.md:145` already sends them there for the declaration.
- **Impact on plan / report**: a prose cut in `document.md`.

- **Library/API or file**: `claude/skills/design-language/references/document.md:82` "Choosing a part", last paragraph
- **Source**: `document.md:82`; `grades.md:35`
- **Evidence-grade**: high
- **Finding**: Both say that forcing a part into a job, and building a second part for a job that has one, are faults; keep it in `grades.md`.
- **Details**: `document.md:82` already links to `grades.md#what-becomes-of-a-new-pattern` in the sentence before, so its last sentence can go.
- **Counter**: Wrong if a reader is given line 82 without the linked section and needs the warning there.
- **Impact on plan / report**: one sentence in `document.md`.

- **Library/API or file**: `claude/skills/design-language/assets/specimens.html:9` opening comment
- **Source**: `specimens.html:9-16`; `specimens.md:38-57`
- **Evidence-grade**: high
- **Finding**: The comment and "Filling the page" both define the pair format; keep the definition in `specimens.md`.
- **Details**: Repeated are what to replace, what `shared` holds, `data-pair`, `data-specimen`, when `data-height` applies, the names showing only in the answer line, and the one-`img` form. The comment already points to `specimens.md`, so it can keep that pointer and the replace instruction.
- **Counter**: Wrong if the page is meant to be filled by someone without the skill at hand.
- **Impact on plan / report**: a comment cut in `specimens.html`.

- **Library/API or file**: `claude/skills/design-language/references/session.md:77` "Take the references"
- **Source**: `session.md:77`; `document.md:115-122`
- **Evidence-grade**: medium
- **Finding**: The four things kept of a reference, and that its image stays out of the repository, are listed twice; point step 2 at `document.md#references`.
- **Details**: Both list the link or a description, the date, what to take and what to leave.
- **Counter**: Line 77 is about saving to the draft and line 115 about the final document, so a shorter draft form would be a reason for both; today they are the same.
- **Impact on plan / report**: one sentence in `session.md`.

- **Library/API or file**: `claude/skills/design-language/SKILL.md:46` "Rules", and "One area" at line 35
- **Source**: `SKILL.md:35,46,48,51,52` against the places under Instances
- **Evidence-grade**: medium
- **Finding**: Five session rules are stated in `SKILL.md` and again in a reference; give each one home.
- **Details**: `SKILL.md` is loaded for every session, so it is the home for the two session-only rules: no screen of the project changes, and the draft is never staged. The other three belong to the reference that develops them: the grade is the user's (`grades.md:5`, which is also read on its own), an existing document only gains what it lacks (`document.md:135`), and one area (`session.md:165`).
- **Counter**: Wrong if the short rules list is a deliberate summary to survive compaction; no file or run note says so, and `task-19.md` says the grade rule is stated once, in `grades.md`.
- **Instances**: grade: `SKILL.md:46`, `grades.md:5`; no screen: `SKILL.md:48`, `session.md:109`, `specimens.md:66`; existing document: `SKILL.md:51`, `document.md:135`; draft: `SKILL.md:52`, `session.md:38`; one area: `SKILL.md:35`, `session.md:165`; sweep `never staged|gains only what it lacks|Only the user changes a grade|The grade is the user`, the rest found by reading; incomplete (≥11)
- **Impact on plan / report**: optional trimming; no behaviour depends on it.

Coverage: read in full the eight untracked files and the diff of the three changed ones, plus `page.html`, `drive/plan-page.js`, `tomlctl/references/design.md`, `flow-preflight/SKILL.md` and `ui-capture/SKILL.md`; read `self-test.sh` from line 100, and `render.sh`, `carriers.rs` in part. Ran `tomlctl owners list` over all eleven files, `tomlctl sweep` and `diff`; the self-test was not run. Ruled out: the key table at `document.md:147-157` (says what to write, links to `design.md` for the format, and `task-19.md` records that choice); the repeated tide tables in `specimens.html:41-47,54-60` and `:70-79,85-94` (each specimen is drawn in its own document, and only its style may differ); the answer line in `self-test.sh:169` and `specimens.md:83` (a test's expected text and a documentation example); the size check in `drive/specimens.js:15` against `fit()` (a test must measure for itself); `commands/design.md`, the `design` pre-flight row and the `carriers.rs` entry (each registers the command in the place that owns it).
