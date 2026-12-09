# v2-soak-fixes

## Intent

Fix what the 2026-12-04..09 soak of the v2 chain showed across five consumer repos (a .NET repo, two TS/bun monorepos, a Svelte site and a .NET feeds repo), so the next round of flows runs without the orchestrator improvising, without the user being asked what the harness should have settled, and without gate time spent on work already proved. All 54 backlog rows the soak produced are in scope (listed with their evidence under Background).

- **Gates cost what they must and no more.** An accept check a suite already proved is not run again; a passing narrow fix round closes the milestone when it covered every failed command; a stopped or timed-out run keeps the credit for what passed; a transient retry fires only on a real transient; a long failed test is not rerun to the same failure.
- **Gate verdicts blame the right party.** A failure is pinned on the milestone or on its base correctly, whatever the stack (dotnet VSTest and MTP, bun workspaces, `--no-build` pipelines, timing-sensitive commands), and a narrow list follows the milestone's current gates.
- **Workers catch slips before the gate.** `task-check` never passes silently with nothing to run, plan-v2 proposes a gates config that makes proofs, task-check and transients work, and the audit stops flagging legitimate compile checks.
- **A project can keep every flow and tomlctl file out of git.** The user chooses this once, when first using the harness in a repo, and flows then run without tracked records, without confusion at commit, rebase or merge, and without stale commit stamps.
- **Long runs are visible and controllable.** A running gate and a running milestone publish their progress in a stable machine-readable form that glimpse or a Claude Code mod can display, and a running milestone can be paused (drained) without killing tasks mid-edit.
- **The engines have a procedure for what the soak improvised:** re-scoping a milestone at its gate, inserting or appending a milestone to a running plan, stopping a gate to fix, two plan sessions at once, counting fix rounds.
- **Talking to the user works on the live client:** no previews the client rejects, questions and handovers that state the problem plainly.
- **The CLI and review papercuts are gone:** the refusals and gaps the soak hit about 100 times (output shaping on text output, template-implies-select, missing filters and counts, misleading errors), and the review-v2 items (escalation cut, review range, wave-result glue).

## Non-goals

- New gate runners or stacks beyond those the soak exercised (cargo/nextest, dotnet VSTest and MTP, vitest/bun, pytest as already supported).
- Changing what a gate proves: a milestone still commits only on a passing or user-accepted gate.
- The v1 carriers (`/implement`, `/review`, `/plan-new` and friends).
- Building the glimpse panel or Claude Code mod that displays progress; this plan defines and writes the progress feed they read.

## Scope budget

Large: tomlctl (gate runner, gate list and record, plan verbs, audit, output layer, tasks, backlog, review), the implement-v2, plan-v2, apply-v2 and review-v2 engines and their references, v2-dialogue, backlog-capture, the milestone and review Workflow scripts, and glimpse only where it already reads a changed store. Expect many milestones; each lands independently gated.

## Success criteria

- Replaying the soak's failure shapes as fixtures, each of the 54 rows' failure no longer happens: the tomlctl ones as tests, the engine ones as written procedure the orchestrator can follow without improvising.
- A .NET solution gate with per-class accept checks runs each test once; a bun wrapper gate proves its accept checks; a passing narrow round that covered every failure commits without a full rerun.
- A gate stopped halfway and relaunched reruns only what had not passed.
- A fresh repo that chose untracked flow records runs plan, implement, review and apply to completion with `git status` never showing a flow or tomlctl file and no commit touching one; a fresh repo that tracks them stops on no lock or run file.
- A running gate and a running milestone each have a progress file whose documented shape a consumer can poll; a drain request lets in-flight tasks finish and launches no new ones.
- `AskUserQuestion` calls from the v2 engines are accepted by the live client first time.

## Background

