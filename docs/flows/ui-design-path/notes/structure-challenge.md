Verdict: restructure: make the surface, not the capture state, the unit that is planned, built, judged and shown; replace the milestone's flat UI keys, the chosen-mock file and the pass/fail inspector with one surface record, one critic Workflow used in both /plan and /implement, one owner for capture checks, and a design-document skill

```toml sources
read_at = "0f5da302a2a4502c2d8dc624ae134dfcbf22b042"
dirty = []

[[source]]
path = "claude/workflows/implement-visual.js"
line = 26
claim = "Inspectors get at most four states each; states fill groups in order, with no regard for surface (grouping at 193-200)"

[[source]]
path = "claude/workflows/implement-visual.js"
line = 60
claim = "The return schema holds one verdict per state and nothing about a surface"

[[source]]
path = "claude/workflows/implement-visual.js"
line = 140
claim = "A launch requires a fix round, a capture directory and a chosen-design path, and a non-empty state list"

[[source]]
path = "claude/workflows/implement-visual.js"
line = 208
claim = "The only state-to-surface relation is the state name up to its last '-'"

[[source]]
path = "claude/agents/ui-inspector.md"
line = 54
claim = "An arrangement that departs from the chosen picture is a defect of class design"

[[source]]
path = "claude/agents/ui-inspector.md"
line = 60
claim = "Any defect from any pass is a fail and may not be downgraded"

[[source]]
path = "claude/skills/plan-engine/references/ui-layout.md"
line = 25
claim = "Web and QML options are standalone HTML mocks written under the scratchpad"

[[source]]
path = "claude/skills/plan-engine/references/ui-layout.md"
line = 67
claim = "The design file names the chosen picture and the constraints; line 73 says the inspector judges against it"

[[source]]
path = "claude/skills/plan-engine/references/ui-layout.md"
line = 79
claim = "Every surface gets about six content extremes, and a project with no capture config gets it from a row of the first UI milestone"

[[source]]
path = "claude/skills/implement-engine/references/visual.md"
line = 33
claim = "The cap is two fix rounds and three passes, counted from the reason text of task changes"

[[source]]
path = "claude/skills/implement-engine/references/visual.md"
line = 59
claim = "Capture wholeness, and at 181-190 the comparison with the previous round, are prose steps the orchestrator does by hand"

[[source]]
path = "claude/skills/implement-engine/references/visual.md"
line = 134
claim = "The read audit, voiding and relaunch rules (134-160) exist only to protect planted controls"

[[source]]
path = "claude/skills/implement-engine/references/visual.md"
line = 289
claim = "Any visual fix row forces a second full gate run before the commit"

[[source]]
path = "claude/skills/ui-capture/SKILL.md"
line = 72
claim = "QML geometry is a sentence of advice with no script behind it; the kinds at 62 are overflow, clipping, overlap and offscreen"

[[source]]
path = "claude/skills/ui-capture/scripts/geometry-probe.js"
line = 156
claim = "Box collection and rules live in one browser function; the overlap rule at 322 works on collected boxes"

[[source]]
path = "claude/skills/ui-capture/references/defects.md"
line = 7
claim = "The shared rubric carries the verdict rule that every observed defect is a fail"

[[source]]
path = "claude/skills/ui-capture/fixtures/web/panel.html"
line = 27
claim = "The harness already holds planted fixtures; this one is a 48 px band"

[[source]]
path = "claude/skills/review-lenses/lenses/ui-visual.md"
line = 32
claim = "/review reports every geometry.json entry as a defect"

[[source]]
path = "claude/agents/plan-worker-deep.md"
line = 105
claim = "A worker may not run the capture, except on a fix task the visual pass minted"

[[source]]
path = "tomlctl/src/tasks/schema.rs"
line = 371
claim = "A milestone stores ui_states, ui_controls, ui_describe and ui as flat keys"

[[source]]
path = "tomlctl/src/plan/check.rs"
line = 1437
claim = "States with no controls are an error-class finding"

[[source]]
path = "tomlctl/src/plan/next.rs"
line = 335
claim = "The visual step follows the gate and its success leads straight to commit at 339; fix rounds go before the gate at 274-279"

[[source]]
path = "tomlctl/src/plan/run_visual.rs"
line = 92
claim = "The only user-facing look record requires a backlog id and at least one accepted failing state"

[[source]]
path = "tomlctl/src/ui_capture.rs"
line = 11
claim = "tomlctl already reads .claude/ui-capture.toml for its paths, and ignores other keys"

[[source]]
path = "claude/skills/plan-engine/references/write-and-prove.md"
line = 114
claim = "A milestone may be deferred when its detail depends on what an earlier one produces"
```

