Verdict: Twelve duplicates; the two to fix first have already drifted: two recipes for `changes.patch` (claude/agents/direction-builder.md:80, claude/skills/implement-engine/references/surface-loop.md:100) and three lists of the agents a UI milestone needs (claude/skills/flow-preflight/SKILL.md:46).

```toml sources
read_at = "8f0eefb8c8c30a1b28e0d2a20714e32c2613adb5"
dirty = [
  "claude/agents/direction-builder.md",
  "claude/agents/ui-critic.md",
  "claude/skills/flow-preflight/SKILL.md",
  "claude/skills/implement-engine/references/drain.md",
  "claude/skills/implement-engine/references/finish.md",
  "claude/skills/implement-engine/references/finished-look.md",
  "claude/skills/implement-engine/references/gate.md",
  "claude/skills/implement-engine/references/reentry.md",
  "claude/skills/implement-engine/references/run-milestone.md",
  "claude/skills/implement-engine/references/surface-loop.md",
  "claude/skills/plan-engine/references/elaborate.md",
  "claude/skills/plan-engine/references/ui-directions.md",
  "claude/skills/plan-engine/references/write-and-prove.md",
  "claude/skills/ui-capture/fixtures/self-test.sh",
  "claude/skills/ui-critique/SKILL.md",
  "claude/skills/ui-critique/pairs/answers.html",
  "claude/skills/ui-critique/pairs/draw.sh",
  "claude/skills/ui-critique/references/judging.md",
  "claude/workflows/ui-directions.js",
  "claude/workflows/ui-judge.js",
]

[[source]]
path = "claude/agents/direction-builder.md"
line = 80
claim = "Patch recipe with --no-ext-diff, --no-color and fixed prefixes; the grade table is at 37-45"

[[source]]
path = "claude/skills/implement-engine/references/surface-loop.md"
line = 100
claim = "Second patch recipe, without those flags"

[[source]]
path = "claude/skills/flow-preflight/SKILL.md"
line = 46
claim = "Agents a surface milestone, a ui_states milestone and the planner need"

[[source]]
path = "claude/skills/implement-engine/references/run-milestone.md"
line = 124
claim = "The same agent list again; the .implement-runs exemption is at 53"

[[source]]
path = "claude/skills/plan-engine/references/ui-directions.md"
line = 153
claim = "The planner's agent list, with verification; today's screen at 178-190; the commit list at 311"

[[source]]
path = "claude/skills/ui-critique/pairs/answers.html"
line = 15
claim = "Page frame, picture viewer, note, keys and copy line rewritten"

[[source]]
path = "claude/skills/design-language/assets/specimens.html"
line = 94
claim = "The committed page that already holds them"

[[source]]
path = "claude/workflows/ui-judge.js"
line = 131
claim = "short; CRITIC_SCHEMA at 99-104; critic prompt at 137-139"

[[source]]
path = "claude/workflows/ui-directions.js"
line = 217
claim = "short; CRITIC_SCHEMA at 179-184; critic prompt at 315-317; isObject at 86"

[[source]]
path = "claude/workflows/implement-visual.js"
line = 114
claim = "The isObject that was there before"

[[source]]
path = "claude/skills/ui-critique/pairs/draw.sh"
line = 49
claim = "Finds and starts the QML runner; lists pairs at 28-31; reads brief.toml at 99-100"

[[source]]
path = "claude/skills/ui-capture/fixtures/self-test.sh"
line = 187
claim = "Already found and started the QML runner; the change adds pair listing at 228-230 and brief parsing at 260-264"

[[source]]
path = "claude/skills/implement-engine/references/finished-look.md"
line = 42
claim = "Old-screen capture at 42-74; step table at 25-32; round derivation at 86; critic's notes at 234"

[[source]]
path = "claude/skills/implement-engine/references/reentry.md"
line = 22
claim = "The step index, with before, look, change and commit rows"

[[source]]
path = "claude/skills/implement-engine/references/gate.md"
line = 93
claim = "A third table from plan next steps to references"

[[source]]
path = "claude/skills/implement-engine/references/finish.md"
line = 27
claim = "Patterns before the commit, and again at 50 with the path files"

[[source]]
path = "claude/skills/ui-critique/SKILL.md"
line = 20
claim = "Steps 1 to 4 repeat the critic's agent body"

[[source]]
path = "claude/agents/ui-critic.md"
line = 14
claim = "The critic's procedure; judging rules repeated at 94-97"

[[source]]
path = "claude/skills/ui-critique/references/judging.md"
line = 97
claim = "At most three remarks; who gets a bold move at 105"

[[source]]
path = "claude/skills/design-language/references/grades.md"
line = 9
claim = "What a grade changes, owner record O41"

[[source]]
path = "tomlctl/src/plan/critique.rs"
line = 191
claim = "landed_before works out which round's build was to land"

[[source]]
path = "tomlctl/src/plan/lane.rs"
line = 551
claim = "The lane check's own exemption list"

[[source]]
path = "claude/skills/implement-engine/references/drain.md"
line = 92
claim = "The .implement-runs exemption, second copy"

[[source]]
path = "claude/skills/plan-engine/references/elaborate.md"
line = 369
claim = "Commit list with the critic's notes and design files"

[[source]]
path = "claude/skills/plan-engine/references/write-and-prove.md"
line = 118
claim = "Commit list for approval, design files only"
```