**B-994ab6a1.** Seen 2026-12-09 in a .NET consumer repo: a milestone added tests/X.Archive.Tests and its gate command `dotnet test --project tests/X.Archive.Tests/...csproj` failed. The round's latest run did not mark it base = skip although every path of the failing test was new in the milestone. At base, dotnet printed 'The provided file path does not exist' and exited non-zero, and `plan run gate --base` stored base_failure = true with the failed test id in base_failed_ids, so gate-fix.md routes the milestone's own failure to the user as a base failure. Workaround: judge it by hand and mint the fix as the milestone's own. Fix: classify a base run whose command target (project, manifest, test file) is missing at base as base = skip, or treat a whole-command failure with no test results as unchecked rather than base-failed.

Evidence: `notes/backlog-B-994ab6a1.md`

**B-d998e516.** Seen 2026-12-09 committing a milestone that renamed a project (git index already held the renames from an earlier session). finish.md's `git --literal-pathspecs add --pathspec-from-file=-` failed with 'pathspec ... did not match any files' on each old path whose deletion was already staged. The following `git commit --pathspec-from-file` then failed with 'did not match any file(s) known to git' on 3 paths that were created and deleted within the milestone and never tracked. commit-paths reported unmatched = [] for all of them. Workaround: stage only paths present in the worktree or index, and commit only paths in the index or HEAD. Fix: drop never-tracked absent paths from the list (or report them in unmatched), and either emit staged deletions separately or have finish.md use `git add -A --pathspec-from-file`.

Evidence: `notes/backlog-B-d998e516.md`

**B-4bb877d1.** Seen 2026-12-09: round 0 failed on a long whole-archive gate command and an accept check. The user then moved that proof to a new milestone (plan milestone update dropped the gate, tasks update dropped the accept). `plan emit gate-list --narrow 0` still emitted both commands, sourced round:0, so the narrow round would rerun commands the milestone no longer owns. Workaround: skip the narrow list and run `--after-round 0`, which reads the current gates. Fix: intersect the narrow list with the milestone's current gates and accept checks, and report what it dropped.

Evidence: `notes/backlog-B-4bb877d1.md`

**B-66c5bb86.** Seen 2026-12-09: the gate `TIEOUT_ARCHIVE_TESTS=1 dotnet test --project P` and a task's accept `... --project P --filter-class C` both failed on the same single test. The narrow list held both, each as the same `-- --filter-method <id>` rerun, so a 10-45 minute test ran twice, and the full list ran it twice too. The duplicate skip only catches identical commands. gate.md forbids de-duplicating by hand. Fix: de-duplicate entries whose filled rerun commands are identical, and treat an accept check that is a filter of a gate command whose run already holds that test's result as proved.

Evidence: `notes/backlog-B-66c5bb86.md`

**B-0abcb6c4.** Seen 2026-12-09 in a .NET milestone: the full list held `dotnet test --solution X.slnx` (trx report) plus 19 accept checks of the form `dotnet test --project <proj> --filter-class '<class>'`. Each accept ran as its own tier-suite command, each rebuilding and re-running classes the solution run had just passed: about 25 minutes of a 40 minute gate. No proofs were printed for them. Fix: prove filter-class and filter-method accept checks from the solution suite's trx passed ids, as proofs already do for other runners.

Evidence: `notes/backlog-B-0abcb6c4.md`

**B-330bd8c3.** Seen 2026-12-09: `dotnet build src/X.Cli/X.Cli.csproj` and `dotnet build tests/X.Tests/X.Tests.csproj`, run by workers as compile checks, were reported as breaches by `agents audit` and by `plan run report --include audit`, and had to be overridden one by one. A whole-solution `dotnet build X.slnx` (the gate) should stay a breach. Fix: treat a dotnet build naming a single .csproj or .fsproj as a compile check, like cargo clippy.

Evidence: `notes/backlog-B-330bd8c3.md`

**B-59bb2e72.** gate-fix.md counts rounds with `--where-prefix "reason=gate <id> round "` and reads the highest <n>. A fix task minted while a gate run was stopped mid-run (not a recorded failure) got the reason 'gate A round 0 (stopped twice): ...' and so reads as a round-0 fix row. It was harmless here because a later row said round 1, but a wording slip can spend or hide a round. Fix: store the round as a structured field on the changes row, or count from gate_round records rather than reason prefixes.

