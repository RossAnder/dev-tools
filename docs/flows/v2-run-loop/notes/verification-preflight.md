Verdict: All four hold. R7: `extract.sh` (claude/agents/verification.md:50-74) knows no .NET output, and the Haiku agent follows Step 5's stop (verification.md:191) over the trailing keep_going clause (:199). R8: the Workflow turns a missing agent type into one `error` row per task (claude/workflows/implement-v2-milestone.js:245-250,298-303), and the carrier's pre-flight (claude/commands/implement-v2.md:26-34) checks every tool but no agent type. R12: a worker may never write under `.claude/` (plan-worker-lite.md:182), while plan-v2 gives a UI milestone's task `.claude/ui-capture.toml` to declare, and a worker's question wait has a fixed cap of about 11 min (plan-worker-lite.md:59). R9: six sites read `CLAUDE.md` by name, and only apply-v2-engine/SKILL.md:190 falls back to `AGENTS.md`.

## Answer

- **R7, the parse.** The audit's evidence repo runs `dotnet test --solution ...` in **Microsoft.Testing.Platform (MTP) mode**, not VSTest. MTP prints a `failed <FQN>(<theory args>) (<dur>)` line per failed test, starting at column 0 in lower case, then a `Test run summary: Failed!` block made of `total:`, `failed:`, `succeeded:` and `skipped:` lines, and exits with code 2. Classic VSTest prints `  Failed <name> [<dur>]` and a `Failed!  - Failed: n, Passed: n, ...` line. No `extract.sh` pattern matches either format. I ran it on both fixtures and got `SUMMARY: none`, `FAILED_COUNT: 0` and `PASSED_ANY: no` each time. The orchestrator's own logs show the same output. The outcome is still correct, because Step 3 reads it from `EXIT=`. What gets lost is the summary, `failed_ids`, the `.ids` file (so `plan run gate` keeps no ids) and any narrow rerun, which is skipped when `FAILED_COUNT` is 0 (verification.md:183).
- **R7, keep_going.** The rule exists. Step 5 says to stop on a fail (:191), the keep_going exception comes after it (:199), and Hard rules say "skip commands except via Step 5's stop" (:209). The Haiku run for gate B-0-1 stopped after the failed `dotnet test` and never ran `dotnet format` or `az bicep`. The next two dispatches repeated "keep_going is true: run all four commands even when an earlier one fails" in the prompt prose, and both ran every command. So the fix belongs in the agent: test keep_going first in Step 5, or have Step 0 write a `keep_going` flag file that a script reads to print `NEXT`/`STOP`. Rewording gate.md alone would not fix it.
- **R8.** At the time of failure the session's own `agent_listing_delta` had already left out `plan-worker-lite`, `plan-worker-deep`, `verification` and every `review-*` and `research-*` agent. The listing ran alphabetically and stopped after `plan-review-lead`, even though `~/.claude/agents/` had linked all of them since 2026-11-10. Other sessions in the same repo listed them all. So the orchestrator could see the gap before launch. Two checks would catch it. First, a carrier pre-flight item (claude/commands/implement-v2.md:26-34) that stops when `plan-worker-lite`, `plan-worker-deep` or `verification` is missing from the Agent tool's available types, and names the link script plus a session restart. Second, inside the Workflow, a `thrown` message matching `agent type '...' not found` should stop new starts and return one index-level error. Right now `caught` (:245-250) turns it into one `error` row per task, and the pool keeps starting siblings. The code does not show why the listing was cut off. Comparing the agent listing against `~/.claude/agents` at session start would settle it.
- **R12.** The two parks have two different causes. (a) A **protected write**. The worker rule "No file writes under `.claude/`" (plan-worker-lite.md:182, plan-worker-deep.md:178) conflicts with plan-v2's "the first UI milestone declares .claude/ui-capture.toml" (open-and-challenge.md:46). Strapi task 47 parked because nobody had written that file. No request item can grant it, since `plan request` grants only widen `files` (plan-worker-lite.md:66-72) and the Write ban still applies. One option is a request item that carries the staged content, which the orchestrator writes when it rules the request: requests.md already has the worker wait for `ruled` (:15). The other is for plan check to give `.claude/**` paths in a row's `files` to the orchestrator. (b) **Parked before the answer.** The worker waits at most 4 × 170 s, about 11 min (plan-worker-lite.md:59-60). questions.md:15 says "one Bash call of at most 600 seconds", which disagrees with that. The picker has no timeout (questions.md:50), so a user who answers late always gets a park and a relaunch. To make the worker wait, end the wait on a signal from the orchestrator rather than a fixed timer: the question reaching `handled`, or a release status the orchestrator writes when it gives up. Keep a much larger safety cap.
- **R9.** These sites read `CLAUDE.md` by name with no fallback to `AGENTS.md`: review-surveyor.md:33 (an `omitClaudeMd` agent, so the file read is its only source and the CONSTRAINTS fence comes out empty), survey.md:98, implement-v2.md:32 (the hooksPath pre-flight), gate.md:45 (`transient:`), apply-v2-engine/SKILL.md:115,124,126 (resolving fix-milestone gates, so a project with only an AGENTS.md gets "no test command resolves") and optimise-v2.md:72-74. The main session loads `AGENTS.md` as Project memory (it appears in the mat session's context), so the workers' prose rules that say "project's CLAUDE.md" (plan-worker-*.md:83,87) still reach the content and need no change.

## Findings

- **Library/API or file**: claude/agents/verification.md:50-74 `extract.sh`
- **Source**: scratch fixtures run through the extracted `extract.sh` printed `SUMMARY: none` / `FAILED_COUNT: 0` for both; apf session 3ed80b78 verification subagent printed `SUMMARY: none ... FAILED_COUNT: 0` over a log ending `Test run summary: Failed! total: 619 failed: 3`; Context7 /microsoft/testfx (terminal reporter, `failed (try 1) MyTest`, summary block)
- **Evidence-grade**: high
- **Finding**: extract.sh has no MTP or VSTest summary/id patterns; add them so `.NET` gates keep failed ids and can rerun narrowly.
- **Details**: MTP: summary `^Test run summary:` plus the `^ +(total|failed|succeeded|skipped): [0-9]+` lines; ids from `^failed (\(try [0-9]+\) )?(.+) \([^()]*\)$` (strip only the trailing duration, since theory args contain parens and spaces); PASSED_ANY must also accept `succeeded: [1-9]`. VSTest: summary `^(Passed|Failed)! +- Failed:`; ids from `^ +Failed (.+) \[[^]]*\]$`. verification.md:39 needs a rerun form for dotnet (MTP `--filter-method` per id is the likely candidate; unverified against xUnit v3 theory names).
- **Counter**: A project whose `dotnet test` passes `--report-trx` or a non-default `--output` changes the line shapes; the VSTest line shape is graded medium (community parser and Context7 RFC examples, no official format page found).
- **Impact on plan / report**: one edit to verification.md (extract.sh + the rerun paragraph); the `plan run gate --blocks` reader already takes ids from the `.ids` file.

- **Library/API or file**: claude/agents/verification.md:191,199,209 Step 5 / Hard rules
- **Source**: apf 3ed80b78 subagent agent-aa1806edc0d35bb31 (gate-B-0-1, prompt `keep_going: true`) stopped after c2; agents a82a1d23914dd0cce and a37d1bc0488ae6160, whose prompts restate keep_going in prose, ran all four
- **Evidence-grade**: high
- **Finding**: keep_going is written as an exception after the stop rule and the Hard rule names only "Step 5's stop"; the Haiku agent stops. Make keep_going the first branch of Step 5 and of the Hard rule, or mechanise it in a Step 0 script.
- **Details**: Step 5 opens "`fail` or `timeout` → stop" and only line 199 lifts it. The description (line 3) states it correctly. No other carrier is affected, since gate.md:41 always passes it.
- **Counter**: If a run with keep_going placed first still stops, the cause is model compliance, and the script route (a `next.sh` printing NEXT/STOP) is the only fix.
- **Impact on plan / report**: same file as the finding above; one task.

- **Library/API or file**: claude/commands/implement-v2.md:26-34 Pre-flight; claude/workflows/implement-v2-milestone.js:245-250,298-303 `caught`/`start`
- **Source**: mat e34080d3 `agent_listing_delta` addedTypes (15 types, none of plan-worker-*/verification/review-*/research-*); Workflow error "agent type 'plan-worker-lite' not found. Available agents: ..."; `ls -la ~/.claude/agents` shows links dated Nov 9-18
- **Evidence-grade**: high
- **Finding**: Add an agent-type pre-flight item (plan-worker-lite, plan-worker-deep, verification, plus ui-inspector for a UI milestone) and make the Workflow abort the pool on the first "agent type ... not found".
- **Details**: The orchestrator receives the same list the Workflow reports, as the Agent tool's available types, so a prose check at carrier step 6 needs no tool. In the script, a `thrown` matching `/agent type '[^']+' not found/` should push to `errors`, stop `start()` and mark pending rows `blocked` so the drain sees one launch failure, not N worker errors.
- **Counter**: If the Workflow's registry can differ from the session's listing, the pre-flight passes and the script guard is the only safety. That case has not been observed, since in e34080d3 the two lists were identical.
- **Impact on plan / report**: two files, carrier and script; run-milestone.md's launch-error handling may name the new index error. The listing truncation itself is a separate open question.

- **Library/API or file**: claude/agents/plan-worker-lite.md:182 (and plan-worker-deep.md:178) vs claude/skills/plan-v2-engine/references/open-and-challenge.md:46
- **Source**: strapi-server session fc6ab3dc (the audit labels it rdk): "Task 47 parked only because nobody has written `.claude/ui-capture.toml` yet"
- **Evidence-grade**: high
- **Finding**: plan-v2 gives a task a `.claude/` file that the worker contract forbids it to write. Route such writes to the orchestrator through a request item carrying staged content (`needs-plan`: worker prose, requests.md, and the `plan request` schema/verb in tomlctl).
- **Details**: The worker already stages JSON in the scratchpad and waits for `ruled` (plan-worker-lite.md:67-69). A `writes:[{path, from}]` item that `plan request rule` grants, with the orchestrator copying the file into place, keeps the one-writer rule. A simpler alternative is a plan-check warning on any row whose `files` include `.claude/**`.
- **Counter**: If Workflow subagents can be given a permission rule for `.claude/ui-capture.toml`, the rule could be narrowed instead. CLAUDE.md says no allow rule pre-approves a protected `.claude/` write, which argues against that.
- **Impact on plan / report**: a tomlctl schema change plus prose in both workers and requests.md.

- **Library/API or file**: claude/agents/plan-worker-lite.md:59-60 (and plan-worker-deep.md:58-59); claude/skills/implement-v2-engine/references/questions.md:15,50
- **Source**: strapi fc6ab3dc "Task 53 parked before your I5 answer reached it"; "If it had already stopped waiting, it will have parked the task"
- **Evidence-grade**: high
- **Finding**: The question wait is a fixed ~11 min while the picker has no timeout, so a slow answer always costs a park and a relaunch. End the wait on an orchestrator signal instead, and fix questions.md:15's "600 seconds", which disagrees with the worker's 4 × 170 s.
- **Details**: Change the worker's loop exit to `handled` or a release status the orchestrator sets, such as `deferred`, when it stops asking. Keep a larger cap, e.g. 30 min, as a backstop against an orchestrator that never returns.
- **Counter**: A worker polling for 30 minutes holds a pool slot and the files it owns, which blocks siblings. If the user prefers relaunches to held slots, keep the cap and only fix the doc mismatch.
- **Impact on plan / report**: prose in both workers and questions.md. It is a user call (slot cost against relaunch cost).

- **Library/API or file**: claude/agents/review-surveyor.md:33
- **Source**: `rg -n "AGENTS\.md" claude/` gives one hit (apply-v2-engine/SKILL.md:190); mat repo root has `AGENTS.md` and no `CLAUDE.md`; session 56842c4e ran `grep hooksPath CLAUDE.md AGENTS.md` by hand
- **Evidence-grade**: high
- **Finding**: Read `AGENTS.md` wherever `CLAUDE.md` is read by name, at the repo root and in scope directories.
- **Details**: The edit shape is "`CLAUDE.md` (or `AGENTS.md` when there is no CLAUDE.md)".
- **Instances**: claude/agents/review-surveyor.md:33; claude/skills/review-v2-engine/references/survey.md:94,98; claude/commands/implement-v2.md:32; claude/skills/implement-v2-engine/references/gate.md:45; claude/skills/apply-v2-engine/SKILL.md:115,124,126; claude/commands/optimise-v2.md:72,74. Sweep: `rg -n "CLAUDE\.md"` over claude/commands/{implement,review,optimise,review-plan,apply,plan}-v2.md, claude/skills/{implement,review,apply,plan}-v2-engine, claude/agents/review-*.md and plan-worker-*.md. Complete for the v2 harness. plan-worker-*.md:83,87 are excluded because they read loaded memory. v1 carriers were not swept.
- **Counter**: If Claude Code's `omitClaudeMd` also loads AGENTS.md, which it did not for the surveyor according to the audit's empty fence, the surveyor site would drop out.
- **Impact on plan / report**: one edit shape across 6 files; an apply item.

Coverage: read in full claude/agents/verification.md, the pool loop of claude/workflows/implement-v2-milestone.js (240-328), claude/commands/implement-v2.md pre-flight, plan-worker-lite.md 35-76 and 178-184, docs/ideas/v2-usage-audit-2026-12.md §1. Grepped requests.md, questions.md, gate.md, the survey, surveyor and apply engine. Checks run: extract.sh against MTP and VSTest fixtures; transcript greps in apf 3ed80b78/f16d1d2e/9c354ff1, mat e34080d3/fb767774/dc747bb8/56842c4e and strapi fc6ab3dc. Ruled out: R7 being a gate.md bug (gate.md:36,41 always passes keep_going); R8 being an unlinked agent (the links exist); plan-worker CLAUDE.md prose as an R9 site (it reads loaded memory). Noted outside the lens: the audit labels R12's session `rdk` when it belongs to strapi-server.
Searched: Context7 /microsoft/testfx (terminal reporter, summary block, retry `failed (try 1)`), /microsoft/vstest (console logger, RFC 0011 example "Total tests: 7. Passed: 7."); WebSearch "vstest ConsoleLogger Failed! - Failed: ..." (2026-12-03); fetched learn.microsoft.com MTP terminal output (updated 2026-11-20) and docs.rs testx-cli dotnet adapter (`  Failed test_divide [< 1 ms]`). No official page documents the exact VSTest summary string, which is the dead end recorded here. Newest source: 2026-11-20.

```toml sources
read_at = "2c3bef587bdd23fe1941e58da78365d8990341ca"
dirty = []

[[source]]
path = "claude/agents/verification.md"
line = 50
claim = "extract.sh patterns cover nextest, libtest, vitest, bun, jest, go, pytest but no MTP or VSTest lines"

[[source]]
path = "claude/agents/verification.md"
line = 191
claim = "Step 5 states stop first; keep_going exception follows at line 199; Hard rule at 209 names only Step 5's stop"

[[source]]
path = "claude/agents/verification.md"
line = 183
claim = "narrow rerun requires FAILED_COUNT 1 to 10, so zero extracted ids skips it"

[[source]]
path = "claude/skills/implement-v2-engine/references/gate.md"
line = 41
claim = "the gate always passes keep_going: true"

[[source]]
path = "claude/commands/implement-v2.md"
line = 26
claim = "pre-flight checks tomlctl, AskUserQuestion, Workflow and hooks, but no agent types"

[[source]]
path = "claude/workflows/implement-v2-milestone.js"
line = 245
claim = "caught() turns a thrown agent() error into a per-task error entry; the pool keeps starting tasks"

[[source]]
path = "claude/agents/plan-worker-lite.md"
line = 182
claim = "workers may not write any path under .claude/"

[[source]]
path = "claude/agents/plan-worker-lite.md"
line = 59
claim = "question wait is up to four 170 s calls, then park"

[[source]]
path = "claude/skills/implement-v2-engine/references/questions.md"
line = 15
claim = "states the worker waits one Bash call of at most 600 seconds, and parks when it ends"

[[source]]
path = "claude/skills/implement-v2-engine/references/questions.md"
line = 50
claim = "the picker has no timeout; a worker whose wait ends parks"

[[source]]
path = "claude/skills/plan-v2-engine/references/open-and-challenge.md"
line = 46
claim = "plan-v2 has the first UI milestone declare .claude/ui-capture.toml"

[[source]]
path = "claude/agents/review-surveyor.md"
line = 33
claim = "surveyor (omitClaudeMd) reads only CLAUDE.md for the CONSTRAINTS fence"

[[source]]
path = "claude/skills/review-v2-engine/references/survey.md"
line = 98
claim = "CONSTRAINTS fence sourced from repo-root and in-scope CLAUDE.md only"

[[source]]
path = "claude/skills/apply-v2-engine/SKILL.md"
line = 115
claim = "fix-milestone gates resolved from CLAUDE.md only; line 190 is the one AGENTS.md mention"

[[source]]
path = "claude/commands/optimise-v2.md"
line = 72
claim = "optimise brief drawn from CLAUDE.md only"

[[source]]
path = "docs/ideas/v2-usage-audit-2026-12.md"
line = 35
claim = "R7, R8, R9 and R12 rows with session evidence ids"

[[source]]
url = "https://learn.microsoft.com/en-us/dotnet/core/testing/microsoft-testing-platform-terminal-output"
claim = "MTP terminal reporter output modes, non-ANSI when redirected, summary and flaky lines (updated 2026-11-20)"

[[source]]
url = "https://github.com/microsoft/testfx/blob/main/docs/Changelog.md"
claim = "retried tests print as `failed (try 1) MyTest` and the summary gains flaky:/retried: lines (via Context7 /microsoft/testfx)"

[[source]]
url = "https://docs.rs/testx-cli/0.1.1/src/testx/adapters/dotnet.rs.html"
claim = "VSTest failed-test line shape `  Failed test_divide [< 1 ms]` (community parser; medium)"
```
