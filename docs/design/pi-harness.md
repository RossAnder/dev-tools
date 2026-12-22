# Running the `claude/` harness under pi

Goal: make pi load `claude/` itself, with the Claude Code tool names, agents and Workflow
scripts supplied by one pi package (`pi/`), so `claude/` needs at most minimal edits.

## Inventory

| `claude/` piece | Count | pi equivalent | Adaptation |
|---|---|---|---|
| `skills/` | 18 | Agent Skills spec, native | none |
| `commands/*.md` | 10 | prompt templates (same `description`, `argument-hint`, `$ARGUMENTS`) | none, loaded as prompts |
| `CLAUDE.md` | — | loaded by pi as a context file | none |
| `agents/*.md` | 19 | none built in; `examples/extensions/subagent` spawns `pi --mode json` | agent runner reading `claude/agents/` |
| `workflows/*.js` | 6 | none | `Workflow` tool hosting the scripts |
| Claude tool names in prose (`AskUserQuestion`, `Skill(`, `SendMessage`, `ToolSearch`, `WebSearch`, `WebFetch`) | ~40 files | — | tools registered under the Claude names |
| Context7, Playwright | — | native MCP (`mcp.json`) | config, plus tool-name mapping for agents |
| WebSearch / WebFetch | — | none in pi | extension tools |
| arXiv / OpenAlex / Semantic Scholar | — | plain HTTP per `research-methods/references/scholarly-sources.md` | covered by WebFetch |
| `plugins/question-guard` | — | `tool_call` event hook | port the rules |

## Layout

```
pi/
  package.json      pi manifest: skills ../claude/skills, prompts ../claude/commands/*.md,
                    extensions ./extensions/claude-compat
  models.json       opus|sonnet|haiku → provider/model; effort → thinking level
  mcp.json          context7, playwright; linked to ~/.pi/agent/mcp.json
  extensions/claude-compat/
    index.ts        registers everything below
    web.ts          WebSearch, WebFetch
    agents.ts       claude/agents/*.md loader and frontmatter mapping
    runner.ts       pi --mode json subprocess runner (from the subagent example)
    workflow.ts     Workflow tool; workflow-host.ts runs claude/workflows/*.js in node:vm
    structured.ts   StructuredOutput tool and return validation
    background-bash.ts, tasks.ts   bash run_in_background, TaskStop
    tools/          Agent, Skill, AskUserQuestion, SendMessage, ToolSearch
    hooks/          question-guard
```

Install with `pi install ~/Dev/dev-tools/pi`, which replaces listing skills one by one in
`~/.pi/agent/settings.json`. The package points into `claude/`, so edits there are live
after `/reload`.

## Hard parts

### Agents

Each dispatch is `pi --mode json --no-session --tools … --model … --thinking …
--append-system-prompt <body>`. Frontmatter mapping:

- `tools:` Claude names → pi names (`Read`→`read`, `Grep`→`grep`, `Glob`→`find`,
  `mcp__plugin_context7_context7__*` and `mcp__claude_ai_Context7__*` → `mcp__context7__*`);
  unmapped names are dropped.
- `model:` / `effort:` resolve through `pi/models.toml`, so tuning stays in agent
  frontmatter only, as `CLAUDE.md` requires.
- `omitClaudeMd` → a subprocess flag that skips context files.

Dispatches are one-shot by construction, so the `name:` teammate trap does not exist;
`SendMessage` is a no-op tool that returns a short notice.

### Workflows

The scripts import nothing and use only `args`, `meta`, `agent()`, `parallel()`,
`pipeline()`, `log()`, `fail()`, `phase()` and `workflow()`. A `Workflow({name, args})`
tool strips `export const meta`, runs the body in `node:vm` with those globals, and:

- `agent(prompt, {agentType, schema, label, phase})` calls the runner and validates the
  return against `schema` (see pi's `structured-output` example);
- `parallel` / `pipeline` get a concurrency cap;
- runs in the background and posts its result with `pi.sendMessage`, matching the engines'
  "launch, end the turn, resume on the notification" contract;
- has no journal or resume, which the engines already forbid (`never resumeFromRunId`);
- shows a run under the first phase title its script announced, and under its file name until
  then or when it announces none: in the status line and the `/workflows` list, each with the
  latest phase title after it when that differs, in the task label and in the completion
  notice's summary. The file name and run id stay the run's keys.

`claude/workflows/tests` can exercise the host.

### Research

- Context7: remote MCP `https://mcp.context7.com/mcp` with `CONTEXT7_API_KEY`.
- WebSearch: Brave, Tavily or Exa when a key is set, DuckDuckGo HTML otherwise.
- WebFetch: `fetch` + HTML→markdown, size-capped and paginated; JSON and XML pass through,
  so the OpenAlex, arXiv and Semantic Scholar steps of `research-methods` work unchanged.
- Playwright MCP for `ui-capture` and `verification`.

## Smaller items

- `Skill(name)` reads and returns that skill's `SKILL.md`.
- `AskUserQuestion` → `ctx.ui` select / questionnaire; question-guard's rules as a
  `tool_call` hook.
- The translation section of `~/.pi/agent/AGENTS.md` shrinks once the Claude-named tools
  exist.
- `CLAUDE_CONFIG_DIR` references (8 files) are about `link-claude.sh` deployment and can
  stay; pi needs only `pi install`.

## Order

Status: 1-5 done and verified end to end. Step 5 was smoke-tested with a throwaway script
(two schema-returning agents, a missing agent type, the transcript audit); no engine has yet
run a real milestone, review or investigation under pi.

- The step 4 runner sets `$PI_CLAUDE_COMPAT_MAILBOX` per agent and relays new lines to the
  parent as they arrive, which the plan workers' QUESTION/REQUEST messages need.
- `agent(prompt, {schema})` gives the subprocess a `StructuredOutput` tool built from the
  schema; the host validates the return again and yields `null` for one that fails.
- Each Workflow agent writes `agent-<n>.jsonl` in the run's `Transcript dir:`, in the shape
  `tomlctl agents audit` reads.
- `bash` is overridden to add `run_in_background`, for `gate.md`'s `tomlctl gate run-list`,
  and exports `CLAUDE_CODE_SESSION_ID`. `TaskStop` stops any background task.
- A run dies with its session, unlike Claude Code's, so `reentry.md`'s "a Workflow outlives
  the conversation" case cannot arise; an open run from another pi session is dead.

1. Package: skills and commands, config only.
2. MCP config, WebSearch and WebFetch.
3. Claude-named tools (`Skill`, `AskUserQuestion`, `SendMessage`, `ToolSearch`) and the
   question-guard hook.
4. Agent runner and an `Agent` tool; validate with `research-*` and `implement-*`.
5. Workflow tool; unlocks `/implement`, `/review` and `/plan`'s investigation step.

Open question: whether parallel pi subprocesses contend on cargo's build lock as Claude's
agents do. The **Build discipline** rules in `CLAUDE.md` should apply per agent unchanged.
