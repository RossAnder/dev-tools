Status: done — transcript file and self-edit snapshot moved to the durable run directory, agent-type failure, escalations and truncated results handled, not-run required checks become fix tasks

```toml run-note
files_touched = ["claude/skills/implement-v2-engine/references/run-milestone.md", "claude/skills/implement-v2-engine/references/drain.md"]

[[deviations]]
what = "The transcript-path file is keyed on the Workflow run id, <runs>/transcripts-<runId>.txt, not on <milestone>-<round>"
why = "<round> counts launches per session, so in a durable directory a later session's round 1 would overwrite an earlier session's file; the run id is unique and the drain already gets it from the lane check, so an abandoned run settled in a later session can now be audited"
means = "keep the transcript-path file under .implement-v2-runs/<slug>/ (no file name given)"

[[deviations]]
what = "The not-run sweep reads plan emit commit-notes (newest attempt per row) and plan emit gate-list, instead of adding checks to the attempts select"
why = "commit-notes already gives each row's newest not_run list, so an earlier round's not-run that a later attempt ran is not re-flagged; gate-list excludes the gate's own commands, as the detail asks"
means = "no means given; alternative was items list over attempts with --select checks, which returns every round's attempts"

[[tangential]]
kind = "debt"
area = "claude/skills/implement-v2-engine/references/report.md"
summary = "report.md still tells the orchestrator to pass --transcripts from <scratch>/implement-<id>-<round>-transcripts.txt; the launch now writes <runs>/transcripts-<runId>.txt"
why = "the close report's audit would find no file and record the run as not audited; report.md is held by another task in this milestone, so it was left alone"

[[tangential]]
kind = "debt"
area = "claude/skills/implement-v2-engine/references/requests.md"
summary = "requests.md's transcript audit names <scratch>/implement-<id>-<round>-transcripts.txt; the file now lives at <runs>/transcripts-<run_id>.txt"
why = "the granted-requests audit would look in the wrong place; requests.md is held by another task in this milestone"

[[checks]]
command = "grep -q '.implement-v2-runs/' claude/skills/implement-v2-engine/references/run-milestone.md"
result = "pass"

[[checks]]
command = "grep -q 'not-run' claude/skills/implement-v2-engine/references/drain.md"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"
```

## What changed

`claude/skills/implement-v2-engine/references/run-milestone.md`

- The preamble defines `<runs>`, the absolute `.implement-v2-runs/<slug>` (the same definition gate.md uses), and puts the transcript-path file and the self-edit snapshot there; other scratch files stay in `<scratch>`.
- "Snapshot a self-edited engine" now links to the rule in SKILL.md, section "Rules", and keeps only the procedure. It resolves all four v2 engines and `v2-dialogue` through the config dir's links. A snapshot is taken when any launched `files` path lies under one of them. It copies each engine's whole `references/` directory and the whole `v2-dialogue` directory into `<runs>/engine-<id>/`, never a list of named files. Every engine and dialogue reference is read from there until the commit. A later invocation reuses an existing snapshot for an uncommitted milestone. SKILL.md bodies are not read from the snapshot, citing the 2026-12-03 probe.
- Launch and record: the transcript path goes to `<runs>/transcripts-<runId>.txt`.
- What comes back: the index now includes `escalations` (`[{task, text}]`, capped, last). A truncated result is read from its output file with the Read tool, and never through a parser script. A new paragraph treats a "worker agent type not loaded" error as one launch failure.

`claude/skills/implement-v2-engine/references/drain.md`

- The preamble adds `<runs>`. Step 2 adds the index's `escalations` and the truncated-result rule. It now handles an agent-type failure as one launch failure: drain what came back, replan nothing, relaunch nothing, and report the link script and a session restart. It also has an Escalations paragraph that gives every escalation one place: a replan input, a needs_human entry or a backlog candidate.
- "Which notes you read" is summary-first: the `Status:` line, then the recorded attempt, then only the prose a decision rests on.
- New step-3 subsection "Required checks left not run". It reads `plan emit commit-notes` and `plan emit gate-list`. A `not_run` command that the repo's CLAUDE.md (or AGENTS.md) requires, and that is not a gate command, becomes a fix task before the gate: it holds the row's files, needs the row, and its accept entry is the command, as a worker reproducer when it builds. When only a person can lift the reason it was not run, it becomes a needs_human item instead.
- The step-3 transcript audit reads `<runs>/transcripts-<run_id>.txt`, using the lane check's run id.
- The step-6 replan table gains rows for the not-run required check and for an escalation.

Two sibling-held files still name the old scratch transcript path (see tangential): report.md and requests.md. They need the same path change for the close report's audit and the request audit to find the file.
