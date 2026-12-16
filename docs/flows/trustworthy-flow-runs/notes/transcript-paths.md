Verdict: one writer (tomlctl/src/agents/record.rs:597, reached in-process by `glimpse hook` via `tomlctl::record_agent`) stores the canonical absolute path; four readers use it verbatim (record.rs:297/665 reap, record.rs:507 idle, glimpse app.rs:2182 stale, glimpse runtime.rs:378 → transcript.rs:86 tail); no code derives `projects/<encoded>/`, since the writer already holds it as `dirname(payload.transcript_path)` (correlate.rs:82), so relativise at write by stripping that root and resolve on read via `<config dir>/projects/*/<session_id>/`; make the rewrite an optional dry-run-first sibling `cargo xtask migrate-transcripts <folder> [--apply]`, not a layout-version bump

```toml sources
read_at = "1da5f601e6ce5efe1ae63213cc75671b1ef408d5"
dirty = []

[[source]]
path = "tomlctl/src/agents/record.rs"
line = 597
claim = "the only place transcript_path is built for a row: the correlated transcript's to_string_lossy"

[[source]]
path = "tomlctl/src/agents/record.rs"
line = 139
claim = "start fills row.transcript_path (stop does the same at line 230), never blanking"

[[source]]
path = "tomlctl/src/agents/record.rs"
line = 297
claim = "reap reads row.transcript_path for an mtime; the closure at line 665 is std::fs::metadata(path)"

[[source]]
path = "tomlctl/src/agents/record.rs"
line = 507
claim = "a TeammateIdle event reuses the stored transcript_path as a PathBuf and requires is_file()"

[[source]]
path = "tomlctl/src/agents/correlate.rs"
line = 82
claim = "the subagent transcript root is dirname(payload transcript_path), i.e. <config>/projects/<encoded>/; the result is canonicalised and must start_with it (lines 97-99)"

[[source]]
path = "tomlctl/src/agents/correlate.rs"
line = 238
claim = "a Codex row stores a canonicalised rollout path, which does not sit under the Claude projects dir"

[[source]]
path = "glimpse/src/hook.rs"
line = 283
claim = "glimpse hook records through tomlctl::record_agent in-process, so it has no separate write path"

[[source]]
path = "tomlctl/src/tasks/snapshot.rs"
line = 124
claim = "the snapshot glimpse reads passes agents rows through verbatim, transcript_path included"

[[source]]
path = "glimpse/src/app.rs"
line = 2182
claim = "glimpse stale detection stats agent.transcript_path; a None mtime marks a running agent stale"

[[source]]
path = "glimpse/src/runtime.rs"
line = 378
claim = "the activity panel tail target is agent.transcript_path verbatim"

[[source]]
path = "glimpse/src/transcript.rs"
line = 86
claim = "TailState::new confines a tail to claude_dir(); resolve (line 197) canonicalises the path and rejects one outside it"

[[source]]
path = "glimpse/src/config.rs"
line = 694
claim = "glimpse's claude_dir: CLAUDE_CONFIG_DIR if non-empty, else USERPROFILE or HOME joined with .claude; tomlctl has no equivalent"

[[source]]
path = "tomlctl/src/layout.rs"
line = 36
claim = "LAYOUT_VERSION = 1; require_migrated (line 149) refuses every store access unless the stamp holds this version"

[[source]]
path = "xtask/src/migrate/mod.rs"
line = 123
claim = "migrate::run: discover repos under a folder, classify, report, and with --apply back up and rewrite each one"

[[source]]
path = "xtask/src/migrate/classify.rs"
line = 31
claim = "a repository already carrying the current layout stamp is left alone by migrate"

[[source]]
path = "tomlctl/src/migrate_support.rs"
line = 72
claim = "xtask writes stores only through tomlctl::migrate_support writers (tasks, review); there is no agents writer"

[[source]]
path = "claude/skills/tomlctl/references/agents.md"
line = 225
claim = "the schema doc says transcript_path is the agent's own transcript, canonicalised, and must change with the format"

[[source]]
path = ".claude/flows/flow-steering/agents.toml"
claim = "tracked rows hold /home/<user>/.claude/projects/-home-<user>-dev-dev-tools/... and /home/<user>/.claude-work/projects/-home-<user>-Dev-dev-tools/..., so both the config dir and the encoded name vary on one machine"

[[source]]
url = "https://github.com/dmlguq456/hearting/pull/360"
claim = "Claude Code's projects/<dir> name replaces every UTF-16 unit outside [A-Za-z0-9] with '-', and a name over 200 chars is cut to 200 and suffixed with '-' plus a base-36 hash (fetched 2026-12-16, PR dated 2026-10-07)"

[[source]]
url = "https://github.com/anthropics/claude-code/issues/19972"
claim = "the upstream tracker confirms the lossy non-alphanumeric-to-hyphen encoding (search snippet; corroborates the PR above)"
```

