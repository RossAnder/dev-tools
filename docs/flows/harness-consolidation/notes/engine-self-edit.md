Verdict: a running `/implement-v2` freezes its carrier, every `SKILL.md` and every agent body at session start, but reads engine references, other skills' references, Workflow scripts and the installed `tomlctl` live; the snapshot (implement-v2-engine/SKILL.md:35, run-milestone.md:244-261) copies only the four engines' `references/` and `v2-dialogue`, and only when a launched row edits under those directories, so a consolidation plan must install tomlctl before any milestone whose text names new verbs (write-and-prove.md:66), put a `restart` handover before any milestone that needs an edited carrier, `SKILL.md` or agent body, and keep Workflow-script, agent-type and skill-name changes in step with the binary and the links.

```toml sources
read_at = "86f3e39f52ed4e788c854f094a322032594d8ce6"
dirty = []

[[source]]
path = "claude/skills/implement-v2-engine/SKILL.md"
line = 35
claim = "Self-edits rule: trigger on files under the four engine dirs or v2-dialogue, snapshot references, SKILL.md and agent bodies take effect next session, a later milestone that needs them runs from a fresh session"

[[source]]
path = "claude/skills/implement-v2-engine/SKILL.md"
line = 10
claim = "the engine continues to the next milestone while plan emit schedule names a pick, in the same session"

[[source]]
path = "claude/skills/implement-v2-engine/references/run-milestone.md"
line = 244
claim = "snapshot procedure: readlink each skill, same-repo prefix test, cp -r of each engine's references/ and the whole v2-dialogue dir into .implement-v2-runs/<slug>/engine-<id>/, reused on relaunch and by a later invocation"

[[source]]
path = "claude/skills/implement-v2-engine/references/run-milestone.md"
line = 261
claim = "snapshot covers references only; linked agent body (probe 2026-11-20) and linked SKILL.md (probe 2026-12-03) edits not used by the running session"

[[source]]
path = "claude/skills/plan-v2-engine/references/write-and-prove.md"
line = 66
claim = "plan-side rule: rows editing engine references, agent bodies or Workflow scripts go in a milestone after the one whose external gate installs the binary, with --after"

[[source]]
path = "claude/commands/implement-v2.md"
line = 28
claim = "carrier pre-flight step 3 refuses an installed tomlctl lacking any required capability; step 6 requires plan-worker-lite/deep and verification agent types loaded at session start"

[[source]]
path = "claude/workflows/implement-v2-milestone.js"
line = 39
claim = "the Workflow maps executor lite/deep to agentType plan-worker-lite/plan-worker-deep and its prompt names tomlctl plan view and tasks show (lines 200-201)"

[[source]]
path = "claude/skills/implement-v2-engine/references/gate.md"
line = 22
claim = "installs are held commands run in a second directory after the gate's first run passes; cargo xtask install moves the running binary aside (line 23)"

[[source]]
path = "claude/skills/implement-v2-engine/references/finish-reentry.md"
line = 29
claim = "handover reason restart exists, e.g. Restart the Claude Code session after the milestone commit"

[[source]]
path = "claude/skills/implement-v2-engine/references/run-milestone.md"
line = 114
claim = "a handover whose blocks names a task withholds it from launch-args until done"

[[source]]
path = "CLAUDE.md"
line = 17
claim = "edits to linked agent or SKILL.md bodies do not reach a running session even when re-invoked (probe 2026-12-03, Claude Code 2.1.335); on-demand references are live"

[[source]]
path = "CLAUDE.md"
line = 15
claim = "a milestone's own edit to .claude/gates.toml applies from the next milestone"

[[source]]
path = ".claude/flows/v2-usage-audit-gaps/plan.toml"
line = 523
claim = "probe 2026-11-20: a marker added to linked claude/agents/verification.md was ignored by a same-session dispatch"

[[source]]
path = "docs/ideas/plan-v2-probes.md"
line = 474
claim = "2026-11-09: newly linked agents reached an already-running session without a restart (additions, not edits)"

[[source]]
path = "docs/flows/v2-usage-audit-gaps/notes/visual-and-self-edit.md"
line = 125
claim = "open question, still unprobed: is a saved Workflow script re-read at each launch"
```

## Answer

**Read during a milestone.** Frozen at session start: the carrier `claude/commands/implement-v2.md`, every invoked `SKILL.md` body (`implement-v2-engine`, `tomlctl`, `v2-dialogue`, `commit-conventions`, `backlog-capture`, `ui-capture`) and every agent body (`plan-worker-lite`/`-deep`, `verification`, `ui-inspector`, the review agents of a reproduce check) (SKILL.md:35, run-milestone.md:261, CLAUDE.md:17). Read live, at the moment a step opens them: the engine's `references/*.md`, the other engines' references it links to (plan-v2-engine `write-and-prove.md`, `open-and-challenge.md`), `v2-dialogue`'s references, the `tomlctl` skill's references (`plan.md`, `gates-config.md`) and those of every other skill. Found by name at each launch: the Workflow scripts `implement-v2-milestone.js`, `implement-v2-visual.js` and `review-v2.js`; whether a mid-session edit is picked up at the next launch is unprobed. Called throughout, by the orchestrator, the workers' `plan task-check` and the gate's `run-list`: the installed `tomlctl`. It changes only when a held `cargo xtask install tomlctl` runs after a passing gate (gate.md:22-23). `.claude/gates.toml` changes take effect from the next milestone (CLAUDE.md:15). On this machine every config-dir entry is a symlink into the repo, so any edit reaches the disk path the session reads at once.

