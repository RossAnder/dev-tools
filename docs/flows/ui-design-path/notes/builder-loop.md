Verdict: Let the builder call the critic itself, as a `context: fork` skill that a Workflow agent waits for; the script cannot continue an agent (`claude/workflows/implement-milestone.js:380`), and workers are barred from capturing today (`claude/agents/plan-worker-deep.md:105`). One live probe is needed first.

```toml sources
read_at = "0f5da302a2a4502c2d8dc624ae134dfcbf22b042"
dirty = ["docs/flows/ui-design-path/brief.md"]

[[source]]
path = "claude/workflows/implement-milestone.js"
line = 380
claim = "One agent() call per task, given a text prompt; its return ends that worker"

[[source]]
path = "claude/workflows/implement-milestone.js"
line = 57
claim = "The worker's return schema refuses extra keys"

[[source]]
path = "claude/agents/plan-worker-deep.md"
line = 4
claim = "The worker's tools include Skill, Read, Bash and SendMessage, and not Agent"

[[source]]
path = "claude/agents/plan-worker-deep.md"
line = 105
claim = "Only a fix task minted by the visual pass may run a capture"

[[source]]
path = "claude/agents/plan-worker-deep.md"
line = 202
claim = "Writes outside the task's files are barred, a visual fix task's capture directory excepted"

[[source]]
path = "claude/agents/plan-worker-deep.md"
line = 66
claim = "A worker already waits on a store record in bounded Bash calls, keeping its context"

[[source]]
path = "claude/agents/plan-worker-lite.md"
claim = "Carries the same shared procedure and tool list as the deep worker"

[[source]]
path = "claude/skills/implement-engine/SKILL.md"
line = 29
claim = "Workers run only through the Workflow and are never resumed from a run id"

[[source]]
path = "claude/skills/implement-engine/references/visual.md"
line = 3
claim = "The visual pass runs after the gate and before the commit"

[[source]]
path = "claude/skills/implement-engine/references/visual.md"
line = 281
claim = "Each visual fix round relaunches the milestone Workflow, then captures again"

[[source]]
path = "claude/skills/ui-capture/SKILL.md"
line = 38
claim = "Capture commands should tolerate concurrent runs into separate directories"

[[source]]
path = "docs/flows/ui-design-path/brief.md"
claim = "The success criteria and post-mortem counts the loop must answer to"

[[source]]
path = ".implement-runs/postmortem-2026-12/02-ui.md"
line = 171
claim = "Machine-local: 10 to 25 minutes per post-gate round; 95 to 250 seconds per inspector"

[[source]]
path = ".implement-runs/ui-path-trial-2026-12/learnings.md"
line = 240
claim = "Machine-local: two critic calls took about 161,000 tokens and 3 min 20 s"

[[source]]
url = "https://code.claude.com/docs/en/skills.md"
claim = "A Workflow agent that invokes a forked skill waits for and receives its result, from v2.1.295"

[[source]]
url = "https://code.claude.com/docs/en/sub-agents.md"
claim = "Nesting to three layers by default, resuming through SendMessage, and the tools subagents lose"

[[source]]
url = "https://code.claude.com/docs/en/workflows.md"
claim = "agent() returns once; a stalled agent restarts from its prompt and keeps its edited files"

[[source]]
url = "https://code.claude.com/docs/en/prompt-caching.md"
claim = "A subagent's cache lasts five minutes by default"

[[source]]
url = "https://code.claude.com/docs/en/tools-reference.md"
claim = "Read returns an image file as visual content"
```

## Answer

The builder edits, captures its states, reads them, invokes the critic skill, revises, and repeats once. Then it runs its task check and returns.

| Critic placed | Builder's context | Cost and wall time per round |
|---|---|---|
| Called by the worker (recommended) | Kept | One critic, about 2 to 4 min; the worker holds its files and slot meanwhile |
| Stage in the Workflow script | Lost at each return; a new builder reads the diff and critic note | The same critic plus a cold builder: median 62 s and about 107k tokens of context before its first edit |
| After the gate (today) | Lost, and the orchestrator mints rows | 10 to 25 min measured, then one more full gate |

- **Lost with the context:** what was tried and rejected, why each part was chosen, and the screens seen. A cold builder tends to patch the listed remark, where S20 asks for a bolder revision (inferred).
- **Images:** `agent()` takes text only. Pass capture paths; builder and critic open them with Read.
- **Keep on disk:** captures and critic notes per round, so a restarted worker resumes at the right round.
- **Keep after the gate:** one capture of the finished tree and no critic, except for states whose capture changed.
- **Fallback if the probe fails:** the script starts a critic beside the builder, and the two wait on each other's files.