## Answer

- **Write:** there is one path. `record()` canonicalises the agent transcript in `correlate::subagent_transcript` (correlate.rs:82-99) or `codex_rollout` (correlate.rs:238) and stores it with `to_string_lossy` (record.rs:597). `apply` fills it on start and stop (record.rs:139, 230). `glimpse hook` calls `tomlctl::record_agent` in the same process (glimpse/src/hook.rs:283), so it writes nothing of its own.
- **Read, tomlctl:** `reap` takes an mtime (record.rs:297, closure at 665), and the idle event reopens the path (record.rs:507). `agents list` and `snapshot` (tasks/snapshot.rs:124) pass the string through verbatim. `agents audit` and the run report use a `--transcripts` directory and never read this field.
- **Read, glimpse:** the stale check (app.rs:2182) and the activity tail (runtime.rs:378, then source.rs:327 and transcript.rs:86/197, which confine the tail to `claude_dir()`).
- **The encoded dir:** nothing in the tree computes it. Claude Code derives it from the session's launch cwd: every character outside `[A-Za-z0-9]` becomes `-`, and a name over 200 characters is truncated and gets a hash suffix. The encoding is lossy, and the launch cwd need not be the repo root. The writer does not need to encode anything, because `dirname(payload.transcript_path)` already is `<config>/projects/<encoded>/` (correlate.rs:82). Strip that canonical root from the canonical agent path at record.rs:597 to get `<session_id>/subagents/[workflows/<run>/]agent-<id>.jsonl`, and store it with `/` separators.
- **Resolve on read** with one shared helper exported from the tomlctl lib, which both tomlctl and glimpse call. An absolute value is legacy and is used as is. A relative value goes through these steps:
  1. Take the config dir: `CLAUDE_CONFIG_DIR`, else `~/.claude`. tomlctl has no such function, so move glimpse's `claude_dir_from` (config.rs:694) into the shared helper.
  2. Try `projects/<encode(repo root)>/<rel>`.
  3. Fall back to scanning `projects/*/` for `<session_id>/`, and cache the hit per session.
  4. Treat a miss as an unreadable transcript.
- **Watch the miss path:** glimpse marks a running agent stale on a `None` mtime (app.rs:2183). Reap and idle skip the row instead.
- **Codex rows** are rollouts under `$CODEX_HOME/sessions`, not under the Claude projects dir. They need their own base, or they stay absolute. That is a decision for the planner. glimpse already rejects tailing them, because the tail is confined to `claude_dir`.
- **Migrate:** do not bump `LAYOUT_VERSION` (layout.rs:36). That would make every tomlctl call refuse until the migration runs, and `migrate` leaves stamped repos alone (classify.rs:31). Readers that accept both forms make the rewrite optional cleanup. Add a sibling `cargo xtask migrate-transcripts <folder> [--apply]`:
  - Dry run by default, with a per-repo report.
  - Reuse `discover::repos`, and take a backup under `.git/migrate-backup/<stamp>` as `apply::back_up` does.
  - Per row: when an absolute path has the shape `…/projects/<x>/<session_id>/…`, keep the part from `<session_id>/` on. Leave any other row alone, and make the rewrite idempotent.
  - Write through a new `tomlctl::migrate_support::write_agents_store`. It has to take the store lock, because live hooks write the same file (record.rs:650), and it writes the sidecar.
  - Committed history keeps the old absolute paths.

