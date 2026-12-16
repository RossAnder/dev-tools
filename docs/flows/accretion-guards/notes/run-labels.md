Verdict: Labels reach the user only in the Claude Code `/workflows` view and pi's status line, `/workflows` list and relays (pi/extensions/claude-compat/workflow.ts:36,90-104); glimpse's agent records never read a label or description (tomlctl/src/agents/correlate.rs:412-440). The scripts' args carry ids only, with no task title, no milestone title (milestones have none) and no cell lens or slice; only plan-investigate holds a subject, the lens question (claude/workflows/plan-investigate.js:57-60). No length limit is documented anywhere; the binding limits are format ones: `meta` must be a pure literal, phase titles must match `meta.phases` exactly, the name must match the file name under pi, and the harness tests key canned returns on label prefixes.

```toml sources
read_at = "76465e0182cb1294b5fc4b540be6ea4a6997d39a"
dirty = ["docs/flows/accretion-guards/brief.md"]

[[source]]
path = "docs/flows/accretion-guards/brief.md"
line = 96
claim = "S15 asks for labels naming the stage, and the task title or the lens or cell subject"

[[source]]
path = "pi/extensions/claude-compat/workflow.ts"
line = 36
claim = "pi status line shows `<tool-arg name> [<current phase()>]: N running, M launched`"

[[source]]
path = "pi/extensions/claude-compat/workflow.ts"
line = 90
claim = "pi uses opts.label (fallback agent type) in the live list, log.txt and relayed messages as `<agentType> (<label>)`; opts.phase is ignored"

[[source]]
path = "pi/extensions/claude-compat/workflow.ts"
line = 186
claim = "pi `/workflows` lists `agent-n  <label> ↳ <latest tool call>` per running agent"

[[source]]
path = "pi/extensions/claude-compat/workflow-host.ts"
line = 15
claim = "pi finds a Workflow by file name matching ^[a-z0-9][a-z0-9-]*$ and strips meta without reading name, description or phases"

[[source]]
path = "pi/extensions/claude-compat/agent-tool.ts"
line = 129
claim = "pi Agent description appears in the task label, the `/agents` list and the notification summary; schema text says 3-5 words"

[[source]]
path = "tomlctl/src/agents/correlate.rs"
line = 412
claim = "agent records read only taskKind, name and teamName from .meta.json, never description or label"

[[source]]
path = "tomlctl/src/agents/correlate.rs"
line = 254
claim = "a record links to a flow and tasks by prompt patterns (tasks show, plan view, ledger line), not by label"

[[source]]
path = "glimpse/src/view/details.rs"
line = 704
claim = "glimpse shows agent_type and teammate name for an agent; activity title is agent_type and id (view/activity.rs:47)"

[[source]]
path = "claude/workflows/implement-milestone.js"
line = 342
claim = "label `task <id> (<executor>)`; args tasks carry id, executor, needs, after, files, builds only"

[[source]]
path = "claude/skills/tomlctl/references/plan-engine.md"
line = 163
claim = "plan emit launch-args emits tasks[] of id, executor, needs, after, files, builds; args_sha256 hashes args"

[[source]]
path = "claude/workflows/plan-investigate.js"
line = 123
claim = "label `lens <id>`; lens.question is on hand, validated one non-empty line, no length bound"

[[source]]
path = "claude/workflows/plan-prove.js"
line = 134
claim = "label `milestone <id>`; args milestones carry id and task ids only"

[[source]]
path = "claude/workflows/implement-visual.js"
line = 308
claim = "label `inspect <n> x<count>`; state names and optional describe lines are on hand"

[[source]]
path = "claude/workflows/review-pipeline.js"
line = 353
claim = "label `cell <id> <agentType>`; args cells carry only id and agentType"

[[source]]
path = "claude/workflows/plan-review.js"
line = 117
claim = "lead compose return schema CELL_LIST allows only id and agentType per cell, additionalProperties false"

[[source]]
path = "claude/workflows/plan-review.js"
line = 207
claim = "lead label `lead <phase>[ wave <n>]`; reverify, surveyor and baselines labels at 237, 243, 270, 308"

[[source]]
path = "claude/skills/flow-contract-task-store/SKILL.md"
line = 86
claim = "a milestone has id and rationale (its goal) but no title"

[[source]]
path = "claude/skills/tomlctl/references/review.md"
line = 203
claim = "review add --ndjson prints cells as {id, agent, concerns, pass, facets}; a cell row holds slice and 1-3 concerns"

[[source]]
path = "claude/workflows/tests/harness.test.mjs"
line = 105
claim = "test responders key on labels: `cell <id>` split at space index 1, `lead compose|settle|audit`, and verify/panel/check/reproduce prefixes (99-188, 278-280)"

[[source]]
path = "tomlctl/src/cli/dispatch/tests/lint.rs"
line = 1066
claim = "dispatch gate requires a literal meta with a top-level name no command holds, no spread, no ${"

[[source]]
url = "https://code.claude.com/docs/en/workflows"
claim = "progress view shows each phase with agent counts and drills into agents; approval prompt shows planned phases; Desktop card shows name and phases; meta must be a pure literal; phase titles must match meta.phases; a saved workflow runs as /<meta.name>; a stalled agent's name gains `(retry 1)`; no label length limit stated (fetched 2026-12-17)"

[[source]]
url = "https://github.com/asgeirtj/system_prompts_leaks/blob/main/Anthropic/claude-code/skills/workflow-authoring/SKILL.md"
claim = "secondary: description is one line shown in the permission dialog, whenToUse in the workflow list, opts.label overrides the display label, opts.phase assigns a progress group, a nested workflow() shows under a `▸ name` group (fetched 2026-12-17)"

[[source]]
url = "https://blog.thepete.net/claude-code-tools/"
claim = "secondary: Agent tool description is 'A short (3-5 word) description of the task'"
```