# Why extending the present path does not hold

The present path has one unit, the capture state, and one question: does this state match the pick with no defect? Most of what the future state asks is about a surface: its must-haves, its parts, what it replaces, whether it is dull, whether it is the best shape for its job. Each claim below names the edit the present structure forces.

**1. The state-keyed Workflow will force surface judgements to be made by agents that cannot see the surface (S6, S20, S21).** `implement-visual.js:26` caps a group at four states, and `:193-200` fills groups in order. `ui-layout.md:79` asks for about six states per surface. I ran that grouping rule for one, two and three surfaces of six states each: every surface was split across two or three inspectors. The return schema (`:60-81`) has nowhere to put a surface-level word. Adding "dull" or "wrong part" to it means merging partial opinions in the orchestrator, which `visual.md:7` forbids to judge.
*Refuted if* one critic can be given every state of a surface under the present grouping, or real surfaces have at most three states.

**2. The mock is the contract in four places, so a must-have list added beside it would lose (S1, S5).** The design file is built from the picture (`ui-layout.md:67-73`), the inspector fails an arrangement that differs (`ui-inspector.md:54`), any defect is a fail (`:60`), and a pass requires no difference (`:62`). The shared rubric repeats the rule (`defects.md:7`, `ui-capture/SKILL.md:86`) and is preloaded into the inspector. "Three things block, the rest is optional" contradicts that text, so these are replacements, not additions.
*Refuted if* an inspector prompt can permit departures without editing those lines.

**3. The Workflow cannot run while planning, where S3 needs it.** Directions must arrive already critiqued, but a launch requires a fix round and the path of the chosen design (`implement-visual.js:140-146`), which exists only after the pick. Extending means a second critic path or dummy arguments.
*Refuted if* the plan-time critique can be the planner's own view, which would drop the independent critic from the first look.

**4. Directions in the real interface have nothing to capture them in a project's first UI plan (S3).** The capture config is a row of the first UI milestone (`ui-layout.md:79`), so it lands after the directions are shown. Today's options avoid this by being scratch HTML (`:25`), which is where the rough mocks come from.
*Refuted if* every target project already has a working capture command.

**5. Removing project-built controls (S17) removes a subsystem.** `plan/ui-controls-missing` is an error (`check.rs:1437`), so a milestone without controls cannot be approved. The read audit, voiding and relaunch rules (`visual.md:134-160`), the inspector's guard hook and the control disguising in `implement-visual.js:204-219` have no other purpose. Left in place, they are dead rules around the new critic.

**6. No step exists for the finished look (S3, S4, S19).** When the pass succeeds, `next.rs:335-339` goes to `commit`. The only user record, `visual_accept`, demands a backlog id and at least one failing state (`run_visual.rs:92`, `:113`), so it cannot record "I looked, land it" for a clean surface.
*Refuted if* the look may go unrecorded, in which case a new session would ask again.

**7. Gate-first order makes every critic fix buy a second full gate.** "The closing gate" (`visual.md:289-301`) exists only because the pass follows the gate. `next.rs:274-279` already puts fix rounds before the gate, so the order is half inverted today.
*Refuted if* captures often fail for reasons only the full gate catches, or gate fixes often change captures.

**8. New measurements put in `geometry.json` will break /review (S8, S9).** Its lens reports every entry there as a defect (`ui-visual.md:32`). An alignment entry that must never block would become a finding.
*Refuted if* the plan edits that lens in the same milestone, which is more than keeping the check working.

**9. Capture checking has no owner, and S8 to S11 would add to a prose list.** The orchestrator checks files and keys by hand (`visual.md:59-68`) and compares rounds with `cmp` and by reading entries (`:181-190`). Wrong size, logged errors, covering icons and carried verdicts would all join that list. For QML there is no script at all (`ui-capture/SKILL.md:72`).

# The drafted structure

## Records