## Answer

Home in brackets; "none" means no single home exists today.

1. `changes.patch` recipe: direction-builder.md:77-84, surface-loop.md:98-108 [none; one script both call]. Drifted.
2. Agents a UI milestone needs: flow-preflight/SKILL.md:46-48, run-milestone.md:124-126, ui-directions.md:153 [flow-preflight, check 6]. Drifted.
3. Answer page: answers.html:15-303 rewrites much of specimens.html:94-346 [specimens.html].
4. Workflow helpers: ui-judge.js:99,131,139 and ui-directions.js:179,217,317; `isObject` ui-directions.js:86 and implement-visual.js:114 [none; shared blocks].
5. Starting the QML runner: draw.sh:49-52,79-80, self-test.sh:187-195 [none; a ui-capture script].
6. Listing pairs and reading `brief.toml`: draw.sh:28-31,99-100, self-test.sh:228-230,260-264 [draw.sh].
7. Capturing the old screen: ui-directions.md:178-190, finished-look.md:42-74 [finished-look.md].
8. `plan next` step to reference: reentry.md:22,31-33, gate.md:93-97, finished-look.md:25-32 [reentry.md].
9. The critic's procedure: ui-critique/SKILL.md:20-25, ui-critic.md:14-34,106 [ui-critic.md].
10. What a grade leaves open: direction-builder.md:37-45 [grades.md, O41].
11. Smaller: the round that landed, finished-look.md:86 [critique.rs:191, O34]; the `.implement-runs/` exemption, run-milestone.md:53 and drain.md:92 [lane.rs:551]. These are two of the twelve.

## Findings

- **Library/API or file**: claude/agents/direction-builder.md:77-84 and claude/skills/implement-engine/references/surface-loop.md:98-108, the `changes.patch` recipe
- **Source**: both files; both recipes run in a scratch repository under three git settings
- **Evidence-grade**: high
- **Finding**: The recipe for one artefact is written twice, and the builder loop's copy fails under common git settings. Give it one home.
- **Details**: The agent's copy passes `--no-ext-diff --no-color --src-prefix=a/ --dst-prefix=b/`; the loop's passes only `--binary`. With `diff.noprefix=true`, `diff.external` set or `color.diff=always`, the loop's patch fails `git apply -R --check` with exit 128 and the agent's passes. No home exists; a script beside `surface-loop.md` that both call would hold it. Until then, copy the four flags into surface-loop.md:100-101.
- **Counter**: Wrong if every machine that runs the loop is known to use default diff settings; the duplicate would remain, the failure would not.
- **Instances**: direction-builder.md:80-81; surface-loop.md:100-101. Sweep `git diff.*binary|no-ext-diff|src-prefix` over claude/skills, claude/agents, tomlctl/src and scripts; complete. The third hit, plan-engine/scripts/fanout-check.sh:95, writes a comparison text and no patch to apply.
- **Impact on plan / report**: fix before the first surface is built.

- **Library/API or file**: claude/skills/flow-preflight/SKILL.md:46-48, claude/skills/implement-engine/references/run-milestone.md:124-126, claude/skills/plan-engine/references/ui-directions.md:153
- **Source**: the three files; claude/workflows/ui-directions.js:268 dispatches `verification`
- **Evidence-grade**: high
- **Finding**: Which agents a UI milestone needs is listed three times, and the pre-flight's planner list lacks `verification`.
- **Details**: flow-preflight:48 names `direction-builder` and `ui-critic`; ui-directions.md:153 names those and `verification`, which the Workflow does start. run-milestone.md:124-125 repeats flow-preflight:46. Keep the lists in check 6, add `verification` to line 48, and have the other two say when to run the check and link it. run-milestone keeps the two commands that tell which path a milestone is on.
- **Counter**: Wrong if check 6 were meant only as a summary; it says what a missing agent stops, so it reads as the rule.
- **Impact on plan / report**: small edit, three files.