## Answer

- **Claude Code.** `meta.name` is the `/<name>` command and the `Workflow({name})` key, and it appears in the approval card. `description` is the one line in the permission dialog, and `whenToUse` shows in the workflow list. `meta.phases` titles appear in the approval prompt and as progress groups. The `label` is the agent's row inside a phase in `/workflows`, gaining `(retry n)` on a stall, and drilling in shows the prompt. A nested `workflow('review-pipeline')` shows as `▸ review-pipeline`. An Agent `description` is a 3-5 word task label.
- **pi.** It ignores `meta` entirely: the name is the file name, the status line shows the latest `phase()` title, and `opts.phase` is dropped. The label appears in `/workflows`, `log.txt` and relayed messages as `<agentType> (<label>)`. An Agent description appears in `/agents` and in the notification.
- **glimpse.** No label or description reaches it. Records carry `agent_type`, teammate `name` and the task ids parsed from the prompt, and task titles come from `tasks.toml`.
- **What each site holds.** implement-milestone has the slug, milestone id, task id, executor and files, but no title. plan-prove has the slug, milestone id and task ids. plan-investigate has the slug, lens id and question. implement-visual has the slug, milestone, round, state names and `describe`. review-pipeline has the run, wave, cell id and agentType, plus flow, milestone, round and the unit `task` ref (a slugged title) in reproduce mode. plan-review has the slug, run, phase name, wave and finding ids.
- **Getting titles in.** A task title needs `plan emit launch-args` to add `title`, which changes `args_sha256`. That is harmless, since implement launches never resume. A milestone has no title, only `rationale` (median about 186 characters), so "milestone title" means its id or a new field. Cell lens and slice live in the store: a label needs `concerns` and a slice summary added to the cell args, to the review-engine launch shape and to plan-review's `CELL_LIST` schema, which is `additionalProperties: false`.
- **Limits.** No documented length cap applies to name, phase title, label or description. Measured task titles have a median of about 61 characters, p90 about 133 and a maximum of about 172, so a label holding a whole title will be long. Lens questions run to 300 or more characters. The binding limits are format ones. `meta` must be a pure literal with no interpolation (lint.rs). A `phase()` title must match `meta.phases` exactly, or it opens its own group. The name must equal the file name and match `[a-z0-9-]` for pi. The harness tests' label-prefix keys must keep working or be edited too.

## Findings

- **Library/API or file**: pi/extensions/claude-compat/workflow.ts:36,90-104,186 and workflow-host.ts:15
- **Source**: file read
- **Evidence-grade**: high
- **Finding**: Under pi, a Workflow's labels show in the status line, `/workflows` and relays, and `meta` is never read.
- **Details**: `updateStatus` prints `${r.name} [${r.phase}]`, where `name` is the tool argument and `phase` is the latest `phase()` call. `agent()` uses `opts.label ?? def.name` for the live map, the log and `relayMessage`. `opts.phase` is accepted (AgentOpts) and never used, so the parallel phases plan-review sets per agent show only as the global phase.
- **Counter**: A pi extension other than claude-compat reading `meta.phases` would refute this; none was found in pi/extensions.
- **Impact on plan / report**: A label change is visible in pi without touching it. A phase meant to show per agent needs a `phase()` call, or a pi change.

- **Library/API or file**: tomlctl/src/agents/correlate.rs:412-440 (`meta_with`), glimpse/src/view/details.rs:704-707
- **Source**: file read; fixtures tomlctl/tests/agents_record.rs:90 show `.meta.json` carries `description`
- **Evidence-grade**: high
- **Finding**: glimpse cannot show a Workflow label or an Agent description today: the recorder drops the `description` the meta file carries.
- **Details**: `meta_with` reads only `taskKind`, `name` and `teamName`, and `AgentRecord` (schema.rs:49-73) has no label field. Records link to a flow only through prompt lines (`tasks show … --slug`, `plan view … --task`, `ledger:`), so relabelling cannot break correlation. Whether a Workflow agent's `.meta.json` carries its label as `description` was not observed: this machine holds no Claude Code transcripts.
- **Counter**: A live Workflow agent's `.meta.json` with no `description` key would mean surfacing a label needs a different source; check one under `subagents/workflows/<run>/`.
- **Impact on plan / report**: Showing labels in glimpse is a tomlctl schema and recorder change plus a glimpse reinstall. Satisfying S15 does not need it.