One **surface** record nested under its milestone in the task store replaces `ui_states`, `ui_controls`, `ui_describe` and the `run_by = "look"` entries for new plans:

```toml
[[milestones.surface]]
id = "settings"
job = "change one setting and see it applied"
states = [{ name = "settings-01", shows = "no settings yet", size = "1280x800", theme = "light" }]
must_haves = [{ text = "the section list stays visible while the form scrolls", by = "user" }]
parts = [{ use = "pick one of a few", part = "SegmentedControl", how = "reused", why = "the document names it for this use" }]
direction = "design/ui-B/settings-split.png"
replaces = "design/ui-B/before/"
```

- `by` is `user` or `drafter`. Only `user` entries block. `how` is `reused`, `extended` or `new`.
- `direction` is a starting point. Nothing compares against it.
- A task row names the surface it works on with a spec key `surface`. The worker view prints the must-haves and parts from the record, so no row restates them.
- `ui` stays on the milestone. The old keys stay readable so running flows and committed stores load, and no verb writes them. `ui_describe` was added as a key omitted when empty; the surface can be added the same way.
- `plan emit surface-args` builds the critic's arguments, as `plan emit launch-args` does for workers. Today the orchestrator copies them by hand (`visual.md:70-88`).

One **look** record in the plan store replaces `visual_accept`: milestone, answer (`land` or `change`), what still blocked, the critic's word per surface, the builder's departures and any new pattern accepted. Old rows stay readable.

## Modules

| Module | Responsibility | Comes from |
|---|---|---|
| `design-language` skill, with a `/design` command | The design session and the document: character, tokens, which component serves which use, quotable rules, open direction, and front matter with the grade and the areas graded differently. The only writer of a grade, on the user's word | New. `ui-layout.md:19` mentions such a document but nothing says where it lives |
| `ui-capture` skill | The capture contract and the measuring. No opinions | Keeps the contract; loses controls and verdict rules |
| `ui-critic` agent and `ui-critique` Workflow | One critic per surface, seeing all its states. Used for directions and for builds | Replaces `ui-inspector` and `implement-visual` |
| plan-engine `ui-directions.md` | Which milestones are UI, the directions, must-haves and parts, and the first look | Replaces `ui-layout.md` |
| implement-engine `surface-loop.md` and `finished-look.md` | The loop before the gate; the one stop after it | Replaces `visual.md` |
| Judge set, under `ui-capture/fixtures` | Planted surfaces with expected answers, run when the critic or its Workflow changes | Extends the existing fixtures |

`.claude/ui-capture.toml` gains a `design` key naming the document. tomlctl's reader ignores keys it does not know (`ui_capture.rs:15-25`), and /review treats a file with no `command` as no capture, so a design session can write the file before any capture command exists.

## Measuring

- Split `geometry-probe.js` into a collector and rules. The web collector stays in the browser. A QML collector walks the item tree. Both write boxes; one set of rules decides overlap, clipping, overflow and alignment. The overlap rule already works on collected boxes (`:322`). Sticky bars are excluded in the rules, once.
- Terminal column alignment is a rule over the text grid.
- A `tomlctl` check over a capture directory owns what is prose today. It reports missing files, wrong size, logged errors and covered states as capture faults; hashes each state against the last round so an unchanged one keeps its verdict; and compares fixture shapes with the real data's where the project names a schema.
- Alignment evidence and capture faults go in a new file beside `geometry.json`, which keeps its shape and its four kinds. /review is untouched except that its `controls` key is empty in projects.

## The critic

It returns, per surface:

- `blocking`: each entry a measured break, a quoted document rule or a must-have not kept. The Workflow rejects any other kind, so this holds by schema rather than by instruction.
- `remarks`: capped, each naming a token or shared part. The builder may decline one with a reason.
- `character`: `has it`, `partly` or `dull`, with one sentence, and whether this is the best shape for the job.
- `parts`: forced, needlessly new, or used for the wrong job.
- `against_before`: better, same or worse, per state, when `replaces` is set.

The grade is an argument that selects what is asked: under a placeholder, whether the surface is clear and does its job; under a settled design, whether the rules hold. The `defects.md` class descriptions stay for /review. The verdict rules leave that file for the lens and the critic, since the two now differ.

## Flow

