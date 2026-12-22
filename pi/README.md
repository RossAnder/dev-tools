# pi package: claude/ harness under pi

Loads `../claude/skills` as skills and `../claude/commands/*.md` as prompt templates, and
adds the `claude-compat` extension: the Claude Code tools `WebSearch`, `WebFetch`, `Skill`,
`AskUserQuestion`, `SendMessage` and `ToolSearch` with Claude Code's argument shapes, the
question-guard rules, the `Agent` tool and `/agents` command, the `Workflow` tool and `/workflows` command, `bash` with
`run_in_background`, `TaskStop`, and the MCP servers in `mcp.json` (Context7; Playwright, disabled). Plan and status: `docs/design/pi-harness.md`.

```bash
pi install ~/Dev/dev-tools/pi     # once; edits under claude/ are live after /reload
```

- `WebSearch` uses Brave, Tavily or Exa when `BRAVE_API_KEY`, `TAVILY_API_KEY` or
  `EXA_API_KEY` is set, and keyless DuckDuckGo HTML otherwise, which can hit a bot check.
- `WebFetch` converts HTML to markdown, passes JSON, XML and text through, and paginates
  with `offset`. It does not run a model over the page the way Claude Code's does.
- An MCP server whose `${VAR}` is unset is skipped with a warning. A same-named server in
  `~/.pi/agent/mcp.json` or `.pi/mcp.json` overrides this file's.
- `Skill` returns the named skill's `SKILL.md` body with its base directory.
- `AskUserQuestion` runs each question as a pi select dialog, with an Other entry that opens a
  text input, and a toggle list for `multiSelect`. With no UI attached it errors.
- question-guard imports `breaches()` from `claude/plugins/question-guard/hooks/register.ts`,
  so its rules have one source; refusals are counted in `~/.pi/agent/question-guard.json`.
- `ToolSearch` takes `select:<names>` (Claude Code names mapped through `names.ts`) or
  keywords, and declares the matches for the next call.
- `SendMessage` appends to `$PI_CLAUDE_COMPAT_MAILBOX` when the agent runner sets it, and
  otherwise tells the caller there is no orchestrator to message.
- `Agent({subagent_type, description, prompt, run_in_background})` runs an agent from
  `claude/agents/` (a project's `.claude/agents/` overrides by name) as a `pi --mode json`
  subprocess. Frontmatter maps as follows: `tools` through `names.ts`, `model` and `effort`
  through `models.json`, `omitClaudeMd` to `--no-context-files`, and `skills` preloaded into
  the agent's system prompt. `model` and `name` arguments are ignored. At most
  `maxConcurrentAgents` (16) run at once; the rest queue.
- A background agent's result arrives as a `<task-notification>` message that starts a turn.
  Its `SendMessage` calls arrive while it runs as `<agent-message>` messages. A foreground
  agent blocks the caller, so one that waits for a reply to its message cannot get it:
  dispatch those in the background.
- Inside a dispatched agent, `~/.pi/agent/AGENTS.md` (the orchestrator profile) is dropped
  from the context, and the `Agent` tool is not registered, so agents cannot nest.
- `/agents` lists this session's agents, with each running one's latest tool call;
  `/agents stop <id|all>` stops them.
- `Workflow({name, args})` runs `claude/workflows/<name>.js` (a project's `.claude/workflows/`
  overrides by name) in a bare `node:vm` context, in the background. The launch result carries
  `async_launched`, the run id and a `Transcript dir:` line; the script's return arrives as a
  `<task-notification>`, cut to 8,000 characters, with the whole of it in the run's
  `result.json`. Run directories are `~/.pi/agent/claude-compat/workflow-runs/<run id>/`
  (`args.json`, `log.txt`, `result.json`, one `agent-<n>.jsonl` per agent) and are never
  deleted. There is no journal, so `resumeFromRunId` is refused, and a run is killed when its
  session ends or reloads.
- In a script, `agent(prompt, {agentType, schema, label})` is one runner subprocess. With a
  `schema` the agent returns through a `StructuredOutput` tool and the call yields the
  validated object, or `null` when the agent gave none; without one it yields the final text.
  It throws when the agent type is unknown or the subprocess fails. `parallel` and `pipeline`
  are bounded only by `maxConcurrentAgents`.
- `bash` is pi's own, plus `run_in_background`: the call returns a task id and an output file,
  and the exit arrives as a `<task-notification>` with the last 4,000 characters. Every
  command gets `CLAUDE_CODE_SESSION_ID`, set to pi's session id.
- `TaskStop({task_id})` stops a background agent, Workflow run or shell command.
- `node --test pi/tests/` runs the saved scripts through the host with a stubbed `agent`.
  The pre-commit hook's dispatch tests run it too, so a commit that touches `pi/` needs a Node
  that runs `.ts` files directly.
  Do not call `runAgent` from a plain node script: it re-invokes `process.argv[1]` as pi.
