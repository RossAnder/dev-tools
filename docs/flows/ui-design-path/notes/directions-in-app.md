Verdict: Yes on all three stacks: build each direction in its own detached worktree outside the repo, which `tomlctl gate base add --at` already makes (claude/skills/tomlctl/references/gate.md:349); the project must supply a capture command that reaches the surface, and web also needs its own copy of `node_modules`, not a link.

```toml sources
read_at = "0f5da302a2a4502c2d8dc624ae134dfcbf22b042"
dirty = ["docs/flows/ui-design-path/brief.md"]

[[source]]
path = ".implement-runs/ui-path-trial-2026-12/learnings.md"
line = 23
claim = "The trial built two directions in the real page, in a throwaway worktree (machine-local file)"

[[source]]
path = ".implement-runs/ui-path-trial-2026-12/learnings.md"
line = 63
claim = "The best version was a merge of directions, so the pick is not the end of design"

[[source]]
path = ".implement-runs/ui-path-trial-2026-12/evidence/redesign.patch"
claim = "The trial's kept output: 1,590 lines, 64 KB, final version only, no trace of the switch"

[[source]]
path = ".implement-runs/ui-path-trial-2026-12/evidence/before-after.html"
claim = "A 1.6 MB self-contained comparison page with embedded PNGs"

[[source]]
path = "claude/skills/tomlctl/references/gate.md"
line = 349
claim = "gate base add takes --at, --link and --copy; --link is for directories, --copy for files; nothing is installed"

[[source]]
path = "claude/skills/plan-engine/references/ui-layout.md"
line = 5
claim = "Today nothing in the layout step is delegated; lines 25 and 35 ask for standalone HTML mocks and an Artifact page"

[[source]]
path = "claude/skills/plan-engine/SKILL.md"
line = 28
claim = "Planning writes scratch files outside the repo without a prompt, and scratch does not outlive the session"

[[source]]
path = "claude/skills/plan-engine/references/open-and-challenge.md"
line = 177
claim = "The fan-out check compares config, HEAD, status, tracked diff and untracked digests"

[[source]]
path = "claude/agents/plan-worker-deep.md"
line = 199
claim = "A worker makes no git writes and no worktree; line 212 limits file changes to Edit and Write"

[[source]]
path = "claude/skills/ui-capture/SKILL.md"
line = 38
claim = "A capture command should tolerate concurrent runs, write only under --out and bind no fixed port"

[[source]]
path = "glimpse/src/runtime.rs"
line = 257
claim = "A terminal UI here already renders one frame as plain text at a set size, behind --once"

[[source]]
url = "https://code.claude.com/docs/en/worktrees.md"
claim = "Agent worktree isolation branches from the remote default branch unless worktree.baseRef is head, sits under .claude/worktrees, and checks out tracked files only"

[[source]]
url = "https://code.claude.com/docs/en/workflows.md"
claim = "A Workflow has no mid-run user input and no file or shell access of its own; its agents do the work"
```

## Answer

- **Where.** One detached worktree per direction, at `<scratch>/<option>`, made from HEAD by the orchestrator. The main tree's files, HEAD and status stay as they were; only git's worktree list changes. Uncommitted work in the main tree is not in it.
- **Who.** A new one-shot builder agent with Edit and Write, one per direction, given the brief, the must-haves, the design document and its tree. A Workflow can run builders side by side and then a fresh critic. The orchestrator makes and removes the trees and asks the user. No current agent fits: plan workers need approved rows and the main tree.
- **Switching.** The tree is the switch. The trial instead flipped a `VARIANT` constant in one page and captured twice; that works for one builder but mixes both designs in one file, and the switch must be stripped out later.
- **Project needs, all stacks.** A capture command that takes its root from its own location, uses fixtures, tolerates parallel runs, and has states for this surface.
- **Web.** Also a real copy of `node_modules`. **QML.** Nothing to install, but fakes for each surface's data. **Terminal.** A build per tree, then a text frame.
- **To the user.** One self-contained HTML file: PNGs embedded, text grids in `<pre>`, current page beside each direction, the critic's words, opened in the browser.
- **Kept for later.** A patch, the captures and the critic's notes per direction, saved before the trees go. The builder starts from the winner and may take from the others. Applying a patch needs a new worker permission.