## Findings

- **Library/API or file**: tomlctl/src/agents/record.rs:597 `record` (transcript_path assembly)
- **Source**: file:line, re-read; correlate.rs:82-99 for the root
- **Evidence-grade**: high
- **Finding**: All transcript paths have one write site. It can relativise without encoding anything, by stripping the canonical `dirname(payload.transcript_path)`.
- **Details**: `subagent_transcript_with` already computes `root = Path::new(transcript_path).parent()` and checks `canonical.starts_with(&root)`, so `canonical.strip_prefix(canonical_root)` gives `<session>/subagents/...` exactly. This also covers Workflow agents under `subagents/workflows/<run>/`, which the tracked rows show. To return the root, `subagent_transcript` has to hand back the pair (root, path), or the caller re-derives it. The idle path (record.rs:507) reads a stored value and has no payload root, so it needs the read-side resolver.
- **Counter**: a Claude Code version whose `agent_transcript_path` sits outside `dirname(transcript_path)` would already be rejected by correlate.rs:99, so this holds for every row recorded today.
- **Impact on plan / report**: change the writer in record.rs (and correlate.rs, for its signature). Update the record.rs test fixtures at lines 1294 and 1379-1389 and glimpse/tests/cli.rs:460, which assert absolute paths.

- **Library/API or file**: tomlctl/src/agents/record.rs:297,507,665; glimpse/src/app.rs:2182; glimpse/src/runtime.rs:378; glimpse/src/transcript.rs:86
- **Source**: `rg -n transcript_path tomlctl/src glimpse/src`. The tomlctl hits outside agents/ are plan/run_report.rs and agents/audit.rs, which use directory arguments, not this field.
- **Evidence-grade**: high
- **Finding**: Five read sites use the stored string as a filesystem path, and all of them need a shared resolver. The complete list is reap (×2), idle, glimpse stale and glimpse tail.
- **Details**: tasks/snapshot.rs:124 hands rows to glimpse verbatim. There are two ways to resolve: in glimpse at app.rs:2182 and runtime.rs:378, or once in the snapshot by adding a resolved field there, which keeps glimpse thin. The stale check treats an unresolvable path as stale (app.rs:2183 `None => stale.insert`). So if resolution fails, for example because glimpse runs under a different `CLAUDE_CONFIG_DIR` than the session did, every running agent shows as stale. Reap and idle silently skip such rows.
- **Counter**: if the planner instead keeps the absolute path in a git-ignored side file and only the relative path in the store, the read sites change shape but stay the same five.
- **Instances**: tomlctl/src/agents/record.rs:reap, record.rs:record (idle branch); glimpse/src/app.rs (stale deadlines), glimpse/src/runtime.rs:tail_target, glimpse/src/transcript.rs:TailState::new. Sweep: `rg -n "transcript_path"` over tomlctl/src, glimpse/src and xtask/src. Complete.
- **Impact on plan / report**: needs-plan. Put one resolver in the tomlctl lib and add the config-dir lookup to tomlctl. glimpse links the lib (glimpse/src/hook.rs:283), so it can call the same function, and both binaries need a reinstall.

