Verdict: Feasible as a function-hooks plugin in `claude/plugins/` listed in the `dev-tools-local` folder marketplace (claude/plugins/.claude-plugin/marketplace.json:10); a `tool.check` hook gets `{ tool, input: { questions[] }, tool_use_id, agentId? }` and refuses with `{ decision: 'deny', reason }`, which the model reads as the tool's error. It fires in subagent and Workflow-agent loops too, but no agent in `claude/agents/` is granted AskUserQuestion, so in practice it guards only the orchestrator. Log to `$.store` or `$.fs.write`. Only the 2-4 options and one-question parts can be checked mechanically.

## Answer

- **Authoring and packaging.** A mod is three files: `.claude-plugin/plugin.json`, `hooks/hooks.json` (`{ "modules": ["./register.ts"] }`) and `hooks/register.ts`, which exports `register: Register` with the type imported from `'claude-code'`. Check it with `claude plugin validate <folder>` and test it with `claude plugin test <folder>` over a `*.test.ts`. The skill writes new mods into the session's `~/.claude/dev-mods/<session>/` folder and hot-reloads them there. That folder is session scratch, not a deploy path.
- **Deploying from this repo.** The repo already has a folder marketplace, `dev-tools-local` at `claude/plugins/`. It is registered in user settings `extraKnownMarketplaces` and holds one relative-source plugin, `./lumina-story-blocks`. A question-guard mod would be `claude/plugins/<mod>/` plus a second entry in `marketplace.json`, then `claude plugin install <mod>@dev-tools-local` once. Per the installed 2.1.335 reference, a relative entry in a folder marketplace "is read from that folder itself, never from the copy `claude plugin install` made", and `/reload-plugins` picks up edits. `scripts/link-v2-review.*` does not need to change. The interim route is `claude --plugin-dir` or `CLAUDE_CODE_PLUGIN_DIRS` (user settings `env`).
- **What `tool.check` receives.** `ToolCheckInput`:
  - `tool: 'AskUserQuestion'`
  - `input`: the tool's arguments, `{ questions: [{ question, header, options: [{ label, description, preview? }], multiSelect }], answers?, annotations?, metadata? }`
  - `tool_use_id` and `agentId` (absent on the main loop)
  - `approver`, `isReadOnly` and `ceiling`
  
  All of these are pinned: the hook judges the call and cannot rewrite it. `tool.call` is the event that rewrites a call.
- **How a call is refused.** Return `{ decision: 'deny', reason }`. On a deny, `reason` is "what the model reads". AskUserQuestion is a tool that needs the person, so a hook there "only tightens": `deny` works and `allow` cannot skip the dialog. A failed guard is skipped and the call runs (fail-open), so register it with `.catch(() => ({ decision: 'deny' }))`. The budget is 10 s per dispatch.
- **The `tool.call` alternative.** Returning `{ deny: text }` from a `tool.call` hook also refuses the call, and "the model receives the text as an error result". It fires earlier, ahead of PreToolUse. Either event works.
- **Durable logging.** The engine itself records each refusal as the tool's error result in the session transcript (the JSONL), so violations are already auditable without any logging code. On top of that there are three choices:
  - `$.store`: the plugin's own JSON file under the Claude config directory, shared across sessions, versioned writes, 4 MiB total. It is not in the repo.
  - `$.fs.write(path, text, { ifVersion })`: a file anywhere, for example under the flow directory. It has no append mode, so each entry is a read, a write at the version read, and a retry on a miss.
  - `$.session.append({ message: { type: 'system', ... } })`: a transcript notice the model never reads.
- **Inside subagents and Workflow agents.** Yes. `tool.check` carries `agentId` "on a real call inside a subagent's or a teammate's loop". The `AgentLoop` doc says "A workflow's agents … carry ids no list names", so Workflow agents' calls raise the same events. It is moot for this repo, though: no file in `claude/agents/` lists AskUserQuestion under `tools:`. Workers relay questions to the engine (implement-v2 `questions.md`), and every AskUserQuestion call site is in the commands and engine skills the main session runs. An installed plugin's hooks also run under `claude -p`; only drawing needs a surface.
- **What the rule can and cannot check.**
  - Mechanical: `questions.length === 1`, which gives one question per call and so also bars a reason asked as a second question, and `2 <= options.length <= 4`. The options bound may already be enforced by the tool's input schema ("Must have 2-4 options", 1-4 questions); whether a schema-invalid call reaches the hooks at all is not settled.
  - Not mechanical: "no option that needs typing to be usable" is semantic. A label regex (`Other`, `type`, `tell me`, `specify`, `enter`) is best effort only. A `$.model.complete` classification would cost a model call on every question.