Evidence: `notes/backlog-B-59bb2e72.md`

**B-4cf79310.** Seen 2026-12-09: mid-run, the user added an optimisation milestone P that must run right after A and before B. `--after` may name only checkpoints stored earlier, and B cannot name P as upstream because P is stored after it, so the schedule picks B first. Workaround: run P with /implement-v2 <slug> --milestone P and record the order as a decision. Fix: a --before <id> (or --position) on plan milestone add that inserts the row and lets later milestones gain it in after.

Evidence: `notes/backlog-B-4cf79310.md`

**B-6d0196ce.** Seen 2026-12-09: a milestone's whole-archive gate could not pass without a performance pass, and the user chose to commit the milestone on its other gates and move the proof to a new deferred milestone. Every step had to be improvised: recording the decision, plan milestone add --defer, plan milestone update to drop the gate, tasks update to drop the accept checks, which narrow or full list runs next, and how the round count reads. A short reference section (re-scope a milestone at the gate on the user's say-so) would make this repeatable.

Evidence: `notes/backlog-B-6d0196ce.md`

**B-88ad5205.** Seen 2026-12-09: a task whose accept check ingests a 2 GB archive ran it twice under plan task-check and was killed at about 570 s both times (not_run, reason budget). The task returned done with its main proof unproven, its killed runs leaked test databases, and the cost surfaced only when the gate timed out at 900 s. Fix ideas: let a spec mark an accept check gate-only (with an expected duration) so the worker skips it and the gate sizes its budget, or fail the plan check when an accept check is known to exceed the task-check budget.

Evidence: `notes/backlog-B-88ad5205.md`

**B-ab0365b8.** report.md says an override row carries the built line's text with the new verdict. The built text is the agent's whole Bash command, so overriding needs long commands copied exactly, including pipes, quotes and `2>&1 | tail` suffixes, and a mismatch silently adds a second entry instead of replacing. Fix: key audit entries by a short id (agent id plus command hash) that an override row names, or add --allow <agent>:<n> flags.

Evidence: `notes/backlog-B-ab0365b8.md`

**B-0cd907e7.** `tomlctl tasks list --slug s --where-in id=... --grep ... --with spec` is refused (unexpected argument --with). Workaround: list the ids, then `tasks show <ids> --with spec`. Fix: accept --with spec on tasks list.

Evidence: `notes/backlog-B-0cd907e7.md`

**B-2cd5bde4.** Rows minted by a flow carry flow = <slug>, but `tomlctl backlog list --flow <slug>` is refused (unexpected argument). Reviewing what a flow captured at a milestone close needs --grep or a where filter instead. Fix: add --flow to backlog list, matching backlog reconcile --flow.

Evidence: `notes/backlog-B-2cd5bde4.md`

**B-25e2f830.** Seen 2026-12-09 in a .NET consumer repo: the list's transient pattern 'being used by another process' matched 48 genuine test failures whose exception text holds that phrase, so the solution suite was retried whole, about 11.5 minutes wasted. Fix: treat a failure as transient only when the runner parsed no failed test ids, or scope transient patterns per [[gate]] entry.

Evidence: `notes/backlog-B-25e2f830.md`

**B-66220885.** Seen 2026-12-07 in a .NET feeds repo: a package-check gate command could not resolve the package host, failed the suite tier, and the orchestrator improvised a fresh run of the same round (about 9 minutes) with no skill rule for it. Fix: ship default transient patterns for host resolution, connection timeouts and HTTP 5xx, and have plan-v2 propose transient patterns for commands that use the network.

Evidence: `notes/backlog-B-66220885.md`

**B-f6ba1fb2.** Seen 2026-12-09: the gate log warned that it was overwriting the results file once per project, and the round recorded no failed ids although 62 tests failed, which broke the narrow list and the base rerun; the orchestrator grepped the log by hand. Fix: inject LogFilePrefix, or one report per project, and read every trx.