- **Library/API or file**: Claude Code `~/.claude/projects/<encoded cwd>/`. No version is pinned and the encoder is not in this tree.
- **Source**: https://github.com/dmlguq456/hearting/pull/360 (fetched 2026-12-16), corroborated by anthropics/claude-code#19972 and #70674 (search snippets). Tracked rows: `-home-<user>-dev-dev-tools` ×189 under `~/.claude`, and `-home-<user>-Dev-dev-tools` ×719 under `~/.claude-work`.
- **Evidence-grade**: medium (secondary sources agree; no Anthropic doc states the rule)
- **Finding**: Re-encoding the repo root is only a best first guess. The encoding is lossy, truncates past 200 chars with a hash, and keys on the session's launch cwd, which may be a subdirectory or a linked worktree. A scan for `projects/*/<session_id>/` (session ids are UUIDs) has to be the authority.
- **Details**: The rule is `/[^a-zA-Z0-9]/g` → `-` over UTF-16 units; over 200 chars, `slice(0,200) + '-' + base36(abs(javaHash))`. This repo's own stores show two config dirs and two casings of the repo path on one machine. A reader that only encodes the root would miss the 189 rows whose recorded path is `-home-…-dev-…` if the repo now lives at `…/Dev/…`.
- **Counter**: an Anthropic doc or changelog that fixes the projects-dir naming as a stable contract would let the encoder stand alone. None was found, and this was not checked against the installed Claude Code bundle, which is absent on this machine (`~/.claude/projects` does not exist here).
- **Impact on plan / report**: the resolver tries the encoded name first and then scans by session id.

- **Library/API or file**: xtask/src/migrate/mod.rs:123 `run`; classify.rs:31; tomlctl/src/layout.rs:36,149; tomlctl/src/migrate_support.rs:72
- **Source**: file:line, re-read
- **Evidence-grade**: high
- **Finding**: The new rewrite should be a sibling `migrate-transcripts` subcommand that is dry-run first and gated on nothing. It should not be a new step of `migrate` and should not bump the layout version.
- **Details**: `migrate` is a one-shot, layout-stamped transition. A stamped repo is `migrated: true` and left alone, and bumping `LAYOUT_VERSION` makes `require_migrated` refuse all store access until the repo is migrated. xtask writes stores only through `tomlctl::migrate_support` (tasks and review writers exist, an agents writer does not), so the plan adds `write_agents_store`. That writer must lock the store as `mutate_doc_conditional` does at record.rs:650, because SubagentStart/Stop hooks can write the same file mid-run. Register the subcommand in xtask/src/main.rs:46 and USAGE, and reuse `discover::repos` and `apply::back_up`.
- **Counter**: if the planner wants old rows to stop working without migration, a layout-version bump is the right tool. The user's 2026-11-20 decision (B-06a30af5) accepts that old history keeps the absolute paths, which argues against forcing it.
- **Impact on plan / report**: needs-plan. The files are xtask/src/main.rs, a new xtask/src/migrate_transcripts.rs (or migrate/transcripts.rs), and tomlctl/src/migrate_support.rs. Update the schema doc at claude/skills/tomlctl/references/agents.md:24,175,225 to the relative form.

Coverage: read in full or in the relevant spans: tomlctl/src/agents/record.rs (1-680), correlate.rs (1-140, 226-242), xtask/src/migrate/mod.rs, xtask/src/main.rs (1-60), glimpse/src/transcript.rs (40-110, 185-215), glimpse/src/config.rs (655-712), glimpse/src/source.rs (300-345), glimpse/src/hook.rs (grep). Checks: `rg transcript_path` over tomlctl/src, glimpse/src and xtask/src; `rg projects` over the src trees (no encoder exists); counts of tracked agents.toml values (908 rows, two config dirs, two path casings, no codex rows, five empty). Ruled out: `agents audit` and the plan run report (they take `--transcripts` dirs and never read this field), `agents list` (pass-through only).
Searched: web "Claude Code ~/.claude/projects directory name encoded path replace non-alphanumeric with dash" (Brave, 2026-12-16). Fetched hearting PR #360, dated 2026-10-07, the newest source seen. I did not run Context7 because Claude Code's internal storage layout is not a documented API. Dead end: there is no local `~/.claude/projects` to check the encoding against.
