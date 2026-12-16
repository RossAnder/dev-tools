Verdict: an inspector gets only bare state names, look numbers and two paths (claude/workflows/implement-visual.js:179) plus unrestricted Read/Bash; no per-state manifest source exists (ui_states are bare strings, tomlctl/src/tasks/schema.rs:336), plants are declared only in prose and project code, and the harness's own guidance prescribes the oversized 60 px plant (claude/skills/ui-capture/references/defects.md:119), so plant size can be required only by a new paired-twin diff check

```toml sources
read_at = "1da5f601e6ce5efe1ae63213cc75671b1ef408d5"
dirty = []

[[source]]
path = "claude/workflows/implement-visual.js"
line = 179
claim = "inspectorPrompt gives slug, milestone, round, capture_dir, design, note path, state names with look numbers, and the looks; nothing describing what a state shows"

[[source]]
path = "claude/workflows/implement-visual.js"
line = 161
claim = "the prompt hides controls by name order and shared looks; the only blindness the harness enforces is inside the prompt"

[[source]]
path = "claude/workflows/implement-visual.js"
line = 159
claim = "note paths sit in docs/flows/<slug>/notes/run/, beside earlier rounds' notes"

[[source]]
path = "claude/agents/ui-inspector.md"
line = 4
claim = "inspector holds Read, Grep, Glob, Bash, Write with no read restriction"

[[source]]
path = "claude/agents/ui-inspector.md"
line = 51
claim = "Controls section tells it plants exist but forbids nothing about reading the capture script, the declaration, plan stores or earlier notes"

[[source]]
path = "claude/skills/ui-capture/SKILL.md"
line = 80
claim = "skill (preloaded into the inspector) says the inspector never reads the declaration's controls, and in the same breath tells it the declaration lists them"

[[source]]
path = "claude/skills/ui-capture/SKILL.md"
line = 26
claim = "the declaration's keys are command, out, paths, controls; no per-state description field"

[[source]]
path = "tomlctl/src/tasks/schema.rs"
line = 336
claim = "ui_states and ui_controls are Vec<String>: names only"

[[source]]
path = "tomlctl/src/plan/emit.rs"
line = 451
claim = "gate-list visual object emits states, controls, looks; the engine copies them verbatim into the Workflow args"

[[source]]
path = "claude/skills/plan-engine/references/ui-layout.md"
line = 83
claim = "the plant is chosen in prose and 'given to the row that builds the states'; example is a 60 px band"

[[source]]
path = "claude/skills/ui-capture/references/defects.md"
line = 119
claim = "control guidance sizes plants 'a careful judge would catch: a 60 px reserved band'"

[[source]]
path = "claude/skills/implement-engine/references/visual.md"
line = 146
claim = "each round's captures and notes are copied to docs/flows/<slug>/notes/run/visual-<id>-<r>/, readable by later rounds' inspectors"

[[source]]
path = "claude/skills/implement-engine/references/visual.md"
line = 207
claim = "visual fix rows carry state, class and location (but not detail); the only structured record of real defects is free text"
```

## Answer

- **What an inspector gets today.** The prompt (`implement-visual.js:179`) carries slug, milestone, round, `capture_dir`, `design`, its note path, each state's name with its look numbers, and the looks `{task, accept, behaviour}`. Nothing says what a state shows, its route or its fixture. The prompt hides controls well (name order, shared looks, `:161`), but the agent (`ui-inspector.md:4`) holds unrestricted Read/Grep/Glob/Bash. Its body forbids none of these: `.claude/ui-capture.toml`, the capture script, the flow's `tasks.toml`/`plan.toml`, or earlier rounds' notes and copies under `notes/run/` (`visual.md:146`). The preloaded `ui-capture` skill even tells it that the declaration lists the controls (`SKILL.md:80`, `:26`).
- **Where a manifest could come from.** No source exists yet. `ui_states` are bare strings (`schema.rs:336`), the declaration has no per-state field, and `--list` prints names only. There are two places one could live. (a) The plan store: a per-state description authored at ui-layout step 5, carried by `emit gate-list`'s `visual` object (`emit.rs:451`) into the prompt. Its weakness is that the store stays readable. (b) The capture command: a `manifest.json` written under `--out` beside `geometry.json`, so everything an inspector needs is in `capture_dir`. A control's entry must read like a clean sibling's either way. A manifest only takes away the reason to open the script; it hides nothing.
- **Where controls and plants are declared.** Control names live in `ui_controls` (milestone) and in the declaration's `controls` (for review lenses). The planted defect itself is never structured. It is prose on the building row's spec (`ui-layout.md:83`) and code or comments in the project's capture script or fixtures. Any of these can be read.
- **Requiring plants sized like real defects.** First, the harness's own guidance causes the observed 60–92 px plants: `defects.md:119` and `ui-layout.md:83` both give "a 60 px band" as the model. Rewording them is the cheap fix. Prose cannot enforce size, though. The one mechanical check is to pair each control with a clean twin state and have the visual pass (orchestrator or a tomlctl verb) diff the twin captures: changed-pixel bounding box for PNG, changed cells for `.txt`. It would refuse a plant above a bound, either fixed or taken from prior rounds' real-defect sizes. tomlctl has no image crate, so this `needs-plan`. Declaring a plant's class or size anywhere in the tree leaks it unless the inspector is told not to read it.