Evidence: `notes/backlog-B-f6ba1fb2.md`

**B-2d8f34b4.** Seen 2026-12-08 in a .NET consumer repo: the rerun log shows the projects without the ids reporting zero tests ran with exit code 8 while the project holding all 9 failed ids passed; run_list requires exit 0 and passed_any for flaky. Fix: add --ignore-exit-code 8 to the MTP rerun template, or rerun with --project set to the projects owning the ids.

Evidence: `notes/backlog-B-2d8f34b4.md`

**B-dcc492c8.** Seen 2026-12-09 in a .NET repo whose gates are a Release build then dotnet test --no-build: the narrow list held only the test command, so it would have tested round 0's binaries, and the base list could not work because the base tree is never built. The orchestrator skipped both on its own judgement (a full 9.7 minute rerun and a by-hand triage of 62 failures). Fix: carry the build gate a --no-build command depends on into narrow and base lists, or refuse with a rule the engine follows.

Evidence: `notes/backlog-B-dcc492c8.md`

**B-7f7e9e62.** Seen 2026-12-09 in a bun monorepo: at base, 580 tests failed with a plugin 'already registered' error because the linked node_modules resolved workspace packages to the main tree as well as the base checkout, so base attribution was useless and the orchestrator told the user it could not settle it. Fix: detect workspace self-links and overlay or relink them into the base tree, or document a recipe for bun/npm workspaces in gate-fix.md.

Evidence: `notes/backlog-B-7f7e9e62.md`

**B-b7f82c4c.** Seen 2026-12-04 in a TS consumer repo: --at C:/... made mklink fail with Invalid switch. Workaround: pass a backslash path or omit --at. Fix: normalise the --at path's separators before building the mklink call.

Evidence: `notes/backlog-B-b7f82c4c.md`

**B-0afeeedc.** Seen 2026-12-04 and 2026-12-07 in a TS consumer repo: a timing bench failed in the gate, passed at base, minted a fix task that changed nothing, failed again on a full re-gate and went to the user, twice across two milestones because the earlier waiver did not carry over. About 12 minutes of gate time plus a deep worker each time. Fix: rerun a failed non-test command once alone before failing it and record flaky when it passes, or let gates.toml mark a command load-sensitive.

Evidence: `notes/backlog-B-0afeeedc.md`

**B-d0011118.** Seen 2026-12-09 in a .NET consumer repo: three gate runs stopped mid-run (about 74 minutes) left no record, and each relaunch reran commands that had already passed. Fix: write result.json as each command finishes and record the rest as stopped or not_run, so a relaunch or a timeout reruns only the timed-out command and the tiers after it.

Evidence: `notes/backlog-B-d0011118.md`

**B-c7670e3d.** Seen 2026-12-09: two long archive tests failed (592 s and 479 s) and were each rerun (129 s and 495 s) to the same failure, about 10 minutes of a 53 minute gate; result.json totals miss the rerun time. Fix: skip or budget the in-runner rerun when the first attempt ran past a threshold, and record rerun.duration_s.

Evidence: `notes/backlog-B-c7670e3d.md`

**B-13ea09d2.** Seen 2026-12-09: the user asked three times during one milestone's gate runs whether a run past 22, 30 and 42 minutes was expected, and the orchestrator's estimate was a guess. Fix: have run-list write a progress file (current command, its elapsed time, its last recorded duration) and have gate.md arm a monitor that reports an overrun.

Evidence: `notes/backlog-B-13ea09d2.md`

**B-fb6827e1.** Seen 2026-12-07..09 in a bun monorepo: the user's standing rule is narrow reruns only, never a full list stacked after them; following the engine instead cost about 53 minutes over three milestones, and following the rule made the orchestrator hand-edit list.toml and c1.sh and misuse --accept. Fix: skip the closing full run when the narrow run covered every failed command and nothing else changed, or let a project choose close = narrow in gates.toml or the plan policy.

