# tomlctl — agents reference

The flag surface of the `tomlctl agents` group and the shape of the store it writes:
`.claude/flows/<slug>/agents.toml`, a per-flow log of the subagents and teammates a flow's
runs dispatched, one row per agent with one segment per assignment. The rows are written by
harness hooks as agents start, idle and stop, and read back by `agents list` and by
`tasks snapshot`, which carries them verbatim beside the task rows for a viewer.

**Writer rule.** The store is written only from harness hooks — the async
`SubagentStart`, `SubagentStop` and `TeammateIdle` hooks that `glimpse setup` installs in the
user's Claude Code settings, and the `SubagentStart` and `SubagentStop` hooks it installs in
`<CODEX_HOME>/hooks.json`, which pass `--harness codex`. Those hooks run `glimpse hook`, which
writes `agents.toml` in-process through `tomlctl::record_agent`; `agents record` stays the CLI
entry point for the same code. No carrier, orchestrator or sub-agent calls either, and nothing else
writes the store: `items`, `set` and `set-json` are never pointed at it. A flow that needs to
know what an agent did reads the run records in `plan.toml`, which stay the durable audit trail.
glimpse compiles in its own copy of tomlctl, so an `agents.toml` schema change needs
`cargo xtask install glimpse` as well as `cargo xtask install tomlctl`.

**Tracked with the flow.** `agents.toml` and its `.sha256` sidecar live under
`.claude/flows/<slug>/` and are committed with the flow's other stores: the drain's flow-store
commit stages them through `plan emit commit-paths --for flow` (implement-engine
`references/drain.md`, step 10, carried out in `references/finish.md`). Each row's
`transcript_path` is relative to the harness's transcript directory where every reader finds
that directory, so such a row holds no machine-local path; a transcript elsewhere, and rows
written before the relative form, keep an absolute one. To keep the flow stores out of git, set
the clone's mode with [`flow tracking --set local`](flow.md#flow-tracking) rather than ignoring
`.claude/` by hand; in that mode there is no flow-store commit.

## Contents