- **Library/API or file**: claude/skills/ui-critique/pairs/answers.html:15-303
- **Source**: `diff` of its style block with claude/skills/design-language/assets/specimens.html:94 on; reading of both scripts
- **Evidence-grade**: high
- **Finding**: needs-plan. The answer page rewrites the specimen page: grey theme, buttons, side-by-side layout, full-size viewer, note, back, next and the copy line.
- **Details**: The style blocks differ in the `h1` width, two comments, the stacking and iframe rules, `.marks`, `.grid` and `#meaning`. `byId`, `oneLine`, `selectLine`, `leave`, the note's Enter handler, the copy button and the dialog are the same code. The run note for the page (task-36) gives reasons for the arrow keys, the order and the frames, and none for a second page. specimens.html was committed first and is the home. It is copied as one file into a scratch folder, so a shared script beside it would break that use: either it learns marks and stored text grids, or a shared block holds the common part.
- **Counter**: Wrong if the answer page is used once and then deleted; the self-test drives it on every run, which says it stays.
- **Instances**: answers.html, specimens.html. fixtures/drive/answers.js:11-13 also repeats `press` of fixtures/drive/specimens.js, two lines, not worth a home.
- **Impact on plan / report**: a decision for the user or the backlog, not a quick fix.

- **Library/API or file**: claude/workflows/ui-judge.js:99-104,131-134,137-139 and claude/workflows/ui-directions.js:179-184,217-220,315-317
- **Source**: both scripts; `rg` for the names over claude/workflows
- **Evidence-grade**: high
- **Finding**: `short`, `CRITIC_SCHEMA` and the critic's prompt sentence are written in both new scripts, and `isObject` again where implement-visual.js:114 has it.
- **Details**: `short` differs only through `REASON_CHARS`, 200 and 300. A saved script cannot import, so the home is a block in scripts/shared-blocks.toml, as for `caught` and `namesNote`: one for the critic call (schema and prompt sentence), one for `short`, one for `isObject`. The prompt matters most, since the test set is meant to try the critic under the words the directions use.
- **Counter**: Wrong if the prompts are meant to differ; the only difference today is the sentence on an earlier note.
- **Instances**: `isObject` at ui-directions.js:86 and implement-visual.js:114; the rest in the two new scripts. Complete for claude/workflows.
- **Impact on plan / report**: edits to three scripts and scripts/shared-blocks.toml.

- **Library/API or file**: claude/skills/ui-critique/pairs/draw.sh:49-52,78-80
- **Source**: claude/skills/ui-capture/fixtures/self-test.sh:187-195
- **Evidence-grade**: high
- **Finding**: Finding `qmltestrunner` and starting it offscreen without a platform theme is written again in draw.sh.
- **Details**: Same PATH fallback, same message, same two environment values and the same comment on gtk3; draw.sh adds `QT_SCALE_FACTOR=1`, which the self-test lacks. The self-test is no home for a script it calls. A small runner under claude/skills/ui-capture/scripts/, beside render.sh, would serve both.
- **Counter**: Wrong if the scale factor has to differ between them; nothing in either file says so.
- **Impact on plan / report**: one new script, two callers.

- **Library/API or file**: claude/skills/ui-critique/pairs/draw.sh:28-31,99-100
- **Source**: claude/skills/ui-capture/fixtures/self-test.sh:228-230 and 260-264
- **Evidence-grade**: high
- **Finding**: Listing the pair folders and pulling the state out of `brief.toml` with `sed` is done in both scripts.
- **Details**: draw.sh lists `[0-9]*` and `breaks/[0-9]*` and reads the state name and size; test_pairs repeats the listing, and test_answers the name, with a slightly different pattern. A `--list` in draw.sh that prints pair, state and size would hold it.
- **Counter**: Wrong if the self-test repeats the parsing to check draw.sh independently; its comments claim no such thing.
- **Impact on plan / report**: optional; the briefs' shape is fixed today.

- **Library/API or file**: claude/skills/plan-engine/references/ui-directions.md:178-190
- **Source**: claude/skills/implement-engine/references/finished-look.md:42 and 56-74
- **Evidence-grade**: high
- **Finding**: How to capture the screen a surface replaces is written twice.
- **Details**: Both say: states the command prints under `--list`, a new state is no fault, the plain name for `--only`, one run per further theme, `<state>+<theme>` in the check, only `missing` and `unreadable` count although the command exits 1, and one more try. They differ rightly in where it runs and what a second failure leads to. Keep the common part in finished-look.md, "Before the first launch", and link it.
- **Counter**: Wrong if a planner should not read an implement-engine reference; ui-directions.md:227 already sends it to surface-loop.md.
- **Instances**: the `--only` and `--theme` rule also at surface-loop.md:74 and direction-builder.md:61; its home is claude/skills/ui-capture/SKILL.md, "The command".
- **Impact on plan / report**: prose edit, two files.