**What the snapshot covers.** It fires only when a launched row's `files` lie under `implement-v2-engine`, `plan-v2-engine`, `review-v2-engine`, `apply-v2-engine` or `v2-dialogue`, resolved through `readlink` and limited to the same repository. It then copies every engine's `references/` directory and the whole `v2-dialogue` directory into `.implement-v2-runs/<slug>/engine-<id>/`. Those copies are read until the milestone's commit and reused by relaunches and later invocations (run-milestone.md:252-259). It does not cover `SKILL.md` bodies, agent bodies or the carrier, since the rule holds those frozen. It also does not cover Workflow scripts, the `tomlctl` skill references, the references of other skills, `gates.toml` or the binary. A row that edits only `claude/workflows/`, `claude/agents/`, `claude/commands/` or `claude/skills/tomlctl/` takes no snapshot.

**What this forces.** (1) Order: the tomlctl changes, plus their install as a held gate command, go in an earlier milestone. Every milestone whose engine text, agent body, Workflow script or carrier capability list names a new verb, flag or capability comes after it with `--after` (write-and-prove.md:66). (2) Session break: the engine moves on to the next milestone in the same session (SKILL.md:10). A milestone that depends on an edited carrier, `SKILL.md` or agent body therefore needs a `restart` handover whose `blocks` names its tasks, or it is run from a fresh session with `--milestone`. (3) Content: inside a self-editing milestone, the workers and the orchestrator run the old bodies against the old binary. Each edited file must still work with the binary that is installed while it runs, and with the bodies that run beside it. (4) Renames: a skill rename (dropping the `v2` names) or an agent-type rename touches more than the files. The snapshot's skill-name list, the Workflow's `agentType` map (implement-v2-milestone.js:39-40), the carrier's pre-flight step 6 and the config-dir links must move in one milestone. A relink and a restart follow it.

## Findings

- **Library/API or file**: claude/skills/implement-v2-engine/references/run-milestone.md:244-261 ("Snapshot a self-edited engine") with SKILL.md:35 (rule 9)
- **Source**: run-milestone.md:249-259 read at HEAD 86f3e39f
- **Evidence-grade**: high
- **Finding**: The snapshot covers only `references/` of the four engines and the whole `v2-dialogue` dir. It fires only on rows under those five directories, so a consolidation milestone that renames, moves or rewrites any other harness file gets no protection from it.
- **Details**: The trigger is a prefix test on the `readlink -f` of `${CLAUDE_CONFIG_DIR:-$HOME/.claude}/skills/<name>` for the five hard-coded names. A plan that renames those skills breaks the name list and the link the loop resolves, and the loop then prints nothing for a missing link. Once that happens no snapshot is taken, even when the renamed engine is the one being edited. The `tomlctl` skill references, which the engine reads for every flag table, stay uncovered.
- **Counter**: If the consolidation plan never edits engine references while running under the same engine (for example, every rewrite lands in one final milestone after which the flow ends), the gap never bites.
- **Impact on plan / report**: Put engine-reference rewrites and skill renames in a milestone of their own, after the binary they name is installed, and after every milestone that still needs the old text. Rename the snapshot's skill-name list in the same milestone as the rename, or run that milestone with no later milestone in the same session.

- **Library/API or file**: claude/skills/plan-v2-engine/references/write-and-prove.md:66 (Self-edits) with claude/commands/implement-v2.md:28 (pre-flight step 3)
- **Source**: write-and-prove.md:66; implement-v2.md:28; gate.md:22-23
- **Evidence-grade**: high
- **Finding**: Any milestone whose edited text names a tomlctl verb, flag or capability that does not yet exist must come after the milestone whose gate installs that binary, with `--after`. A carrier capability-list edit must also wait for its binary.
- **Details**: The carrier's `tomlctl capabilities --require ...` list is checked at pre-flight against the installed binary. Workers run `tomlctl plan task-check`, `plan view` and `tasks show` (implement-v2-milestone.js:200-201), and the gate runs `tomlctl gate run-list`. An install is a held command, run only after the gate's first directory passes (gate.md:22), and `cargo xtask install` moves the running binary aside (gate.md:23). The new binary is therefore live from the next milestone in the same session, while the frozen carrier does not re-run its pre-flight.
- **Counter**: If consolidation removes verbs instead of adding them, and the old binary still has every verb the new text names, the ordering constraint is not needed. A removal needs the reverse order: first remove the text that names the verb, then remove the verb.
- **Impact on plan / report**: Order the milestones as tomlctl changes plus install first, then harness text. For verb removals, use the reverse order: text first, then tomlctl.