- **Library/API or file**: claude/workflows/implement-milestone.js:342, plan-prove.js:134, review-pipeline.js:353, claude/skills/tomlctl/references/plan-engine.md:163
- **Source**: file read
- **Evidence-grade**: high
- **Finding**: No subject text reaches four of the six scripts. A titled label needs args changes, needs-plan.
- **Details**: `launch-args` emits `tasks[]` without `title`, and plan-prove's `milestones` carry `{id, tasks}`. Review cells carry `{id, agentType}` at three places that must move together: the review-engine stage-4 args shape (review-engine/SKILL.md:148-162), plan-review's lead `CELL_LIST` schema (plan-review.js:117-120) and review-pipeline's cell use. Milestones have no title field (flow-contract-task-store/SKILL.md:86). The plan-engine prompts hand-write plan-prove args as `{id, tasks}` (cold-read.md:27, elaborate.md:290).
- **Counter**: A title already in args under another key would make this unnecessary. The arg sweep (`a\.\w+` per script) found none.
- **Impact on plan / report**: The label work needs one milestone spanning tomlctl emit, the engine skill text, the scripts and the harness tests.

- **Library/API or file**: claude/workflows/tests/harness.test.mjs:99-188,223,278-307
- **Source**: file read
- **Evidence-grade**: high
- **Finding**: The harness tests dispatch canned returns by label, so a relabel breaks them unless both move together.
- **Details**: `reviewResponder` takes the cell id from `opts.label.split(' ')[1]`. Other tests match `lead compose`, `lead settle` and `lead audit` exactly, and assert `verify C1 minor x2`, `check batch 1 x1`, `panel F2` and `reproduce fix-a`.
- **Counter**: Moving the responders to key on prompt lines (`cell:`, `findings:`) instead would remove the coupling.
- **Impact on plan / report**: Add the test file to the label task's files, or key the tests on prompt lines first.

- **Library/API or file**: https://code.claude.com/docs/en/workflows (fetched 2026-12-17); tomlctl/src/cli/dispatch/tests/lint.rs:1066-1084
- **Source**: official doc; file read
- **Evidence-grade**: high for the format rules, medium for "no length limit", which rests on silence in the docs
- **Finding**: Claude Code shows phases and agent labels in `/workflows`. No length limit is published, and the constraints are format ones.
- **Details**: `meta` is a pure literal and `phases[].title` must equal the `phase()` argument. A saved workflow runs as `/<meta.name>`, and the permission rule `Workflow(<name>)` keys on it. Renaming `meta.name` therefore renames every `Workflow({name})` call in the engines and every `plan run start --workflow` record, and under pi it needs the file renamed too. Relaunch replay keys on the agent's prompt, so labels built from args do not disturb plan-investigate's or plan-prove's `resumeFromRunId`.
- **Counter**: A Claude Code release that truncates labels in the progress view would add a practical width limit. Settle it by watching one run with a long label.
- **Impact on plan / report**: Keep the names, and put the plain words in the phase titles, `detail` and labels. Keep labels short, for example `task 12: Emit the plan store…`, and do not paste full lens questions.

Coverage: read in full claude/workflows/{implement-milestone,plan-investigate,plan-prove}.js and pi/extensions/claude-compat/{workflow,workflow-host}.ts. Read the label and args sections of implement-visual.js, review-pipeline.js and plan-review.js, plus correlate.rs (dispatch and meta), record.rs (Event), harness.test.mjs:1-120, lint.rs:1063-1105, the launch-args reference and the review-engine stage 4. Checks run: an args-key sweep per script, a label grep across claude/workflows, and title and rationale length measurements over every flow in .claude/flows (`tomlctl tasks list` and `items list`). Ruled out: glimpse reading the label (it never does), an Agent dispatch inside the scripts (none; the one engine Agent dispatch is `structure challenge`, open-and-challenge.md:217, plus the agent-waves fallback's `<short label>`), and a task title already in args (absent). Outside this lens: pi drops `opts.phase`.
Searched: WebSearch for "Claude Code Workflow tool saved workflow script meta phases agent label" and "Claude Code Agent tool description 3-5 word". Fetched code.claude.com/docs/en/workflows and the leaked workflow-authoring SKILL.md (secondary), both on 2026-12-17; the newest source seen was the docs page, citing v2.1.319. Context7 was not tried, since Claude Code's Workflow tool is a hosted platform feature and the official docs page answered. Dead end: no local Claude Code transcripts exist to observe `.meta.json` for Workflow agents.