## Findings

- **Library/API or file**: `claude/skills/tomlctl/references/gate.md:349`, `gate base add` / `gate base remove`
- **Source**: the reference, lines 336 to 430; a run in a scratch repository: `add --at <dir> --link web/node_modules` exit 0, then edits in the tree, then `fanout-check.sh check` exit 0, then `remove` with the link's target intact
- **Evidence-grade**: high
- **Finding**: The worktree step needs no new verb, and it passes the plan engine's own fan-out check.
- **Details**: Give `--at`, or a `--name` of its own. The unnamed default tree is shared with gate base reruns and is reset on reuse. The verb links directories and copies single files only, so a copied dependency directory is a separate step or a new flag.
- **Counter**: A repository whose git config or hooks act on `worktree add` could change something the check compares; only a minimal repository was tried.
- **Impact on plan / report**: Reuse this verb. Consider one flag that copies a directory.

- **Library/API or file**: the private web project's capture command (node, Vite, Playwright)
- **Source**: runs on an export of its HEAD in scratch, 2026-12-23
- **Evidence-grade**: high
- **Finding**: A web direction costs about 290 MB and a few seconds, and two trees can capture at once.
- **Details**: Tracked files are 79 MB and took 0.3 s to export; `node_modules` is about 211 MB and took 0.5 s to copy. With no `node_modules` the capture fails at once. With it, one state took 3.9 s, seven took 4.8 s, and two trees capturing two states each at the same time took 4.2 s in all, with identical images. It starts its own server on a free port and answers from fixtures, so it needs no database and no `.env`. The browser comes from the user's cache.
- **Counter**: These were exports, not registered worktrees, on a fast disk and a memory-backed scratch; a cold install or a slow disk would cost more.
- **Impact on plan / report**: Cost is no reason to limit directions to one tree. Scratch here is 16 GB of memory-backed space, so remove trees promptly.

- **Library/API or file**: `claude/skills/tomlctl/references/gate.md:352`, `--link` for `node_modules`
- **Source**: a capture through a symlinked copy, then a listing of files newer than the run; `git add -AN` and `git diff HEAD` in the scratch repository
- **Evidence-grade**: high
- **Finding**: Do not link `node_modules` into a direction's tree: captures write through the link, and the link ends up in the saved patch.
- **Details**: The capture worked, but Vite wrote `.vite` and `.vite-temp` into the link's target, which would be the main tree's dependencies and could disturb a dev server running there. The ignore pattern `node_modules/`, with its trailing slash, matches directories only, so git reports the symlink as a new file. The private web project's pattern has that slash.
- **Counter**: A project that sets Vite's cache directory elsewhere and ignores the path without the slash would avoid both.
- **Impact on plan / report**: Copy dependencies for web, and build each patch from an explicit list of source paths.

- **Library/API or file**: the private QML project's capture command (qmltestrunner, offscreen)
- **Source**: runs on an export of its HEAD in scratch; its capture suite, install link and agent rules
- **Evidence-grade**: high
- **Finding**: QML needs no dependencies or build, but its states cover one surface today, so any other surface needs fixture work first.
- **Details**: The export is 18 MB. One state took 3.8 s and all 33 took 85.5 s, so capture only the surface's states. The script takes its root from its own path, and an edit made in a second copy showed in that copy's image. States exist for the media card only. Fakes for many other services exist under its tests, and stand-ins for the shell module cover suites that need it. Offscreen rendering leaves pictures blank. The user's live shell loads the main tree and reloads on a content change, so building directions there would change the running desktop.
- **Counter**: A surface that depends on real windowing, layer placement or images cannot be judged from this capture, whatever fakes it gets.
- **Impact on plan / report**: A separate tree is required for QML, not just tidy. The QML proof should pick a surface with states, or plan a task that adds them before directions.

