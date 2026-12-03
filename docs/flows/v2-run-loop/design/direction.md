# Direction

## Overarching

Make a v2 run cheap, truthful and easy to talk to, by giving every routine run-loop step a deterministic owner and every exchange with the user one shape. The work optimises for three things, in this order: a run never records or claims more than happened; a run spends no gate time, procedure text or user attention it does not need; and the user meets the same question and report shapes in every engine. It gives up a smaller diff: gate plumbing moves into its own tomlctl module and a new `tomlctl gate` family rather than being patched where it sits, and every engine reference is edited for the question rule even where the old text worked.

Every task stays consistent with these expectations:

- A verb owns any step the orchestrator used to improvise (narrowing a gate, building the base tree, reaping processes, recording apply picks, finding where a run stands). Engine prose names the verb and stops describing the mechanics.
- Nothing the store records can claim more than ran: a narrow gate run is recorded as narrow and never reads as the milestone's gate, and a commit body says only what the run records say.
- Questions follow the `v2-dialogue` skill: a pick among known alternatives is a picker of 2–4 options with the recommended one first and a safe leave-it option; an open question is plain chat; the picked label is the default reason. Reports open with what happened and what the user must do.
- Windows is the primary platform: anything that touches processes, paths or line endings is written and tested for Git Bash on Windows first, with POSIX kept working.
- Stored shapes other readers depend on (the report kinds glimpse reads, existing gate rows, existing store files) keep reading: new fields are optional and absent on old rows.
- No task adds behaviour beyond the decisions recorded for it.

## Milestone A

Lands every tomlctl change the harness will name, the ui-capture script fixes and the question-guard plugin's files, then reinstalls tomlctl. Its tasks build verbs and fields with tests and reference docs; none edits an engine skill, agent body, carrier or Workflow script, because those may only name verbs the installed binary has. Each new verb or field is documented in the `tomlctl` skill reference that owns its group in the same task, so the dispatch tests stay green; capability names are registered once, by the last task. The plugin is built and tested here and installed at the end of B, after the engines ask questions the guard accepts.

## Milestone B

Moves the harness onto A's verbs and onto the question and report rule. Each task owns a group of files and applies every decision that lands in them: its content changes, and the `v2-dialogue` rule at each question or report site in those files, using the site list in `notes/questions-reports.md`. The `v2-dialogue` skill is written first and every other task cites it rather than restating it. Text is changed in place; nothing is split or moved between files here, because milestone C does that once the text has settled.

## Milestone C

Cuts per-run procedure by branch without changing what any step does: the tomlctl skill's lookup tables, plan-v2's Prove and cold read, and implement-v2's gate fix path, drain Replan and Re-entry move into references read only on their branch. Moved text moves verbatim except for the links and index lines a move requires, and every anchor that pointed into a moved section is updated. The milestone ends by recording before and after character counts per run path.