## Findings

- **Library/API or file**: Claude Code 2.1.357 (installed), skills with `context: fork`
- **Source**: https://code.claude.com/docs/en/skills.md, "Run skills in a subagent", fetched 2026-12-23
- **Evidence-grade**: high for the documented behaviour, medium for this harness, where it has not been run
- **Finding**: A plan worker can get a fresh critic's verdict in the middle of its task by invoking a forked skill.
- **Details**: The page says an agent in a dynamic workflow "waits for and receives the result, even when the skill doesn't set `background: false`", from v2.1.295. The skill's `agent` field names the critic's agent type, and the critic does not see the builder's conversation. Workers already hold `Skill` (`plan-worker-deep.md:4`), so they need no `Agent` tool.
- **Counter**: The page does not cover a worker with an explicit `tools` list and a return schema. Settle it by launching a throwaway Workflow from an interactive session, whose worker invokes a forked skill that reads one PNG, then edits a file after the verdict arrives. `claude -p` is not a fair test, because its waiting rules differ.
- **Impact on plan / report**: Make the probe a premise of the milestone that builds the loop, ahead of the worker edits.

- **Library/API or file**: `claude/workflows/implement-milestone.js:380`, `start`; the Workflow script API
- **Source**: The `workflow-authoring` reference, and https://code.claude.com/docs/en/workflows.md, fetched 2026-12-23
- **Evidence-grade**: high
- **Finding**: A script cannot continue an earlier agent or attach an image, so a critic stage in the script always means a new builder for the revision.
- **Details**: The documented options are `label`, `phase`, `schema`, `model`, `effort`, `isolation`, `agentType` and `stallMs`; none names an earlier agent, and the prompt is a string. `resumeFromRunId` replays saved results rather than continuing a conversation, and the engine forbids it (`SKILL.md:29`). `workflow()` nests one script inside another, not agents.
- **Counter**: An undocumented option would change this. The search of the installed build was not usable, because the path resolved to a small launcher script.
- **Impact on plan / report**: Rules out a script-level loop wherever the same context is required.

- **Library/API or file**: Claude Code 2.1.357, nested subagents through the `Agent` tool
- **Source**: https://code.claude.com/docs/en/sub-agents.md, "Let subagents spawn their own subagents", fetched 2026-12-23; local agent metadata
- **Evidence-grade**: medium
- **Finding**: Listing `Agent` in the worker's tools is a second route to a nested critic, but a weaker one than the forked skill.
- **Details**: Subagents may nest three layers deep by default. A sampled Workflow agent's metadata records `spawnDepth: 1`, which leaves room for a critic. The docs promise the wait for a forked skill in a Workflow but not for an `Agent` call there, and a type list inside `Agent(...)` is ignored in a subagent definition, so the worker could spawn any type.
- **Counter**: The same probe could show that an `Agent` call also returns its result mid-task. A search of 593 local Workflow agent transcripts matched no `Agent` call, so there is no local evidence either way.
- **Impact on plan / report**: Prefer the skill, which also fixes the critic's instructions and agent type in one place.

- **Library/API or file**: `claude/agents/plan-worker-deep.md:105` and `:202`; `claude/workflows/implement-milestone.js:57`, `RETURN_SCHEMA`
- **Source**: Those lines, and `claude/agents/plan-worker-lite.md`, which carries the same shared block
- **Evidence-grade**: high
- **Finding**: needs-plan: three contracts block the loop today, and they must change together.
- **Details**: Workers may capture only for a fix task the visual pass minted, and may write only that task's capture directory. The return schema has `additionalProperties: false`, so rounds used, blockers left and departures need new keys there or a place in the run note. After round two with a blocker left, the worker needs a defined return, so the finished look can show it (S4).
- **Counter**: Blockers could travel in the run note alone, which would leave the schema untouched.
- **Instances**: `plan-worker-deep.md` and `plan-worker-lite.md` (shared procedure and forbidden-operations blocks), `implement-milestone.js`, `references/visual.md`, `references/drain.md`, `references/gate.md`; incomplete (≥6), since the `plan-records` lens owns the full list
- **Impact on plan / report**: Edited agent bodies take effect only in a new session (`SKILL.md:35`), so the loop cannot be used in the session that builds it.