## Findings

- **Library/API or file**: claude/agents/ui-inspector.md:51 (`## Controls`) and :4 (`tools:`)
- **Source**: read of the file at HEAD; claude/skills/ui-capture/SKILL.md:80
- **Evidence-grade**: high
- **Finding**: the inspector is free to read every file that names a plant, and its brief forbids none of them. Add an explicit no-read list: `.claude/ui-capture.toml`, the declaration's `command` source and fixtures, `.claude/flows/<slug>/`, and `docs/flows/<slug>/notes/run/visual-*` other than its own note. Forbid the note from guessing which state is planted.
- **Details**: The only "never read controls" rule is in the preloaded skill (`SKILL.md:80`), and the same sentence tells the inspector the list exists. B-1d8b0259 recorded 10 of 43 inspectors opening the script or declaration. B-d267e4fb recorded later-round inspectors reading earlier notes. That backlog item's `area` names `implement-v2-visual.js`, which is now `implement-visual.js`.
- **Counter**: a harness-level read deny for inspector dispatches (none found in the agent frontmatter) would make the prose rule redundant.
- **Impact on plan / report**: a one-file brief change plus a SKILL.md:80 rewording. On its own it is soft, because enforcement is by instruction only.

- **Library/API or file**: tomlctl/src/tasks/schema.rs:336 (`MilestoneSpec::ui_states`); claude/skills/ui-capture/SKILL.md:26
- **Source**: read at HEAD; tomlctl/src/plan/emit.rs:451
- **Evidence-grade**: high
- **Finding**: no per-state manifest source exists. A new one is needed, either in the plan store (emitted through the `visual` object) or written by the capture command under `--out`. Choosing between them `needs-plan`.
- **Details**: The plan-store route touches `schema.rs`, `plan/milestone.rs` (`--ui-state` flag shape), `emit.rs`, `implement-visual.js` (`argProblems`, `inspectorPrompt`), `visual.md` §5, `plan-milestone.md` and `ui-layout.md` §5. The capture-contract route touches `ui-capture/SKILL.md` (new output), `visual.md` §4 (whole-capture check), `ui-inspector.md` and per-project capture code.
- **Counter**: if inspectors opened the script for fixtures even with a manifest in hand, the manifest would not cut the leak; B-d267e4fb's "to check its fixtures" suggests a manifest would answer that need.
- **Impact on plan / report**: decides where states get described. The capture-command route keeps the inspector's reads inside `capture_dir`.

- **Library/API or file**: claude/skills/ui-capture/references/defects.md:119; claude/skills/plan-engine/references/ui-layout.md:83
- **Source**: read at HEAD; grep "60 px"
- **Evidence-grade**: high
- **Finding**: both control guides give a 60 px band as the model plant, which matches the 60–92 px plants B-1d8b0259 observed against 1–16 px real defects. Reword them to ask for a plant at the size of the surface's smallest plausible real defect, e.g. a few px or one cell.
- **Details**: `defects.md:119` asks for "a size a careful judge would catch: a 60 px reserved band, … a panel twice the height of its content". `ui-layout.md:83` repeats "such as a 60 px band reserved for a toolbar".
- **Counter**: if planners chose large plants for another stated reason (none found in either file), rewording would not change the sizes.
- **Impact on plan / report**: a cheap edit, but it is guidance only and nothing checks it.

- **Library/API or file**: claude/skills/implement-engine/references/visual.md:146 (keep-the-evidence copy) and :207 (fix-row reason)
- **Source**: read at HEAD; `grep -nE '^(image|png|resvg)' tomlctl/Cargo.toml` → no match
- **Evidence-grade**: medium
- **Finding**: the only enforceable size requirement is a twin diff. Each control declares the clean state it differs from. After capture, the pass measures the control-vs-twin difference (PNG bounding box or `.txt` changed cells) and refuses a plant above a bound. `needs-plan`.
- **Details**: Real-defect size is recorded nowhere as a number. Fix rows hold only free-text location (`:207`), and only `geometry.json` `detail` strings carry measurements. So the bound must be fixed in the contract, or derived from geometry entries. No image dependency exists in tomlctl, and the twin pairing would be new milestone data (`ui_controls` as `{state, twin}`), which itself names controls in a readable store.
- **Counter**: if dropping controls in favour of a cheaper proof (B-1d8b0259's last option) is chosen, this check is moot.
- **Impact on plan / report**: this is the design choice between enforced plant size and dropping or replacing controls.

Coverage: read in full claude/workflows/implement-visual.js, claude/agents/ui-inspector.md, claude/skills/ui-capture/SKILL.md, claude/skills/implement-engine/references/visual.md. Read in part defects.md (controls section), ui-layout.md §4–5, schema.rs MilestoneSpec, emit.rs visual object, check.rs ui_findings, visual.test.mjs (prompt-leak tests). Checks run: backlog get B-1d8b0259 B-d267e4fb, grep ui_states/ui_controls/plant across claude/ and tomlctl/src, Cargo.toml image deps. Ruled out: the prompt itself leaking controls (the test at visual.test.mjs, "no prompt says which states are controls", covers it), and geometry.json leaking control-ness (keys are state names only).