## Findings

- **Library/API or file**: Claude Code 2.1.335 bundled `plugin-authoring/types/claude-code.d.ts:5683-5701` (`'tool.check'`) and `:20598-20769` (`ToolCheckInput` / `ToolCheckResult`)
- **Source**: the installed engine's declaration file, written when the skill loaded (`claude --version` → `2.1.335 (Claude Code)`), read 2026-12-03
- **Evidence-grade**: high
- **Finding**: A `tool.check` hook on `{ tool: 'AskUserQuestion' }` reads `e.input.questions` and refuses with `{ decision: 'deny', reason }`, and `reason` is the model's error text. Register it with `.catch(() => ({ decision: 'deny' }))`, because a failed guard is skipped and the call goes ahead.
- **Details**: `ToolCheckResult.decision` doc: "For a tool that requires the person (a question put to them …) a hook only tightens: its `allow` does not dismiss the dialog." `reason` doc: "from a hook, what the model reads on a deny". `HookBudget.ms` is `10_000`.
- **Counter**: A live probe in which a denied AskUserQuestion still opens the dialog, or the model does not see the reason, would refute this. No live run was made; the evidence is the typed contract.
- **Impact on plan / report**: The guard is a single read-only hook with a `.catch`. It needs no state contract (`types/index.d.ts`) unless it keeps counts in `$.state`.

- **Library/API or file**: `claude/plugins/.claude-plugin/marketplace.json:10` (`plugins[0].source = "./lumina-story-blocks"`). Bundled `plugin-authoring/reference.md:134` (installed plugins), `:130` (`--plugin-dir`, `CLAUDE_CODE_PLUGIN_DIRS`)
- **Source**: file read. User `settings.json` `extraKnownMarketplaces.dev-tools-local` is `directory` → `claude/plugins`. `installed_plugins.json` has `lumina@dev-tools-local` at project scope.
- **Evidence-grade**: medium
- **Finding**: Deploy the mod as `claude/plugins/<mod>/` with a second marketplace entry, and install it once from `dev-tools-local`. The plugin then runs from the repo folder.
- **Details**: reference.md:134 says a plugin "whose marketplace is a folder … and whose entry there is a relative path … is read from that folder itself, never from the copy `claude plugin install` made", and `/reload-plugins` re-reads it. Install at user scope, not project scope like lumina, so the guard covers the other repos where v2 runs.
- **Counter**: The auto-memory note `lumina_plugin_cache_sync.md` (written around 2026-06, an older build) says lumina loaded from the stale cache copy at `~/.claude/plugins/cache/dev-tools-local/lumina/0.5.0/`, and `installed_plugins.json` still records that `installPath`. If `claude plugin list` does not show `Read from: <repo folder>` for the plugin on 2.1.335, edits need a cache copy or a version bump.
- **Impact on plan / report**: The plan's deploy step should be "add the marketplace entry, then install once at user scope", not the link scripts. Its accept check should be `claude plugin validate claude/plugins/<mod>` plus `claude plugin test`.

- **Library/API or file**: Bundled `claude-code.d.ts:393-402` (`AgentLoop.agentId`), `:20612-20625` (`ToolCheckInput.agentId`). `claude/agents/*.md:4` (`tools:`)
- **Source**: `rg -n "AskUserQuestion" claude/agents claude/workflows` → no matches. `rg -n "^tools:" claude/agents` → no agent lists AskUserQuestion.
- **Evidence-grade**: high
- **Finding**: The hook runs in subagent, teammate and Workflow-agent loops (with `agentId` set), but no repo agent can call AskUserQuestion. The rule therefore lands only on the orchestrator's own calls, which are exactly the sites section 3 lists.
- **Details**: `AgentLoop` doc: "A workflow's agents and the engine's own forks … carry ids no list names." `tool.check`'s `agentId` is "absent on the main loop". The test kit raises `tool.check` "as a background subagent's loop does" (reference.md:139).
- **Counter**: An agent definition, possibly in another repo, that grants AskUserQuestion. Only `claude/agents/` in this repo was swept.
- **Impact on plan / report**: No per-agent wiring is needed. The guard can ignore `agentId`, or log it.