- **Library/API or file**: `claude/skills/implement-engine/references/visual.md:281`; cost of each placement
- **Source**: `.implement-runs/postmortem-2026-12/02-ui.md:171`, `.implement-runs/ui-path-trial-2026-12/learnings.md:240`, and a read-only script over local plan-worker transcripts of this repository, run 2026-12-23
- **Evidence-grade**: medium
- **Finding**: Moving the critic inside the worker removes the minting, the relaunch and the cold start; the critic's own cost stays about the same.
- **Details**: Past inspectors took 95 to 250 s each, and the trial's two critic calls took 3 min 20 s together. Over 155 deep-worker transcripts, the first edit came after a median 62 s (90th percentile 207 s) with about 107k tokens in context. That is context size, not billed cost, and those tasks were mostly not UI work. A wait under five minutes keeps the builder's prompt cache warm.
- **Counter**: One timed surface on the new path would replace these borrowed figures. The trial page was a single, known-weak page.
- **Impact on plan / report**: Expect the saving per revision round, not in the critic. Give a surface one owner, since a waiting builder blocks every task that shares its files.

- **Library/API or file**: `claude/agents/plan-worker-deep.md:36`; restart and independence of the loop
- **Source**: https://code.claude.com/docs/en/workflows.md, "When an agent stalls and restarts", fetched 2026-12-23; `plan-worker-deep.md:36`
- **Evidence-grade**: high for restarts, medium for the independence measures
- **Finding**: The loop needs its state on disk and a critic the builder cannot steer.
- **Details**: A stalled agent starts over from its prompt while its edits stay, so the round number has to come from the critic notes already written. The builder should pass only the slug, surface, round and capture directory; the critic reads the brief and design document itself and writes its own note, which the orchestrator reads. Reusing a verdict for a byte-identical capture in round two serves S10.
- **Counter**: Text rules do not enforce the two-round cap. Counting critic notes at the drain would detect a breach, and only a tool-side check would prevent one.
- **Impact on plan / report**: Fix the critic's arguments and note path in the contract. Check whether `tomlctl agents audit` sees a nested critic's transcript, which was not established here.

- **Library/API or file**: `claude/agents/plan-worker-deep.md:107`; shared working tree
- **Source**: `plan-worker-deep.md:107`, `claude/skills/ui-capture/SKILL.md:38`
- **Evidence-grade**: medium
- **Finding**: A capture before the gate can include a sibling task's half-finished edit, so one capture after the gate is still needed.
- **Details**: Workers share one tree, and a sibling's change to a token or shared part can break or alter another surface's capture. Comparing the post-gate capture with the judged one shows which states moved, and only those need a critic again. Making UI rows depend on the rows that change shared parts lowers the risk.
- **Counter**: A milestone whose surfaces share no files or tokens would not see this.
- **Impact on plan / report**: The post-gate step shrinks to a capture, a comparison and the finished look.

- **Library/API or file**: `claude/agents/plan-worker-deep.md:66`; a paired critic as the fallback
- **Source**: `plan-worker-deep.md:66`, and the script API's concurrent `agent()` calls
- **Evidence-grade**: medium
- **Finding**: If the forked skill does not return mid-task, both agents can stay alive and exchange files.
- **Details**: The script starts builder and critic together. The builder writes a ready file after capturing and waits in bounded Bash calls, as workers already do for a user's answer; the critic judges and writes its note. This needs no nesting, but the critic polls through the whole build, takes a Workflow slot, and remembers round one.
- **Counter**: It is untested here, and a builder that fails before its first capture must also release the critic.
- **Impact on plan / report**: Record it as the fallback decision and do not build both.

Coverage: read in full `implement-milestone.js`, `implement-visual.js`, `plan-worker-deep.md`, `ui-inspector.md`, the engine's `SKILL.md`, `drain.md`, `gate.md` and `visual.md`, the `ui-capture` skill, the brief and the `workflow-authoring` reference; read in part `run-milestone.md` (from line 150), the two machine-local evidence files and the documentation pages. `plan-worker-lite.md` was checked for its tool list and that its two shared blocks match. Checks run: transcript timing, a search for nested calls, and one agent metadata file. No live probe was run. Ruled out: the worker asking the orchestrator to dispatch the critic, since an open question picker blocks the orchestrator's turns; and resuming a finished Workflow worker through `SendMessage`, which the docs describe for subagents generally and not for Workflow agents.
Searched: Context7 `/websites/code_claude` (nested subagents; resuming and Workflow limits); code.claude.com pages `sub-agents`, `workflows`, `skills`, `prompt-caching`, `tools-reference` and `changelog`, all fetched 2026-12-23. The pages carry no date of their own. Dead end: searching the installed program for the depth and option names.