- [`agents record`](#agents-record)
- [`agents list`](#agents-list)
- [`agents audit`](#agents-audit)
- [`agents guard`](#agents-guard)
- [Store shape](#store-shape)
- [Events](#events)
- [Flow selection](#flow-selection)
- [Task attribution](#task-attribution)
- [Ledger attribution](#ledger-attribution)
- [Output](#output)

`agents record` carries the shared write bundle — `--allow-outside`, `--no-create`,
`--no-write-integrity`, `--strict-integrity`, `--verify-integrity` — and no `--dry-run`.
`agents list` carries the read bundle, `--verify-integrity` and `--strict-read`. Both resolve
the store from the repo root rather than from the working directory, so the store lands inside
the `.claude/` containment guard and neither needs `--allow-outside`. Both also take the
global `--error-format text|json`; see [flow.md](flow.md#error-format---error-format-json) for
the JSON envelope and its `kind` taxonomy.

## `agents record`

Reads one hook payload and turns it into a change to the owning flow's `agents.toml`, or into
a `recorded: false` line naming why nothing was written.

```bash
printf '{"hook_event_name":"SubagentStop","session_id":"<session>","agent_id":"<agent>","agent_type":"implement-deep","cwd":"<repo>","transcript_path":"<session-transcript>"}' | tomlctl agents record --harness claude-code -
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| *(positional)* | JSON or `-` | The hook payload, inline, as `@<path>` naming a file, or `-` for stdin. A hook pipes it on stdin. | `-` |
| `--harness` | `claude-code` \| `codex` \| `manual` | Harness that emitted the payload. Case-sensitive. Adapters exist for `claude-code` and `codex`; `manual` is accepted by the parser and then refused with a non-zero exit, and any other value errors naming the vocabulary. | required |

- **Repo root.** When the payload's `cwd` names an existing directory, the process moves
  there before anything resolves the repo root, so a hook fired from a subdirectory or a
  second worktree writes to that checkout's `.claude/flows/`.
- **Locking.** The owning store is re-read and written under the exclusive `tomlctl` lock, and
  record ids are minted inside it, so concurrent hooks racing on one store never mint the
  same id. The unlocked scan that picks the flow skips any store it cannot read.
- **Auto-create.** A missing `agents.toml` is seeded like the other recognised flow files
  (`schema_version = 1`, `last_updated = <today>`) — see
  [write.md](write.md#auto-create-on-first-write). `--no-create` restores the strict
  `kind=not_found` error; hooks never pass it.
- **Unchanged writes are skipped.** A repeated start on the same task set leaves the store
  byte-identical, so no write and no sidecar rewrite happens, yet the output still reports
  `recorded: true`.

## `agents list`

Prints the flow's agent records as a JSON array, in store order.

```bash
tomlctl agents list --slug <slug>
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--slug` | slug | Flow whose `agents.toml` is read. Must match `^[a-z0-9][a-z0-9-]{0,63}$`. | required |

A missing store prints `[]` — no hook has fired for the flow yet — unless `--strict-read`
asks for `kind=not_found`. Rows pass through the store schema on the way out, so every
[record field](#record-fields) is present on every row, keys a hand edit added are dropped,
and a malformed store or one written by a newer `tomlctl` errors instead of being echoed.

## `agents audit`

Reports what a Workflow launch's agents ran, from their transcripts rather than the store: one
`{agent, command}` row per Bash command matching a pattern, and with `--read-path` one
`{agent, tool, path}` row per barred path a tool use reads, printed as one JSON array. It reads only
regular files named `agent-*.jsonl` directly in the directory, in file-name order, never enters a
subdirectory, and writes nothing. It takes no store flag and no `--slug`.

```bash
tomlctl agents audit --transcripts <dir>
tomlctl agents audit --transcripts <dir> --pattern '<regex>' --pattern '<regex>'
tomlctl agents audit --transcripts <dir> --gate '<command>' --gate '<command>'
tomlctl agents audit --transcripts <dir> --read-path '<regex>' --read-path '<regex>'
tomlctl agents audit --transcripts <dir> --read-path '<regex>' --read-prefix <path>
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--transcripts` | directory | The transcript directory the launch reports. | required |
| `--pattern` | regex, repeatable | A command matching any pattern is reported. Given patterns replace the defaults; an invalid one errors naming it. | a build or whole-suite test run: `cargo build`, `test` or `nextest`; `bun`, `npm`, `pnpm` or `yarn` `test` or `build`, with or without `run`; `vitest`, `jest` or `playwright test` through `npx`, `bunx` or `pnpm exec`; `docker build`, `docker compose build` or `docker buildx build`; `go build` or `test`; `dotnet build` or `test`; `pytest`; a `bun` or `node` command with `-e` or `--eval` that names a file under `scripts/` (a direct `bun run scripts/x.ts` is not matched); and a process kill by name: `taskkill` with `/IM` (or Git Bash's `//IM`), `pkill`, `killall`, `Stop-Process -Name` or `-ProcessName`, or `Get-Process` piped to `Stop-Process`; and a git command that changes the index: `git rm`, `git add`, `git mv`, `git stage`, `git commit`, `git stash` or `git restore --staged` (or `-S`), with any global option before the verb. A kill by PID (`taskkill /PID`, `kill`, `Stop-Process -Id`), compile checks (`cargo clippy`, a `type-check` script) and reading commands such as a recursive `grep` are not reported |
| `--read-path` | regex, repeatable | A barred path: each read of a path matching any one is reported as an `{agent, tool, path}` row, as below. It adds rows and turns neither the default patterns nor given `--pattern`s off; an invalid one errors naming it. | none |
| `--read-prefix` | path, repeatable | A barred location as a path, repo-relative or absolute: a recursive search rooted at an ancestor of it, or inside it, is reported as an `{agent, tool, path}` row, as below. It adds rows as `--read-path` does; a path naming a variable other than `$PWD` errors. | none |
| `--gate` | command, repeatable | A gate command, taken literally: a Bash command containing it, with runs of whitespace collapsed on both sides, is reported as well as one matching a pattern. A blank value is ignored. | none |

`agent` is the file name without `.jsonl`, and `command` is the tool call's `input.command`, less
any heredoc body left out as below. A
command over 200 characters is cut to a 200-character window around its first match, each cut end
marked `...`; a gate match is windowed over the whitespace-collapsed command. Each transcript line is read as JSON, and only `tool_use` entries in
its `message.content` array count: `Bash` ones, and with `--read-path` also `Read`, `Grep` and `Glob` ones; a line that is not JSON, or has no such array, is skipped. A
transcript copies a call into later lines (an `api-request-blob` line replays the request that
held it), so a call whose `id` and command a line of the same transcript already gave is read once;
two calls of one command, each with its own `id`, are two rows. A directory with no matching
command prints `[]`.

With the default patterns, the body of a heredoc that is file content is left out before anything is
matched, `--gate` commands included, and `command` is then the command without it. So a command that
names a build only in a file it writes prints no row. A body is kept when any word of the logical command the heredoc's opening line ends, other than a
redirection's target, names a shell: that line, the lines a trailing backslash or an open quote joins to it, and,
when it closes a `{ }` or `( )` group, every line from the one that opened the group. The shells are
`bash`, `sh`, `zsh`, `dash`, `ksh`, `pwsh` and `powershell`, whatever stands before them:
`(bash <<EOF`, `then bash <<EOF`, `sudo -u ci bash <<EOF`, and `bash -s \` followed by a line
`<<EOF`, all keep theirs. A line that only mentions a shell keeps its body too, which
at worst prints a false lead. A kept body loses the file content of its own heredocs, and one that
then ends inside an open quote is no whole script, so it is left out as file content is. Given `--pattern`s turn this off and match the whole command.

With the default patterns, a match is not reported when the command from the match onwards is a
worker's own run, judged once its leading `time [-p]`, `timeout [options] <duration>`,
`nice [options]`, `env [options]` and `NAME=value` words are dropped (a leading `cd <dir> &&` is
kept): a `tomlctl plan task-check` call; a
`dotnet build` whose one target is a `.csproj` or `.fsproj`, a compile check of one project, while
a build of a `.sln`, `.slnx`, a directory or no target stays reported; a run the runner module
tiers cheap, such as a format, lint or type-check tool or a `[[gate]]` entry of tier `cheap`, whose
words up to the first shell operator match no default pattern, so an entry naming a whole build
does not let the build through; or a test run the runner module recognises as narrowed to named
tests on any stack it knows (nextest, `cargo test`, vitest, jest, `bun test`,
pytest, `dotnet test`). A run is narrowed when its selection names a test: a test-name filter or
file (`-t`, `-k`, `--filter`, a node id, a file argument, names after `--`) or a nextest filterset
holding `test(`; a selection that only picks a target, a shard or the tests to leave out
(`--test`, `--skip`, `--shard`, `--exclude`, `-m`, `--filter-not-*`, a filterset with no `test(`)
names none. A negated or widened filter names none either: a filterset holding `not`, `!` or a set
difference `-` outside its predicates' arguments, or a union (`|`, `+`, `or`) beside a predicate
other than `test`; a pytest `-k` expression holding `not`; and a `dotnet test --filter` holding
`!=` or `!~`. A `cargo test` run must also hold `--lib`, and a pytest run may name a `.py` file
instead. A wrapped command a `[[gate]]` entry of `.claude/gates.toml` declares, read from the
repository root, is judged by the words after the entry's `match`, less a leading `--`, as its
`runner`'s own arguments; with no file nothing is wrapped, and a malformed file is refused with
`kind=validation`. A command whose every match is such a run prints no row; one that also runs a
whole suite, a build or a kill is reported. Given `--pattern`s turn this off. The default patterns and the `--gate` commands
name what a milestone gate owns or a sub-agent must not run, so a row is a lead to read, not a verdict: a quoted
`bun test` in a grep's search text also matches.

With the default patterns, two more Bash commands are reported as `{agent, command}` rows, found by
a check in code rather than a regex, since each needs the repository root. The command is split into
simple commands at an unquoted newline, `;`, `&`, `|`, `(` or `)`, with quotes removed, a
backslash-newline joining its lines, and each redirection's target left out; a word of digits glued
to `<` or `>` is the descriptor it redirects and is left out too, while any other word glued to one
(`f` in `cat f>out`) is kept, and the row's `command` is windowed around the simple command that matched.
A script a command holds is split and judged the same way, up to eight deep: the one a shell is given
with `-c` (`bash -lc '…'`, after the same words as a copy below), and what a `$( )` in double quotes
or a pair of backquotes runs. It starts in the directory of the simple command that holds it, its own
`cd` ends with it, and a row for it is windowed around that simple command:

- **A copy of the tree.** A recursive `cp` (`-r`, `-R`, `-a`, `--recursive` or `--archive`), or any
  `rsync`, after nothing but `sudo`, `doas`, `time`, `nice`, `nohup`, `env`, `command`, `exec`,
  `timeout`, `xargs`, `!`, `{`, `if`, `then`, `elif`, `else`, `while`, `until`, `do`, their options
  with the values those take, and `NAME=value` words (what `eval` runs is not read), with a source that is the repository root, a
  directory under it holding a `Cargo.toml`, or a `src` directory under it. A trailing `/`, `/.` or
  `/*` on a source is dropped, the last operand is the destination unless `-t` or
  `--target-directory` names one, and a source under a `tests/fixtures` directory is not reported.
- **A build target outside the repository.** A `--target-dir` value, or a `CARGO_TARGET_DIR=` word
  anywhere in a simple command (so `export CARGO_TARGET_DIR=…` counts), that joined to the
  directory the command runs in and normalised without reading the disk lies outside the
  repository root; a leading `~` is the home directory and a leading `$PWD` the run directory, and a
  value naming any other variable is reported, since its value cannot be known.

Relative paths are read against the repository root, moved by each `cd <dir>` simple command
before them; a `cd` inside `( )`, `$( )` or `<( )` ends at the `)`. On Windows paths compare without case and with a `\\?\` marker ignored. Given
`--pattern`s turn both checks off.

With `--read-path`, a `Read` tool use's `file_path`, a `Grep`'s `path`, `pattern` or `glob`, and a
`Glob`'s `pattern` or `path` is reported when it matches a `--read-path` regex, with `tool` the
tool's name and `path` the argument's value. A Bash command is reported as `tool = "Bash"` once per
distinct word matching one, read from the command less its file-content heredoc bodies, split as
above, except that the file an input redirection reads is a word too: the target of `<` or `<>`,
as in `jq . < f` or `x=$(< f)`, but not a heredoc's `<<` delimiter, a `<<<` here-string, a `<&`
descriptor or an output target. A `--name=value` or `NAME=value` word gives its value as `path` when the value matches. A
path named in a script the command holds is reported once, as the script names it. A
command's `{agent, command}` row, when it has one, comes before its `path` rows. Other tools are
not read, and a call replayed on a later line with the same `id` and input is read once.

A `--read-path` regex sees only the paths a tool names, so a search of a barred file's parent,
such as `grep -rn x .claude/` or a Grep with `path` `.claude`, reads the file unreported. Each
`--read-prefix` closes that for one location. Ending in `/` it bars the directory it names; any
other value bars each entry of its parent whose name starts with its last component, so
`docs/flows/<slug>/notes/run/visual-` bars every `visual-` note there. A relative value is read
against the repository root. The searches judged are a `Grep` (its `path`, or the working
directory), a `Glob` (its `path` joined to the leading directories of its `pattern` that hold no
glob character), and a Bash `rg`, `grep -r` (`-R`, `--recursive`) or `find`, after the same
words a copy may follow, with one search per root it names or `.` when it names none; Bash
roots are read where the `cd <dir>` commands before them left it, starting at the repository root,
and so is a tool's relative root. A search is reported, with `path` the root as written, when the
root lies inside a barred entry or is the barred directory, or when it is an ancestor of the barred
location and either has no glob or has a glob some barred file on disk matches: a Grep `glob`,
an `rg -g`/`--glob`/`--iglob` (matched against the path from the root when it holds a `/`, else
the file name), the rest of a Glob `pattern`, a `grep --include` or a `find -name`/`-iname` (the
file name). A negated glob narrows nothing, a `find` holding `-o`, `!` or `-not` is taken
unnarrowed, a root naming a variable reaches every location, and a barred directory of more than
10,000 entries is taken as matched. A row repeating a `--read-path` row of the same call is left
out.

## `agents guard`

A Claude Code `PreToolUse` hook that refuses, before it runs, what `agents audit` would report
after it: it reads one hook payload on stdin and prints the documented deny object when the call
is a copy of the tree or a build target outside it (the default audit's code check), or a read of
a barred path by the `--read-path` and `--read-prefix` rules above. Otherwise it prints nothing,
and the call goes on through the normal permission flow.

```bash
printf '{"hook_event_name":"PreToolUse","cwd":"<repo>","tool_name":"Bash","tool_input":{"command":"cp -r . /tmp/copy"}}' | tomlctl agents guard
tomlctl agents guard --read-path '<regex>' --read-prefix <path>
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--read-path` | regex, repeatable | A barred path, as for `agents audit`. | none |
| `--read-prefix` | path, repeatable | A barred location, as for `agents audit`, a relative one read against the repository root. | none |

```json
{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"deny","permissionDecisionReason":"tomlctl agents guard: ..."}}
```

- **Payload.** It reads `hook_event_name`, `tool_name`, `tool_input` and `cwd`; a payload naming
  another event is not judged. Relative paths in the call are read against `cwd`, and the
  repository root is the nearest directory at or above it holding `.git`, else `cwd` itself.
  A Bash command is judged less its file-content heredoc bodies, as the audit reads it.
- **Fails open.** Input that is not a JSON object, a payload missing `tool_name` or an object
  `tool_input`, an invalid `--read-path`, stdin on a terminal and any internal panic all allow the
  call: exit 0, nothing on stdout. It writes nothing and takes no lock.
- **Exit 0 with JSON, not exit 2.** The hooks reference documents a JSON `permissionDecision`
  printed with exit 0 as the structured way to deny, and exit 2 as the plain-text one. Any other
  exit is a non-blocking error, except on Windows without Git Bash, where it blocks unless the
  hook sets `onFailure: "continue"`.

**Where it is declared.** `ui-inspector` (matcher `Bash|Read|Grep|Glob`, the static barred
reads of `references/visual.md` in the implement-engine skill) and `plan-worker-lite` and
`plan-worker-deep` (matcher `Bash`, no flags: the tree-copy check alone) declare it in their
frontmatter `hooks`. The two workers' hook entries are byte-identical; a shared block cannot
hold them, since its HTML-comment markers are not YAML. Each command starts
`command -v tomlctl >/dev/null 2>&1 || exit 0;` and ends `|| exit 0`, so a missing binary, or an
older one that rejects the verb with clap's exit 2 (which a hook would read as a block), allows
the call, and sets `onFailure: continue`.

**What it does not cover.** The hooks reference (code.claude.com/docs/en/hooks and
/sub-agents, read 2026-12-16) says frontmatter hooks run while the subagent runs, and fire when it
is spawned through the Agent tool or an @-mention, or runs as the main session through `--agent`;
it says nothing of an agent a Workflow script's `agent()` starts, which is how the
`implement-milestone` and `implement-visual` Workflows launch these three. Whether the guard
fires there is unverified. A project-level agent's frontmatter hooks also run only in a folder
whose workspace-trust dialog was accepted; these agents are linked user-level, under the config
dir's `agents/`, which needs none. The per-launch barred paths (the slug, the capture source and
the launch's own notes) are not static, so the inspector's hook cannot name them. The audit
stays the backstop: the drain's and the visual pass's `agents audit` runs are unchanged, and a
call the guard let through is still reported there.

## Store shape

```toml
schema_version = 1
last_updated = 2026-09-28

[[agents]]
id = "A3"
harness = "claude-code"
session_id = "c3349435-…"
agent_id = "a007fe3fdba915afd"
agent_type = "implement-deep"
kind = "subagent"
name = ""
team = ""
status = "stopped"
started_at = "2026-09-28T04:44:22Z"
updated_at = "2026-09-28T04:52:08Z"
ended_at = "2026-09-28T04:52:08Z"
transcript_path = "c3349435-…/subagents/agent-a007fe3fdba915afd.jsonl"
summary = "…"
context_tokens = 48213

[agents.usage]
input = 1820
cache_write = 40211
cache_read = 913004
output = 15233
turns = 41

[[agents.segments]]
task_ids = [16]
started_at = "2026-09-28T04:44:22Z"
ended_at = "2026-09-28T04:52:08Z"

[[agents.segments]]
task_ids = []
item_ids = ["R3", "R7"]
started_at = "2026-09-28T05:01:40Z"
ended_at = ""
```

| Key | Value | Meaning |
|---|---|---|
| `schema_version` | integer | `1`. A store stamped with a higher version is refused on every read and write — the next write would drop its unknown keys. |
| `last_updated` | bare date | Stamped by every write that changes the store. |
| `agents` | array of tables | One row per `(session_id, agent_id)`. Named `agents`, never `items`, so no generic `items` verb defaults to it. |

The writer lays `segments` out as `[[agents.segments]]` blocks; the reader accepts the inline
`segments = [ { task_ids = [16], started_at = "…", ended_at = "…" } ]` form too. The store is
tool-owned: every write re-emits it from the schema, so keys are written in the order shown
and any key not listed here is dropped.

### Record fields

| Field | Value | Meaning |
|---|---|---|
| `id` | `A<n>` | `A` plus one more than the largest well-formed id in the store; `A1` on an empty one. A gap is never refilled. A row without an `id` refuses the store. |
| `harness` | `claude-code` \| `codex` \| `manual` | Harness whose hook created the row — the `--harness` it was recorded under. Absent reads as `claude-code`. |
| `session_id` | text | The parent session the hook fired in. Under Codex, the id its root thread and every descendant share. |
| `agent_id` | text | The harness's agent id — under Codex, the child's thread id. With `session_id`, the key a start or stop event matches on. |
| `agent_type` | text | The agent's type, e.g. `implement-deep`, `research-lite`, `verification`. Under Codex, the spawn's agent role, `default` when none was given. |
| `kind` | `subagent` \| `teammate` | `teammate` when the agent's `.meta.json` carries `taskKind = "in_process_teammate"` — a named `Agent` spawn — else `subagent`. Absent reads as `subagent`. Once a row is a teammate, a later start never demotes it. Codex writes no `.meta.json`, so its rows are always `subagent`, with `name` and `team` left `""`. |
| `name` | text | Teammate name; `""` for a subagent. The key an idle event matches on. |
| `team` | text | Team name from the `.meta.json`; informational only, never matched. |
| `status` | `running` \| `idle` \| `stopped` | See [Events](#events). Absent reads as `running`. |
| `started_at` | RFC 3339 UTC | When the row was created. Every timestamp in the store is the time `tomlctl` handled the event, not a time taken from the payload, with one exception: a row a stop creates takes the `timestamp` of its transcript's first stamped line, when that is no later than the stop. |
| `updated_at` | RFC 3339 UTC | The last event that changed the row. Breaks ties in [flow selection](#flow-selection). |
| `ended_at` | RFC 3339 UTC or `""` | Set when a subagent stops; cleared by a later start. A teammate's stays `""`. |
| `transcript_path` | path | The agent's own transcript, canonicalised, then stored relative with `/` separators. A Claude Code row stores `<session_id>/subagents/[workflows/<run>/]agent-<agent_id>.jsonl`, relative to the session's directory under the default config dir's `projects/`, the default being `.claude` under `USERPROFILE` or `HOME` whatever `CLAUDE_CONFIG_DIR` says; a session under any other config dir is stored absolute, so a reader with a different `CLAUDE_CONFIG_DIR`, or none, still finds it. A Codex row stores its rollout relative to `$CODEX_HOME` (`~/.codex` when unset or empty), or absolute when the rollout lies outside it. On read, an absolute value is used as is. A relative Claude Code value is looked up first under `projects/<repo root with every character outside A-Z, a-z and 0-9 replaced by ->/`, then in whichever `projects/*/` directory holds the session's directory, each step trying the default config dir's `projects/` before the reader's own (`CLAUDE_CONFIG_DIR`, else the default), which holds a row written relative before this rule. A value that does not resolve counts as unreadable. |
| `summary` | text | The stop payload's `last_assistant_message`, trimmed to 600 characters with line endings folded to LF. A stop without one keeps the previous summary. |
| `context_tokens` | integer | Context size at the agent's last assistant turn: that turn's input, cache-read, cache-creation and output token counts summed. Under Codex, the `total_tokens` of the rollout's last `token_count` event or `token_usage_record` — its input count already includes cached tokens. `0` until a stop reads it; a malformed value reads as `0`. |
| `usage` | table | Tokens the agent used in total: `input`, `cache_write`, `cache_read` and `output` sum the transcript's `input_tokens`, `cache_creation_input_tokens`, `cache_read_input_tokens` and `output_tokens` over its assistant messages, and `turns` counts those messages. One message spans several transcript lines that repeat its usage, so each `message.id` counts once, at its last line. Written at each stop from a read of the whole transcript, replacing the previous totals; a start or idle event never reads it. Omitted while every field is `0`, which is always so under Codex and when the transcript is absent or unreadable; a malformed count reads as `0`. `context_tokens` is unaffected. |
| `segments` | array of tables | One per assignment, oldest first. |

An unknown `harness`, `kind` or `status` value refuses the whole store, naming the row.

### Segment fields

| Field | Value | Meaning |
|---|---|---|
| `task_ids` | task ids | The flow tasks the assignment covered, sorted and deduplicated. More than one id is a cluster dispatch; `[]` is an agent with no task-level dispatch, such as a verification agent attached by session affinity or a [ledger dispatch](#ledger-attribution). |
| `item_ids` | ledger item ids | The findings the assignment covered, in first-seen order. Omitted from the store when empty, and absent reads as `[]`. |
| `started_at` | RFC 3339 UTC | When the assignment opened. |
| `ended_at` | RFC 3339 UTC or `""` | When it closed. At most one segment is open — the last, while its `ended_at` is `""`. |

## Events

Both adapters read the payload's `hook_event_name`. Any other event prints
`{"recorded":false,"reason":"unsupported-event"}`, and so does `TeammateIdle` under
`--harness codex`, which has no teammates.

| Hook event | Label | Effect |
|---|---|---|
| `SubagentStart` | `start` | Upserts the row on `(session_id, agent_id)` and opens a segment on the dispatched task set, closing any open one first. If the open segment already covers the same set and the row is `running`, nothing changes. Sets `running` and clears `ended_at`. A start whose time is earlier than the `ended_at` already recorded on a `stopped` row is ignored and prints `{"recorded":false,"reason":"stale-start"}`; a resume started after the stop still reopens the row. Fills `agent_type`, `transcript_path`, `name` and `team` from the payload and `.meta.json`, never blanking a value an earlier event recorded. Claude Code fires this on a spawn, on a resume, and each time a teammate takes a new message, so this one path covers re-tasking a pool worker. |
| `SubagentStop` | `stop` | Closes the open segment and sets `stopped` with `ended_at` for a subagent, or `idle` for a teammate — a teammate that stops is parked, not finished. Stores the summary and the context size. A stop whose agent no row holds (its start was lost or outrun) creates the row only when its transcript's dispatch names a flow, starting the row and its segment at the transcript's first timestamp; otherwise it prints `no-flow`. |
| `TeammateIdle` | `idle` | Finds the teammate's latest row by `(session_id, teammate_name)` — `team_name` is not matched — closes its open segment and sets `idle`. Never creates a row. |

**Reaping.** Every recorded event also reaps the store it wrote to: any other `running` row
whose transcript has not changed for an hour is set to `stopped`, with `ended_at` and its open
segment's end at the transcript's mtime and `updated_at` at the event's time. A row with no
`transcript_path`, one whose path does not resolve (see [Record fields](#record-fields)), or one
whose mtime cannot be read, is left alone.

A `SubagentStart` or `SubagentStop` with an empty `agent_type` is a harness-internal agent and
prints `{"recorded":false,"reason":"internal-agent"}` without reading anything else.

Codex fires `SubagentStart` only when a child thread is spawned or forked, and `SubagentStop`
at the end of every child turn, so a child given a follow-up message stops again without a
fresh start: the row is re-stamped `stopped` and keeps its closed segment. Codex fires neither
for its internal agents.

## Flow selection

A payload names no flow, so `record` works out which flow's store owns the event. It first
reads the agent's transcript — the payload's `agent_transcript_path` when present, else
`<dirname(transcript_path)>/<session_id>/subagents/agent-<agent_id>.jsonl`, or for an agent a
Workflow script dispatched `…/subagents/workflows/<run>/agent-<agent_id>.jsonl`, waiting up to a
second for either to appear — and accepts it only when it canonicalises inside the session's own
transcript directory. A `SubagentStart` payload carries no `agent_transcript_path`, so a start
always takes the derived path. An idle event reads the transcript that the teammate row's
`transcript_path` resolves to, and reads none when that path does not resolve.

Under `--harness codex` the transcript is the child's rollout: the stop payload's
`agent_transcript_path`, and the start payload's `transcript_path`, which on a start names the
child's own rollout rather than the parent's. Codex files rollouts by date under
`<CODEX_HOME>/sessions/YYYY/MM/DD/`, so no parent directory contains them; a rollout is
accepted only when its canonical file name is `rollout-*.jsonl` and carries the payload's
`agent_id`. Either path may be `null`, which leaves the event with no transcript.

The **dispatch** is the newest user-authored line in that transcript carrying at least one
`tasks show <id> --slug <slug>` command — the fetch line every task dispatch prompt contains,
a plan worker's `plan view --slug <slug> --for worker --task <id>` counting the same —
or a [ledger line](#ledger-attribution), which review dispatches carry. In a Codex rollout that is a user-role `response_item` message's
`input_text`, or an `inter_agent_communication` item's `content`.
Its task ids become the segment's task set and its item ids the segment's item set. A line
whose `tasks show` commands and ledger lines name two different slugs yields no dispatch, and
a line that is a tool result echoing such a command is not a prompt and is skipped.

**How much is read.** A start or idle event reads a transcript up to 4 MiB whole; past that
it reads the last 1 MiB, then falls back to the newest dispatch among the whole lines of the
first 1 MiB, where a long run's spawn prompt sits. A stop reads the last 1 MiB, which also
yields the context size. When that finds no dispatch in a transcript longer than 1 MiB, the
stop reads the head the same way, but that **spawn dispatch** only names a segment that holds
no task or item ids and a row the stop creates, and picks the flow only where the tail
dispatch would have: a teammate retasked since its spawn keeps what start or idle recorded.

Every flow's `agents.toml` under `<root>/.claude/flows/` is then scanned, and the owner is
chosen per event:

| Event | Owner, first match wins |
|---|---|
| start | the dispatch's slug; else the flow holding this agent's row; else **session affinity** — the flow holding this session's most recently updated row |
| stop | the flow holding this agent's row; else the dispatch's slug |
| idle | the flow holding this teammate's row |

Among several stores holding a match, the one with the most recently updated row wins.
Session affinity is what attaches an agent dispatched without a task fetch — a verification
agent, a research lens — to the flow whose run launched it.

Then:

- **No owner** prints `{"recorded":false,"reason":"no-flow"}`.
- **An owner without `<root>/.claude/flows/<slug>/context.toml`** prints
  `{"recorded":false,"reason":"unknown-flow"}` rather than creating a flow directory that
  `flow doctor` would fail.
- **An idle event whose teammate is gone** from the owning store by the time it is re-read
  under the lock prints `{"recorded":false,"reason":"unknown-agent"}`.

## Task attribution

The dispatch contributes task ids only when its slug is the chosen flow's: a dispatch for
another flow says nothing about this one's tasks, and the segment opens on `[]`.

The transcript can lag the hook that names it, so a start may still see the agent's previous
dispatch. The stop and idle paths read the dispatch again and, when one resolves for this
flow, overwrite the closing segment's `task_ids` with it. A teammate's follow-up message that
carries no `tasks show` line resolves to the same latest dispatch it already holds, so the open
segment is left alone rather than re-attributed. A stop whose last 1 MiB holds no dispatch
leaves the closing segment's `task_ids` and `item_ids` as they were; a dispatch found there —
a re-task — overwrites both.

## Ledger attribution

A dispatch prompt that works a flow's findings ledger carries one line of its own, at column 0
and anywhere in the prompt, in the form:

```text
ledger: .claude/flows/<slug>/<ledger>.toml
```

`<ledger>` is `review`. The line's slug selects the flow as a `tasks show` slug does. A ledger
dispatch names no task, so its segment's `task_ids` is `[]`.

Only a flow-local path matches. A flow-less review store, `.claude/review/<scope>.toml`, has no
`agents.toml` to write to, so carriers still emit the line for it and it goes unattributed: the
agent falls back to session affinity, or to `no-flow`.

## Output

`record` prints exactly one compact JSON line on stdout, for manual and CLI callers (`glimpse hook` receives the same result in-process and prints nothing):

```json
{"recorded":true,"slug":"lively-twirling-babbage","event":"start","id":"A3","task_ids":[16],"item_ids":[]}
{"recorded":false,"reason":"no-flow"}
```

| Key | Value | Meaning |
|---|---|---|
| `recorded` | bool | Whether the event maps to a row. `true` on an unchanged repeated start as well. |
| `slug` | slug | Owning flow. Only when `recorded`. |
| `event` | `start` \| `stop` \| `idle` | The [event](#events) applied. Only when `recorded`. |
| `id` | `A<n>` | The row touched. Only when `recorded`. |
| `task_ids` | task ids | The row's last segment's task set after the event. Only when `recorded`. |
| `item_ids` | ledger item ids | The row's last segment's item set after the event, `[]` when it has none. Only when `recorded`. |
| `reason` | `internal-agent` \| `no-flow` \| `unknown-flow` \| `unknown-agent` \| `stale-start` \| `unsupported-event` | Why nothing was recorded. Only when not `recorded`. |

A `recorded: false` line exits `0` — declining an event is not an error. A malformed payload,
an unimplemented harness, a store that fails to parse, or a lock timeout exits non-zero with
the usual stderr error. `list` prints a pretty-printed array of the
[record fields](#record-fields), `segments` as an array of objects.