- **Library/API or file**: claude/skills/implement-engine/references/finished-look.md:25-32, gate.md:93-97, reentry.md:22,31-33
- **Source**: the three tables; finish.md:27 and 50
- **Evidence-grade**: high
- **Finding**: Three tables say which reference each `plan next` step leads to, and the way through "New patterns, before the commit" is said in all three and in finish.md:27.
- **Details**: reentry.md is the step index and was there before. gate.md can say to go to the step by that index; finished-look.md can keep only what the index lacks (an abandoned `before` run, a round that stays read). finished-look.md:230 and finish.md:50 both tell which path files take the design document; finish.md, step 10, is the home for that.
- **Counter**: Wrong if a session at the gate should not open reentry.md for the few lines it needs.
- **Impact on plan / report**: prose edit, four files.

- **Library/API or file**: claude/skills/ui-critique/SKILL.md:20-25
- **Source**: claude/agents/ui-critic.md:14,26,30-34,106; claude/workflows/ui-judge.js:137-139
- **Evidence-grade**: high
- **Finding**: The skill's four steps and its closing paragraph repeat the agent body it forks into.
- **Details**: Both Workflows start the same agent with the flags line and one sentence, so the body is enough. The skill needs its check at line 12, the flags and the path of judging.md, which only it can resolve. Within the body, ui-critic.md:94-97 also repeats judging.md:97 and 105 (three remarks at most, who gets a bold move); judging.md is the home, and the body keeps the form of the block.
- **Counter**: Wrong if a forked skill does not load the agent's body; line 12 of the skill rests on it doing so.
- **Impact on plan / report**: prose edit; test-set.md asks for a full run of the set after a change to the critic's body or judging.md, not to the skill.

- **Library/API or file**: claude/agents/direction-builder.md:37-45
- **Source**: claude/skills/design-language/references/grades.md:9-20; owner record O41
- **Evidence-grade**: high
- **Finding**: The agent restates what a grade leaves open, where grades.md owns it.
- **Details**: surface-loop.md:26 and ui-directions.md:70 link grades.md instead. The two tables agree today. The agent already reads the `ui-capture` skill, so it can read this file too.
- **Counter**: Wrong if the table is kept so that the agent needs no path to the skill; the file does not say so.
- **Impact on plan / report**: one-file edit.

- **Library/API or file**: claude/skills/implement-engine/references/finished-look.md:86
- **Source**: tomlctl/src/plan/critique.rs:191, `landed_before`; owner record O34
- **Evidence-grade**: medium
- **Finding**: The orchestrator is told to work out by hand which round's build landed, which `landed_before` already computes.
- **Details**: The prose gives the order of rounds and the use of `keep`; the code holds both. No verb I read prints the round before the capture check needs it, since `plan critique open` runs later and gives `stands` only when nothing changed. A verb would have to print it.
- **Counter**: Wrong if some `tomlctl` output already names that round; I read the references for `plan critique` and `plan surface`, not every verb.
- **Impact on plan / report**: a tomlctl change, so backlog.

- **Library/API or file**: claude/skills/implement-engine/references/run-milestone.md:53 and drain.md:92
- **Source**: tomlctl/src/plan/lane.rs:551-575
- **Evidence-grade**: medium
- **Finding**: Both references tell the reader to drop paths under `.implement-runs/` from `out_of_lane`; the verb keeps the list of exempt paths.
- **Details**: The lane check already leaves out the flow's stores and other named paths. Adding the run directory there, by the constant `IMPLEMENT_RUNS_DIR`, removes the sentence from both files.
- **Counter**: Wrong if the verb is meant to show an unignored run directory so that the user ignores it; neither reference says so.
- **Impact on plan / report**: a tomlctl change, so backlog.

Coverage: read in full the untracked files in scope (of the pairs: draw.sh, answers.toml, pair 01's and 03's briefs, and one side's source of each), answers.html, and the diffs of the tracked files; ran `tomlctl owners list` with every path, a style-block diff, name sweeps over claude/workflows, and the two patch recipes. I did not run the self-test or any suite. Ruled out: the surface section and the git limits in both worker bodies (a shared block, and exceptions the body has to state itself); judging.md on grades and blockers beside grades.md and plan-critique.md (the critic may read no other file, ui-critic.md:38); jobs and states in answers.html (the page's comment says they are copied, and the self-test compares them); note and pair paths in the two Workflow scripts beside surface_round.rs (a script has no shell to ask with); the definition of a UI milestone in ui-directions.md:45 beside ui-layout.md, section 1 (the flow's direction keeps the old path whole until it is removed); the repeated "`ui_states` stays with ui-layout.md" (routing lines, each with its link); the two test rigs (each models other agents). Minor and not recorded: what a UI plan's commit holds is listed at ui-directions.md:311, elaborate.md:369 and write-and-prove.md:118, and the last names no critic's notes.
