Verdict: a worker could not carry milestone C out exactly as written; 5 points stop it, and no premise about the code is false.

```toml sources
read_at = "0f5da302a2a4502c2d8dc624ae134dfcbf22b042"
dirty = ["docs/flows/ui-design-path/design/direction.md"]

[[source]]
path = "docs/flows/ui-design-path/design/direction.md"
line = 22
claim = "The Overarching section settles what each grade changes; task 19's worker view does not print it."

[[source]]
path = "docs/flows/ui-design-path/design/direction.md"
line = 66
claim = "The Milestone C section is the only direction text the four worker views print."

[[source]]
path = "claude/agents/plan-worker-deep.md"
line = 34
claim = "A worker reads its task through the worker view; nothing sends it to the rest of direction.md."

[[source]]
path = "tomlctl/src/cli/dispatch/tests/skills.rs"
line = 512
claim = "The dispatch tests fail on a skill link whose target file does not exist."

[[source]]
path = "claude/skills/tomlctl/references/capabilities.md"
line = 25
claim = "The file lists features, one row each, and has no list of commands or engines."

[[source]]
path = "tomlctl/src/cli/dispatch/tests/carriers.rs"
line = 185
claim = "The table task 22 extends exists; the test passes while it has no design.md entry."

[[source]]
path = "claude/skills/flow-preflight/SKILL.md"
line = 64
claim = "The Rows table has the four columns task 22's row needs."

[[source]]
path = "claude/commands/plan.md"
line = 3
claim = "A carrier declares its argument syntax in argument-hint and a Bindings table."

[[source]]
path = "claude/skills/ui-capture/scripts/render.sh"
claim = "Renders and measures a page as loaded; it presses no key."
```

## Unactionable points

**1. Task 19: the grade table's cells are not all settled in what the worker receives.**
- Sentence: "the table of placeholder, forming and settled: what directions vary in, where looks come from, what the critic asks, which rules block, what becomes of a new pattern."
- Settled in the view: which rules block (`design/records.md#the-design-home`, D20), what the critic asks (D18), and the placeholder's freedom in layout with looks from tokens and shared parts.
- Missing: what directions vary in under forming and settled, where looks come from under those two, and what becomes of a new pattern at any grade.
- The first two are settled in `design/direction.md:22` ("Grades set the work": forming adds the look of areas still open, settled varies arrangement only). That is in the Overarching section, and the view prints only `#milestone-c`. The worker body sends the worker to the view alone.
- I found no answer for "what becomes of a new pattern" in the view or in `direction.md`. The task names `notes/design-document.md` as precedent and it may hold one; my reading rules bar me from opening it.
- Would settle it: cite the Overarching section in task 19's design field, and state the new-pattern rule for each grade.

**2. Task 20: the skill is never told that the specimen page exists.**
- Sentence: "(5) Show choices as specimens in pairs, on one local page".
- Task 21 writes that page (`assets/specimens.html`) and its guide (`references/specimens.md`). Task 20's view names neither, and both tasks need only task 19, so they can run side by side.
- A worker on task 20 would have to invent a page or describe one, and `SKILL.md` would not point to task 21's files. No task in the milestone is told to add that pointer: task 21 does not hold `SKILL.md`.
- If the worker does learn of the files and links them before task 21 has written them, `skill_markdown_links_resolve` (`skills.rs:512`) fails its task check.
- Would settle it: name both files in task 20's detail, and make task 20 need task 21.

**3. Task 21, unproven look: choosing, "neither", the note and the answer line have no check that shows them working.**
- The behaviours: "keys 1, 2 and 0 for 'neither'", "room for a note", "ends with the answers as one line of text the user pastes into the chat".
- The accept entries are one render of the page as loaded, and a grep for network addresses. Neither presses a key or reaches the last pair. There is no look entry.
- A page whose keys do nothing passes both.
- Would settle it: a driving check that answers the example pairs and reads the final line, or a look entry.