- **Library/API or file**: Bundled `claude-code.d.ts:4568-4600` (`$.fs.write`), `:4736-4790` (`$.store`)
- **Source**: the declaration file, read 2026-12-03
- **Evidence-grade**: high
- **Finding**: There are two durable stores. `$.store` is a JSON file per plugin in the config directory, shared across sessions, 4 MiB in total. `$.fs.write` writes to any path, but has no append and needs `ifVersion` for concurrent writers.
- **Details**: `$.store` ("A JSON file of the plugin's own under the user's Claude Code configuration directory, which sessions share") takes `set(key, value, { ifVersion })`. `$.fs.write` is "Atomic against other calls with `ifVersion` on the same name, from any session". It is not atomic against a tool or an editor writing the same file.
- **Counter**: A `$.fs.write` into a protected path (`.claude/`) being refused for plugins would rule that location out. That is unverified, so prefer `docs/flows/<slug>/` or `$.store`.
- **Impact on plan / report**: Pick one log target. Each refusal already sits in the transcript as the tool's error, so the log only buys aggregation: a count per rule per session, which a later audit or glimpse could read.

- **Library/API or file**: `docs/ideas/v2-usage-audit-2026-12.md:72-73` (the rule). Bundled `claude-code.d.ts:25673-25697` (AskUserQuestion input schema)
- **Source**: file read
- **Evidence-grade**: medium
- **Finding**: Only two parts of the rule are mechanical: one question per call (`questions.length === 1`), which also bars a reason asked as a second question, and 2-4 options. "No option needs typing" can only be a heuristic.
- **Details**: The schema already documents "1-4 questions" and "Must have 2-4 options", so the options check may duplicate input validation. Whether a schema-invalid input ever reaches `tool.check` is unsettled. A `claude plugin test` case calling `$.tool.check({ tool: 'AskUserQuestion', input: <5 options> })` would settle it.
- **Counter**: The rule's "one open question per call" may be meant as "one open-ended question", leaving several closed questions allowed. Section 3 also says "Batch wording-only confirmations into one question", which fits length 1. The planner should confirm the reading with the user before the hook hard-codes `=== 1`.
- **Impact on plan / report**: Scope the mod to the two mechanical checks, plus an optional label heuristic that warns (a `context` note or a log entry) rather than denies.

Coverage: read in full `plugin-authoring` SKILL.md, `examples/tool-call.ts`, and the tool.check, tool.call, ToolCheck*, AgentLoop, fs, store, HookBudget and AskUserQuestion sections of `types/claude-code.d.ts`. From `reference.md`, read lines 1-56, 80-100, 128-170, 244-260 and 296-302; the rest was searched with grep. Also read `docs/ideas/v2-usage-audit-2026-12.md` in full, `claude/plugins/.claude-plugin/marketplace.json`, and the lumina `plugin.json`. Checks run: `claude --version`; `rg` for AskUserQuestion across `claude/agents`, `claude/workflows`, `claude/skills` and `claude/commands`; `rg "^tools:" claude/agents`; the user settings and `installed_plugins.json` marketplace entries. Ruled out: a `ui.render` hook on the `AskUserQuestion` component, because it only draws and cannot refuse the call. Not verified: the "on by default since v2.1.287" claim, since the installed docs describe the session mods folder but give no version history. Not run: any live probe, which would mean writing a mod and so mutating the config.
Searched: no web search. The installed 2.1.335 bundled skill files (under the session temp `bundled-skills/2.1.335/`) are the version-matched authority and outrank Context7 for exact values. Newest source: build 2.1.335, read 2026-12-03.

```toml sources
read_at = "2c3bef587bdd23fe1941e58da78365d8990341ca"
dirty = []

[[source]]
path = "docs/ideas/v2-usage-audit-2026-12.md"
line = 72
claim = "Section 3 proposed rule: 2-4 options, no option needing typing, one open question per call, reason never a second ask"

[[source]]
path = "docs/ideas/v2-usage-audit-2026-12.md"
line = 91
claim = "Mods candidate: a tool.check on AskUserQuestion enforcing the question rule"

[[source]]
path = "claude/plugins/.claude-plugin/marketplace.json"
line = 10
claim = "dev-tools-local folder marketplace with a relative-source plugin entry, the deploy route for a new mod"

[[source]]
path = "claude/plugins/lumina-story-blocks/.claude-plugin/plugin.json"
claim = "existing plugin manifest shape in this repo"

[[source]]
path = "claude/agents/plan-worker-deep.md"
line = 4
claim = "worker tools grant lacks AskUserQuestion (all claude/agents/*.md swept the same way)"

[[source]]
path = "claude/skills/implement-v2-engine/references/questions.md"
claim = "workers relay questions to the engine, which asks the user from the main session"