- **Library/API or file**: claude/skills/implement-v2-engine/SKILL.md:35 and :10; claude/skills/implement-v2-engine/references/run-milestone.md:114
- **Source**: SKILL.md:35 ("a later milestone that needs it is run from a fresh session"), SKILL.md:10 (continues to the next milestone), finish-reentry.md:29 (`reason = "restart"`), run-milestone.md:114 (`blocks` withholds tasks)
- **Evidence-grade**: high
- **Finding**: The rule requires a fresh session for a milestone that depends on an edited `SKILL.md`, agent body or carrier. The engine auto-continues, though, so the plan itself must hold the break, as a `restart` handover whose `blocks` names the dependent milestone's tasks. needs-plan
- **Details**: Agent types also load at session start (implement-v2.md step 6). A renamed or new worker agent type is therefore unavailable to the same session's Workflow, which then fails every task with "worker agent type not loaded" (run-milestone.md:303). That applies even though plan-v2-probes.md:474 recorded newly linked agents reaching a running session on 2026-11-09.
- **Counter**: If the user always runs each milestone with `--milestone` from a new session, the handover is redundant, but nothing in the engine enforces that.
- **Impact on plan / report**: Each milestone that edits a carrier, `SKILL.md` or agent body, or renames one, ends with a `restart` handover (plus a relink step when names change) that blocks the next milestone's tasks.

- **Library/API or file**: claude/workflows/implement-v2-milestone.js:39-40 (`WORKERS` agentType map), claude/skills/implement-v2-engine/SKILL.md:29 (rule 3, one launch per round)
- **Source**: docs/flows/v2-usage-audit-gaps/notes/visual-and-self-edit.md:125 (open question); no later probe found by a search of `docs/` and `claude/` for "Workflow script" alongside edit, reload or re-read
- **Evidence-grade**: low. Hypothesis: the Workflow tool reads the script file at each `Workflow({name})` call. Settle it with one attended probe: add a marker to a linked script's `meta`, then launch it with empty args twice, once before the edit and once after, in one session.
- **Finding**: Workflow scripts are not snapshotted. If a script is re-read per launch, a milestone that edits `implement-v2-milestone.js` can see its drain relaunch run the half-edited script, against launch-args emitted by the old binary.
- **Details**: The script validates the args shape (run-milestone.md:242) and maps executors to agent types. A same-milestone edit to the args contract or to `agentType` would make the relaunch refuse the launch, or start agent types the session never loaded.
- **Counter**: If the Workflow tool caches the script for the session, a script edit is frozen like an agent body and needs only the restart handover.
- **Impact on plan / report**: Keep Workflow-script edits in a milestone whose own tasks do not depend on the edited contract, ideally the last milestone before a restart, and keep the args shape compatible with the installed `plan emit launch-args`.

- **Library/API or file**: CLAUDE.md:17 versus docs/ideas/plan-v2-probes.md:474 and docs/flows/v2-usage-audit-gaps/notes/visual-and-self-edit.md (docs fetched 2026-11-20)
- **Source**: CLAUDE.md:17 (probe 2026-12-03, Claude Code 2.1.335); .claude/flows/v2-usage-audit-gaps/plan.toml:523 (probe 2026-11-20); `ls -la ~/.claude/{skills,agents,workflows,commands}/...` shows symlinks into this repo
- **Evidence-grade**: medium
- **Finding**: The "frozen at session start" premise rests on two Windows probes of junction- and symlink-linked files. The official docs say skill and agent edits hot-reload, and this machine now runs Linux symlinks, which the probes did not cover.
- **Details**: If Linux symlinks do hot-reload, then edited agent bodies and `SKILL.md` bodies go live mid-milestone. That would make them the same hazard the snapshot guards against for references, and the snapshot does not cover them.
- **Counter**: A same-session probe on this Linux install (put a marker in a linked agent body, then dispatch) that shows the edit ignored confirms the current rule as written.
- **Impact on plan / report**: Order milestones so either behaviour is safe: each harness-text edit sits in a milestone whose own workers and orchestrator do not depend on the edited text, and a restart comes before any milestone that does.

Coverage: read in full implement-v2-engine SKILL.md (rules and step table), run-milestone.md:236-275, claude/commands/implement-v2.md, write-and-prove.md:66, gate.md:22-23, finish-reentry.md:15-45, docs/flows/v2-usage-audit-gaps/notes/visual-and-self-edit.md, docs/ideas/plan-v2-probes.md:55-75 and :455-490. Searched rg for self-edit, snapshot, fresh session and next session across the engines, for Workflow-script reload across docs and claude, and for tomlctl handover `blocks`. Checked the config-dir links with `ls -la`. Ruled out: worker agent bodies pointing at an on-demand procedure file (both are self-contained, so there is no live reference); gates.toml as a hazard inside a milestone (it is documented as applying from the next milestone). Ran no probe, since each one needs an attended session or a write to a linked file.