**4. Task 22: `capabilities.md` is in the files as an edit, and nothing says what to edit.**
- Neither the action nor the detail mentions `claude/skills/tomlctl/references/capabilities.md`.
- That file lists features, one row each. The two names the new row requires, `capture_check` and `design_home`, belong to tasks 5 and 9, which each hold this same file. Task 22 adds no capability.
- A worker must guess between leaving it alone and adding text of its own.
- Would settle it: drop the file from task 22, or name the row it writes.

**5. Task 22: the form of the optional area is not given.**
- Sentence: "takes free text (what the user wants to work on), an optional area and any number of image paths or links".
- A carrier declares its syntax in `argument-hint` and a Bindings table (`claude/commands/plan.md:3`). An area name and free text are both plain words, so the worker must choose between a flag, a position, or leaving the skill to recognise an area in the text.
- Task 20, which writes the skill that receives it, does not mention an area argument either.
- Would settle it: one line giving the argument form.

## False premises

None found. Checked and true:
- `carrier_invokes_required_skills` exists with the table task 22 extends (`carriers.rs:185`). It needs an invoking phrase such as "invoke the `design-language` skill", which its comments state.
- The preflight table has the columns the task names, and checks 1 to 4 exist. `preflight_table_names_are_reported` will accept the two names once tasks 5 and 9 have landed. The installed 0.35.0 lacks both, as expected.
- `tomlctl design check` does not exist today; task 9 in milestone B adds it.
- The dispatch tests do cover skill links, commands and length limits (500 lines for a body, 600 for a reference).
- Every precedent path other than the barred note exists, and section 1 of `open-and-challenge.md` holds the interview.

## Check commands

Each was run from the repo root on the present tree. "Fails now" is right for a forward check whose files are not written.

| Task | Command | Result | Remark |
|---|---|---|---|
| 19 | the five-part grep over `grades.md` and `document.md` | exit 2, files absent | Fails now for the right reason. Its text claims the part table's four columns, but it looks only for "use instead" and "Choosing a part" |
| 20 | the four-part grep over `SKILL.md` | exit 2, file absent | Fails now for the right reason. Its text claims all four modes; it looks for "revision" and "placeholder" only, so the first-session and accepted-pattern modes can be missing |
| 20 | `bash scripts/gate-stamp.sh run dispatch-tests` | not run | Compiles the crate; the gate's to run |
| 21 | the `render.sh` and `node` check | exit 2, `render.sh: no HTML file at 'claude/skills/design-language/assets/specimens.html'` | Fails now for the right reason, but passes on an empty page: the same command over a blank HTML file in my scratch directory exited 0. It does not show that the example pair is drawn |
| 21 | `test -f ... && ! grep -Eq 'https?://' ...` | exit 1, file absent | Fails now for the right reason |
| 22 | the three-part grep over `design.md` and the preflight skill | exit 2, `design.md` absent | Fails now for the right reason |
| 22 | `cargo test ... cli::dispatch::tests::carriers` | not run | Compiles the crate. By reading, it passes whether or not `design.md` is added to the table, so nothing proves "the carrier test covers the new command" |

## Coverage

- Tasks read: 19, 20, 21 and 22 in full. I also read the task sections of 5 and 9, to see who owns the capability rows, and the file lists of the other tasks.
- Files read: `flow-preflight/SKILL.md`, `commands/plan.md`, `capabilities.md`, `carriers.rs`, `carrier_capabilities.rs`, `skills.rs` (the limit and link tests), `render.sh`, `gates.toml`, the opening of `gate-stamp.sh`, `dialogue/SKILL.md`, `open-and-challenge.md` section 1, `ui-capture/SKILL.md`, the opening of `defects.md`, `panel.html`, and parts of `plan-worker-deep.md`.
- `design/direction.md` was read whole, beyond what the views print, to tell a missing answer from one the view leaves out.
- Not checked: `notes/design-document.md`, barred by my reading rules, and the two commands that compile the crate.