Evidence: `notes/backlog-B-fb6827e1.md`

**B-10963959.** Seen 2026-12-09 in a bun monorepo: the user picked an option reading 'commit the milestone now'; the verb refused because the run was narrow, forcing a 28 minute full run that failed on load timeouts and was then accepted. Fix: allow accepting a narrow run's failures on the user's say-so, or have the question state that a full run comes first.

Evidence: `notes/backlog-B-10963959.md`

**B-87d7f41e.** Seen 2026-12-07..09 in a bun monorepo: no gate-list after verify-early printed proofs, and about 20 vitest accept checks reran after the full gate in each list (150-250 s per list, about 20 minutes over six lists). Fix: let a [[gate]] entry declare the runners or a covers pattern it runs, so proofs can read its results.

Evidence: `notes/backlog-B-87d7f41e.md`

**B-4d9adcba.** Seen in three consumer repos 2026-12-07..09: with no gates.toml, every worker's task-check printed no commands and passed, and the gate then failed on an unused variable and unformatted files (one fix round). Where gates.toml lacked files forms for lint, boundaries and format, a fix row's check passed while the gate's lint still failed, spending one of two rounds. Fix: task-check reports 'no files forms configured' rather than a silent pass, and pre-flight or plan check warns when a milestone's cheap gate has no files form.

Evidence: `notes/backlog-B-4d9adcba.md`

**B-6931cd21.** Seen 2026-12-07 in a bun monorepo: the proposed gates.toml had none of the forms that make proofs, task-check and transient retries work, which is behind several gate-cost and task-check items. Fix: the proposal covers runner (or covers), files and fix forms for each cheap gate, and transient patterns for network commands.

Evidence: `notes/backlog-B-6931cd21.md`

**B-c991b08d.** Seen 2026-12-08: a task's task-check list held only its accept filter-class, and a hand run of the task's test project found a failing test in a sibling class of the same file set, which the audit then flagged. Fix: derive the classes from the task's test files, or support a dotnet files form in gates.toml.

Evidence: `notes/backlog-B-c991b08d.md`

**B-bb078967.** Seen 2026-12-09: three independent fix tasks ran one after another (about 4.5 minutes a round); in a .NET repo nearly every task builds. Marking is also uneven: none of plan-v2's nine tasks set writes_build but all three fix rows did. Fix: rely on the build lock and drop the exclusive slot, or settle when writes_build applies.

Evidence: `notes/backlog-B-bb078967.md`

**B-8c0943ea.** Seen 2026-12-07: 'time bunx vitest --run <one file>' was a breach while the same run under 'timeout 300' was allowed; five overrides were hand-built. The same audit also flags bun run check (svelte-check), the gate's own type check, which went to the user as a 'needs you'. Fix: strip time/timeout N/nice/env prefixes before judging, and let a gate-fix task run the gate command it was minted for.

Evidence: `notes/backlog-B-8c0943ea.md`

**B-e0f0f089.** Seen in all four consumer repos run 2026-12-04..09: lane-check stopped on untracked tomlctl lock files, and the gate on untracked run files; each cost a user question, and one orchestrator added an exclude without asking. Fix: tomlctl writes a .gitignore holding * into each directory when it creates it, or lane-check exempts them and pre-flight checks the run dir.

Evidence: `notes/backlog-B-e0f0f089.md`

**B-7b5da23b.** Seen 2026-12-09 in a repo that keeps flow records off its develop branch: after the handover untracked them and a rebase, approved_commit and the milestone's commit stamps were not ancestors of HEAD (merge-base --is-ancestor exits 1) yet plan drift printed ok. Fix: flag a non-ancestor approval or stamp, and add a re-stamp path after a rebase.

Evidence: `notes/backlog-B-7b5da23b.md`

**B-c98c2eb0.** Seen 2026-12-08..09: the user sanctioned committing records then clearing them before merge; a handover untracked them by hand, and a rebase then collided with the untracked files (aborted, files moved aside). Fix idea: an off-branch records mode (a side ref or worktree for flow stores) or a documented clear-before-merge step.