**Planning.** With no design document, run the design skill first. With no capture command, the first milestone sets it up and every UI milestone is deferred, which the engine already supports (`write-and-prove.md:114`); its directions run at elaboration. Directions are built by agents in throwaway worktrees on the project's own components, captured by its command, checked, critiqued once, and shown on one local page with the proposed must-haves and parts. That page also carries the UI or not-UI list, which is a separate stop today (`ui-layout.md:15`). A pick is not redrawn and asked again unless the user asks.

**Building.**

1. Before the first launch, on the clean tree, capture the states that already exist for each surface with `replaces`.
2. Exactly one row per surface is its builder: the row that assembles it, last among the surface's rows. It captures every state, runs the check and fixes what it shows before returning. This widens the exception at `plan-worker-deep.md:105`. Rows that only supply data or shared parts do not capture.
3. Critic round 1. Blocking entries and a `dull` go back to the builder in one fix row per surface; for `dull` the row asks for a bolder revision. Critic round 2 judges changed states only.
4. The full gate runs once. If a gate fix changed a capture, only that surface is judged again.
5. The finished look: one page per milestone, each surface beside what it replaces, with open blockers, the critic's word, departures and new patterns. The user lands it or asks for changes.
6. The commit carries any accepted pattern into the design document.

`plan next` gets the order `surface`, `gate`, `look`, `commit`.

# Suggested build order

1. Measuring and the capture check. It changes no store and helps the present pass at once.
2. The judge set and the critic with its Workflow, proved against the set.
3. The records, `plan next` and the two engine references, together: they fail apart.
4. The design skill, before the directions step that needs its document.

The present fixtures do not yet serve as the judge set. `web-07` plants a 48 px band (`panel.html:27`) where `defects.md:119` asks for a few pixels. All of them are one panel with no design document, so none can test dull, a wrong part or a quoted rule.

# Weak points of this draft

- **Worktrees for directions are the least proved part.** The repo provisions one shared base tree for gate reruns (`gate-fix.md`, step 1) and rules worktrees out for workers (`implement-engine/SKILL.md:105`). Dependency directories need linking, and a QML shell may not start twice. One trial per target project settles it. The fallback is one direction at a time in the base tree.
- **"Dull" may not be a stable judgement.** Run the critic several times over one surface before relying on it. It never blocks here, so a wrong word costs one revision.
- **S4 and S20 share two rounds.** A revision made bolder in round 2 can add a new break with no round left. The draft sends that to the finished look, as S4 says.
- **An editing engine edits itself** in build step 3; rule 9 of the implement engine covers it with a snapshot.

# Coverage

**Read in full:** `visual.md`, `implement-visual.js`, `ui-layout.md`, `ui-inspector.md`, `ui-capture/SKILL.md`, `defects.md`, `render.sh`, `geometry-probe.js`, `fixtures/capture.sh`, the `ui-capture` review check, the `ui-visual` lens, `tomlctl/src/ui_capture.rs`.

**Read in part:** both engine `SKILL.md` files, `write-and-prove.md`, `elaborate.md`, `open-and-challenge.md`, `gate-fix.md`, `plan-worker-deep.md`, `panel.html`, the `interaction` lens, and the UI parts of `next.rs`, `check.rs`, `run_visual.rs`, `emit.rs`, `view.rs` and both `schema.rs` files.

**Ran:** the fixture capture command. It exited with all 20 states written; of the five planted web states only `web-05` has geometry entries, and its one long label produced six. No test suite or build was run. No target project was read, so claims about QML and about real surface sizes rest on this repo alone.

**Ruled out:**

- *Extend in place*, adding must-haves to the design file and new fields to the state index. Claims 1, 2, 3 and 6 each need a replacement anyway, and the orchestrator would parse prose for the state, surface and baseline links.
- *Keep everything in `design/ui-<milestone>.md`, with no store change.* It would serve the worker and the critic. It fails at `plan next`, at the check that must-haves are confirmed, and at building Workflow arguments, none of which can read prose reliably.
- *Separate critics for planning and building.* Same question, same inputs, two prompts to keep in step.
- *A dedicated UI builder agent.* The worker procedure is a block shared by two agents; a third copy buys only the capture exception.
- *Moving /review onto the new critic.* Not wanted, and leaving `geometry.json` alone avoids needing it.
