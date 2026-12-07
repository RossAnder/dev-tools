Status: done — drain, request rules, report and run-milestone now describe the task-check call, the declared-config writes and tool-recorded check outcomes

```toml run-note
files_touched = [
  "claude/skills/implement-v2-engine/references/drain.md",
  "claude/skills/implement-v2-engine/references/requests.md",
  "claude/skills/implement-v2-engine/references/report.md",
  "claude/skills/implement-v2-engine/references/run-milestone.md",
]

[[deviations]]
what = "report.md's reconcile row in the stored-text table gains the line form `task <n>: returned done with a failed check: <command>`"
why = "drain.md now mints that reconcile line, and the report's table enumerates every stored reconcile text; leaving it out would make the two files disagree. Alternative weighed: keep the form only in drain.md, at the cost of an incomplete table"
means = "detail: change nothing else in these files"

[[deviations]]
what = "The done-row-with-failed-check rule reads the attempt's `checks` (where `plan run notes` maps fail and timeout to `fail`) rather than result.json directly, and sits as a new subsection after the attempts are recorded"
why = "plan-run.md says attempt checks come from result.json when it exists, so the attempt is the recorded result in store form and needs no file read; placing it after the attempts keeps the drain's rule that nothing but step 4's resets writes before the lane check. Alternative weighed: Read result.json per task, which duplicates what the verb already folds"
means = ""

[[checks]]
command = "grep -q 'task-check' claude/skills/implement-v2-engine/references/drain.md && grep -q 'gates.toml' claude/skills/implement-v2-engine/references/requests.md"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"

[[checks]]
command = "tomlctl plan task-check --slug v2-verify-early --task 23"
result = "pass"
```

## What changed

- `drain.md`: "The attempts" now says an attempt's checks come from the task-check `result.json` (pass/fixed/flaky as pass, fail/timeout as fail, noise/not_run as not-run), falling back to the note. New subsection "Done rows whose check failed": a `done` attempt holding a `fail` check is set `failed` with `tomlctl tasks update --status failed --agent <agent>`, goes to the replan, and gets a reconcile line naming the check; not-run and noise are left to the gate list's task tier. "Required checks left not run" now also reads a CLAUDE.md/AGENTS.md-required command as not run when a row with a task-check result holds no check with that command, and says a command `.claude/gates.toml` declares needs nothing since the task tier carries it. The audit allows the `tomlctl plan task-check` call and a narrowed test on any stack (vitest, jest, bun test, pytest, dotnet test, cargo), still flags a whole-suite run, and its closing sentence now says the record keeps every row while the printed report gives a count of allowed commands and lists only breaches.
- `requests.md`: the writes-item denial list excepts `.claude/ui-capture.toml`, `.claude/generated.toml` and `.claude/gates.toml` from the sidecar refusal, with the grant's copy refreshing the sidecar; the orchestrator never hand-writes such a config after a park.
- `report.md`: For the record prints allowed audit commands as one count; breaches print one line each under Needs you; the store keeps every entry. Reconcile row gains the done-with-failed-check form.
- `run-milestone.md`: the launch step names the worker's one check call; the transcript-dir line says the audit allows it; the premises sentence "tomlctl never runs a stored command" is restated as the overarching stance (executes only run-directory scripts from the plan's checks and gates.toml forms, no stored command elsewhere, a premise included).

Every fenced tomlctl command uses single-token placeholders; the commands were tried against this flow's store (`items list --array attempt` with two `--where` and `--select task,checks`).