Evidence: `notes/backlog-B-c98c2eb0.md`

**B-5fd53bac.** Seen 2026-12-07: a spec said 'git rm' a file, the worker staged the deletion, and the orchestrator's next commit swept it in and had to be redone with reset --soft. Workers never stage. Fix: plan check flags index-changing git commands in specs, and agents audit flags them in worker transcripts.

Evidence: `notes/backlog-B-5fd53bac.md`

**B-0ec82f56.** Seen 2026-12-09: a mistyped sha was stamped on a row and caught only by luck. Fix: verify the value with git rev-parse --verify <sha>^{commit} before writing.

Evidence: `notes/backlog-B-0ec82f56.md`

**B-45b0f95b.** Seen 2026-12-09: the user asked to pause soon without killing the workflow; the orchestrator improvised a shell poll on a task's status, then stopped the Workflow. Fix: the pool checks a drain-request file before each launch, and reentry.md gains the rule.

Evidence: `notes/backlog-B-45b0f95b.md`

**B-55de17c6.** Seen 2026-12-09: the orchestrator stopped a gate, added a fix task with tasks add-many, and recorded no round, which then confused the round count (see the reason-prefix round count item). Fix: a stop-and-fix path in gate.md that records the round as stopped.

Evidence: `notes/backlog-B-55de17c6.md`

**B-d521acf3.** Seen 2026-12-09 in a bun monorepo: the orchestrator searched plan-v2-engine for a new-milestone rule, found none, improvised milestone add --defer plus elaborate, and hit three refusals on the way (--new with an id, a rejected-entry shape, a missing reason), about 12 minutes and two compactions. Related to the insert-before and re-scope-at-the-gate items.

Evidence: `notes/backlog-B-d521acf3.md`

**B-bea4fb12.** Seen 2026-12-07 in a bun monorepo: five questions across two sessions asked whether to accept the other session's notes, plus one about committing the shared backlog. Fix: auto-exclude docs/flows/<slug>/ and .claude/flows/<slug>/ of other slugs with open plan runs, as elaborate.md does for a concurrent implement.

Evidence: `notes/backlog-B-bea4fb12.md`