- **Library/API or file**: `glimpse/src/runtime.rs:257`, `render_once`
- **Source**: the function and the `--once`, `--size` and `--snapshot` flags in `glimpse/src/cli.rs:32`
- **Evidence-grade**: medium
- **Finding**: A terminal direction can be captured as text from the real renderer, and the main cost is a compile per tree.
- **Details**: The frame comes from a ratatui `TestBackend` and is plain text, which fits the capture contract's `<state>.txt`. This repository's own capture declaration covers only the skill's fixtures, so a small wrapper must map states to snapshots. Text drops colour and weight, so differences in those do not show.
- **Counter**: The build was not run: a cold build of one tree with its own target directory would settle the cost.
- **Impact on plan / report**: Sharing one target directory saves compiling but makes builders queue on its lock. Decide this when a terminal surface is first planned.

- **Library/API or file**: `claude/skills/plan-engine/references/ui-layout.md:5`
- **Source**: that file, lines 5, 25 and 35; `claude/agents/plan-worker-deep.md:199`; the two Claude Code pages above, fetched 2026-12-23
- **Evidence-grade**: high
- **Finding**: Planning may already write anywhere in scratch, but no rule or agent covers building app code before approval. `needs-plan`
- **Details**: The layout step delegates nothing and writes HTML mocks. Built-in agent isolation is a poor fit: by default it starts from the remote's default branch, so it can miss unpushed commits, and it brings no ignored files unless the project lists them. A Workflow cannot ask the user, so it must end before the pick. Whether an agent's edits in scratch prompt under every permission mode was not tested.
- **Counter**: Setting `worktree.baseRef` to `head` and listing dependencies in `.worktreeinclude` would remove two of the objections, at the cost of per-project settings.
- **Impact on plan / report**: Add one builder agent and one saved Workflow (build, capture, critique), and rewrite section 2 of the layout step. Keep HTML mocks only where no app exists.

- **Library/API or file**: `claude/agents/plan-worker-deep.md:212`, `claude/agents/plan-worker-lite.md:216`
- **Source**: both files; the trial's patch; `git apply --check` of a saved patch, exit 0 in the scratch repository
- **Evidence-grade**: medium
- **Finding**: The winner can be a real starting point, but a worker may only read its patch today, not apply it.
- **Details**: Workers change files with Edit and Write only. The trial's final patch was 64 KB over 15 files, specs included, and the second pass rewrote much of the page, so a direction is a start, not finished work. A patch can go stale, which `git apply --check` shows and a premise can hold. Scratch ends with the session, so save under the flow's `design/` folder, which is committed, or under an ignored run folder, which is local.
- **Counter**: If builders prefer to rewrite from the pictures and the patch as reading matter, no permission is needed.
- **Impact on plan / report**: Decide two things: whether a worker may apply the one patch its task names, limited to files it holds, and whether losing directions are committed or kept local.

Coverage: read in full the trial's learnings, surface brief, page builder and capture wrapper, `ui-layout.md`, the plan engine's SKILL.md, the `ui-capture` SKILL.md, the QML capture script and the `gate base` reference; read in part the redesign patch, critic report, web capture script, QML capture suite, `gate/base.rs`, `visual.md`, the worker agents and the trial session's record, which is the source for the `VARIANT` switch. Ran captures on exports of both private projects in scratch, since removed; nothing was written to either project. Not run: a real worktree of either project, a clean dependency install, a terminal build. Ruled out: building in the main tree (it disturbs other work and, for QML, the live desktop); a runtime switch by URL or environment, which needs app code that must later be removed.
Searched: code.claude.com `llms.txt`, `worktrees.md` and `workflows.md`, all fetched 2026-12-23 and carrying no page date. No dead ends.