**B-ff59b075.** Since 2026-12-08 the client answers a question with option previews with an input validation error saying only label and description are shown; at least nine sessions across three repos lost one call each and re-asked. Fix: drop rule 3 (and rule 8's preview use) or make it conditional, putting the content in the reply text or the descriptions, and record the limit under Platform limits.

Evidence: `notes/backlog-B-ff59b075.md`

**B-16258b81.** Seen 2026-12-08..09: one design decision took five question rounds over about nine minutes ('I don't understand the problem'), and the user called a plan-written handover's action 'gibberish'. Fix: a rule to state the problem plainly before the options, and handover actions written as numbered concrete steps.

Evidence: `notes/backlog-B-16258b81.md`

**B-961f5026.** About 15 refusals across soak sessions 2026-12-04..09, mostly plan view --for worker --max-chars and plan view --select. Fix: apply --max-chars to text output, and point --select at the record verb that serves it.

Evidence: `notes/backlog-B-961f5026.md`

**B-a2dcae31.** About 10 refusals across soak sessions, including plan probes --record --template '{task}' and gate-list templates. Fix: let template paths extend the selection.

Evidence: `notes/backlog-B-a2dcae31.md`

**B-92c66fec.** Nine refusals at review stage 0 across soak sessions in a bun monorepo. Fix: give the review readers the shared aggregation flags.

Evidence: `notes/backlog-B-92c66fec.md`

**B-e9bb06bf.** Eight refusals across soak sessions ('available fields: tasks'). Fix: accept rows as an alias, or name the field rows.

Evidence: `notes/backlog-B-e9bb06bf.md`

**B-c98df8f9.** Seen 2026-12-07: the real fault was the key spec.outcome; the refusal named the verb already being used. Fix: name the dotted key and the nested form it should take.

Evidence: `notes/backlog-B-c98df8f9.md`

**B-d0058d7b.** Seen 2026-12-07: ESCALATION_CHARS = 300. Fix: raise the cap or have the escalation write its full text to the run directory and return the path.

Evidence: `notes/backlog-B-d0058d7b.md`

**B-60a34c2c.** Seen 2026-12-07: a commit after the milestones touched 19 of the flow's files and was left out; the user corrected it ('review up to head') and the run was wasted. Fix: default the flow range to end at HEAD, or ask when later commits touch the flow's files.

Evidence: `notes/backlog-B-60a34c2c.md`

**B-be77d724.** Seen 2026-12-09: 16 such scripts in one session and 8 in another, and one cell write failed on a missing slice. Fix: let review escalation record and review plan read the wave-result JSON directly.

Evidence: `notes/backlog-B-be77d724.md`

**B-32323fb5.** Seen 2026-12-09 at every report: a loop over transcripts-*.txt rebuilds --transcripts flags. Fix: plan run start records the transcript dir, and report --include audit reads it from the run rows.

Evidence: `notes/backlog-B-32323fb5.md`

**B-78f86e57.** Seen 2026-12-08..09: one plan session read 142K characters of references and auto-compacted mid-Prove; an implement session read 116K. Fix: split references by step, or read them by section.

Evidence: `notes/backlog-B-78f86e57.md`

**B-d0fbb6b0.** Seen 2026-12-09: two runner and base-tree defects were filed in a consumer repo's backlog under area .claude/gates.toml, and that backlog was later untracked, so dev-tools never saw them. Fix: a routing rule that sends tomlctl and engine defects to the dev-tools backlog.

Evidence: `notes/backlog-B-d0fbb6b0.md`

## Unknowns

- off-branch-records: How should a repo keep every flow and tomlctl file (`.claude/flows/`, `docs/flows/`, `.claude/backlog.toml`, `inputs.toml`, `agents.toml`, review stores, `.claude/.locks/`, `.implement-v2-runs/`, `active-flow.toml`, settings keys) out of git while plan approve, the two milestone commits, commit stamps, plan drift, lane-check and the pre-flight clean-tree checks keep working, and how does a user choose that once on first use in a repo — side ref or worktree, local-only ignored stores, or another design — with what durability and what failure modes (rebase, branch switch, a second clone)?
- proof-coverage: How should gate-list prove an accept check from a suite run it already made, for dotnet `--filter-class`, `--filter-method` and `--filter FullyQualifiedName~` forms under a `--solution` or `--project` gate, and for a wrapper gate such as `bun run gates` that runs several runners; and how should entries whose filled reruns are identical be de-duplicated, given what the runner module and `proof()` expose today?
- gate-attribution: What changes make narrow and base lists attribute failures correctly — a base failure with no parsed ids or a missing command target, a `--no-build` command whose build gate must run first, a narrow list after `plan milestone update` removed commands, accepting a narrow run, a timing-sensitive non-test command, a bun-workspace base tree — and what precise rule decides that a passing narrow round covered every failure so the closing full run can be skipped?
- runner-resilience: How should `gate run-list` write results incrementally so a stopped or timed-out run is credited and resumed from where it stopped, scope transient patterns so a real test failure never retries, add network transient defaults, budget the in-runner rerun of a long failure, fix the dotnet trx-per-project and MTP exit-8 rerun cases, and what progress-file shape (path, fields, update cadence) should it publish for glimpse or a Claude Code mod to poll?
- workflow-drain: How can the saved `implement-v2-milestone` Workflow observe a drain request from the orchestrator (file read between launches, or another Workflow API) and publish milestone progress for the same consumers, and should a `writes_build` task keep its exclusive pool slot given `task-check`'s build lock?
- reference-size: Where do the v2 engine sessions spend their ~120-140K characters of reference reads, and what split or section-addressed reading of the implement-v2, plan-v2 and review-v2 references cuts that without losing a rule an orchestrator needs at a step?
