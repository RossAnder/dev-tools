Verdict: A flake is settled inside the same gate dispatch only by the verification agent's one narrow rerun (claude/agents/verification.md:178), and with no stored template that rerun exists only if the orchestrator judges one (claude/skills/implement-v2-engine/references/gate.md:41); when it does not, the flake becomes a counted fix round costing about 15 orchestrator calls, 3 verification dispatches, 1 worker and 3 more suite runs. To skip that, a plan must store a `gate_reruns` template (or a suite command with runner retries) for every test gate.

```toml sources
read_at = "923b8f4ae4f2becf50f0bdd93e4df83dbd17ed36"
dirty = [".claude/backlog.toml"]

[[source]]
path = "claude/agents/verification.md"
line = 174
claim = "EXIT=0 with FLAKY_MARKERS above 0 is classified flaky (runner retry, no extra command)"

[[source]]
path = "claude/agents/verification.md"
line = 177
claim = "transient: rerun the whole command once only when a supplied pattern matches the log"

[[source]]
path = "claude/agents/verification.md"
line = 178
claim = "narrow rerun only with a rerun: line, FAILED_COUNT 1 to 10 and no id holding a quote; EXIT=0 with PASSED_ANY yes gives flaky"

[[source]]
path = "claude/agents/verification.md"
line = 207
claim = "no other retry is allowed: a whole command is never rerun for any other reason"

[[source]]
path = "claude/skills/implement-v2-engine/references/gate.md"
line = 41
claim = "stored rerun is copied; only without one does the orchestrator judge a rerun: for nextest, bun test, vitest or dotnet MTP"

[[source]]
path = "claude/skills/implement-v2-engine/references/gate.md"
line = 53
claim = "flaky is a pass, never rerun at base; its TANGENTIAL line goes to the backlog"

[[source]]
path = "claude/skills/implement-v2-engine/references/gate-fix.md"
line = 7
claim = "a fail is a drain input; a flaky block mints nothing"

[[source]]
path = "claude/skills/implement-v2-engine/references/gate-fix.md"
line = 19
claim = "base rerun list: each failing command as its stored rerun filled with ids, else whole"

[[source]]
path = "claude/skills/implement-v2-engine/references/gate-fix.md"
line = 27
claim = "the base dispatch passes timeout: and transient: but no rerun: line"

[[source]]
path = "claude/skills/implement-v2-engine/references/gate-fix.md"
line = 103
claim = "after the fix rows, gate the narrow list, then the full list again (line 115); cap of two rounds (line 117)"

[[source]]
path = "tomlctl/src/plan/gate/list.rs"
line = 228
claim = "gate_reruns of the milestone spec is the only source of an entry's rerun"

[[source]]
path = "tomlctl/src/plan/gate/list.rs"
line = 316
claim = "narrow list entry is the filled template or, with no template, the whole command"

[[source]]
path = "tomlctl/src/plan/gate/list.rs"
line = 437
claim = "fill_rerun returns None (run whole) on no ids or an id holding a quote"

[[source]]
path = "tomlctl/src/plan/check.rs"
line = 905
claim = "plan check validates only that a gate_reruns entry names a gate; nothing reports a test gate without one"

[[source]]
path = "claude/skills/plan-v2-engine/references/write-and-prove.md"
line = 74
claim = "planner guidance makes --gate-rerun optional: 'when its runner can run named tests alone'"

[[source]]
path = ".claude/flows/tomlctl-test-and-gate-cost/plan.toml"
line = 1012
claim = "the only v2 flaky gate record in dev-tools: milestone B round 0, nextest 1 of 3260 failed, settled in the same dispatch"

[[source]]
path = ".claude/flows/tomlctl-test-and-gate-cost/plan.toml"
line = 1160
claim = "report: failed in the parallel run and passed on a narrow rerun (known flake B-fc6e271c)"

[[source]]
path = ".claude/flows/v2-run-loop/plan.toml"
line = 3775
claim = "disconfirming case: same test family failed in v2-run-loop A round 0, but its log shows a real defect, minted correctly"

[[source]]
path = ".claude/backlog.toml"
line = 12663
claim = "B-fc6e271c: the same output_options flake seen three times (2026-11-11/12/13), each settled by -j 1 --exact"

[[source]]
path = ".claude/backlog.toml"
line = 14979
claim = "B-21a538e7: a bun property-test timeout in another project was minted as a fix task because the gate prompt carried no rerun:"

[[source]]
path = ".implement-v2-runs/postmortem-2026-12/01-gates.md"
line = 143
claim = "the private project's plan stored no gate_reruns; the narrow list held suites whole and the orchestrator judged rerun: itself"

[[source]]
path = ".implement-v2-runs/postmortem-2026-12/01-gates.md"
line = 62
claim = "the private project's fix rounds cost 5 to 11 minutes fail-to-pass on a fast machine, 56 with a user question"

[[source]]
path = ".implement-v2-runs/postmortem-2026-12/05-implement.md"
line = 221
claim = "each gate failure costs record, base rerun, mint, probes, launch, drain, narrow gate, full gate"

[[source]]
url = "https://nexte.st/docs/features/retries/"
claim = "nextest --retries N / profile retries: a test that passes on retry is FLAKY and the run exits 0 by default (fetched via Context7 2026-12-06)"
```

## Answer

Today a flake has exactly two exits that cost no round, both inside the one verification dispatch. (1) The runner retried it itself: `EXIT=0` plus a `FLAKY` marker reads `flaky` (verification.md:174). No dev-tools or the private project's gate uses this: tomlctl has no nextest config, and the private project's `ci` profile has `retries = 2` but the plan stored plain `cargo nextest run`. (2) The agent's one narrow rerun reads `flaky` (verification.md:178). That only happens when the item has a `rerun:` line, the extracted failed-id count is 1 to 10, and no id holds `'`. With no stored `gate_reruns` (list.rs:228), the `rerun:` line exists only if the orchestrator writes one itself (gate.md:41). It may do so only for nextest, bun test, vitest and dotnet MTP, and never for a log with no ids, such as the `| grep -q` accept idiom. No dev-tools or the private project's plan has ever stored `gate_reruns`, so every flake so far has depended on that judgement.

Real case where it worked: tomlctl-test-and-gate-cost B r0 (2026-11-13). One test failed in 3,260 (`output_options::…::plan`, B-fc6e271c). The orchestrator judged `-j 1 --exact {ids}`, the agent recorded `flaky`, and the run went on to commit. The cost was one extra one-test command inside the same dispatch (the 402 s duration against nextest's 339.5 s summary is the upper bound) and nothing else. Real case where it failed: B-21a538e7 (another project, 2026-11-20). The prompt carried no `rerun:`, so a bun property-test timeout became a fix task.

A flake that misses the narrow rerun is a `fail` that runs the whole of gate-fix.md. The orchestrator builds the narrow list, then provisions, runs, records and removes a base tree with the suite run whole (list.rs:316, and the base dispatch gets no `rerun:`, gate-fix.md:27). If the suite passes at base, the flake counts as the milestone's own. The orchestrator then counts rounds, mints a fix row, checks its worker view and relaunches the Workflow. A worker hunts a cause that is not there. The suite is gated again whole as the narrow run and then again in the full list (gate-fix.md:103-115). That adds up to about 15 orchestrator calls, 3 verification dispatches and 1 worker. It runs the suite 3 more times: each tomlctl suite run took 290 to 690 s in recorded rounds, and the private project's fix rounds took 5 to 11 min end to end. It also spends one of the two capped rounds. If the flake recurs at base, it is put to the user as a base failure instead.

To settle a flake without a fix round, the plan, or a runner adapter it defaults from, must store the following for every test gate:
- a `gate_reruns` template with the right placeholder (`{ids}`, `{ids_regex}` or `{ids_each:<flag>}`);
- the runner's no-fail-fast form, so the ids are complete;
- optionally, the runner's retry flag or profile (`--retries N` for nextest), so the runner settles the flake with no second command.

Today `plan check` reports no test gate that lacks a template (check.rs:905), and `write-and-prove.md:74` calls the template optional.

## Findings

- **Library/API or file**: `tomlctl/src/plan/gate/list.rs:228` `gate_sets`, with `claude/skills/implement-v2-engine/references/gate.md:41`
- **Source**: file:line; `rg -l 'gate_reruns\]\]|gate_reruns =' .claude/flows/ <private-project>/.claude/flows/` printed nothing
- **Evidence-grade**: high
- **Finding**: With no stored `gate_reruns`, whether a flake is settled or turned into a fix round rests on the orchestrator remembering to write a `rerun:` line. No plan in either repo has ever stored one.
- **Details**: `gate_sets` attaches `rerun` only from `spec.gate_reruns`. `gate.md:41` lets the orchestrator judge a template for four runners. `write-and-prove.md:74` makes `--gate-rerun` conditional, and `check.rs:905-921` validates only that a stored entry names a real gate. B-21a538e7 records the miss, and its fix, per-runner prose, still depends on the judgement.
- **Counter**: A plan-time default or check that I did not find, such as a `plan check` class for a test gate without a rerun, would make this moot. I swept `check.rs` and `list.rs` for `rerun` and found none.
- **Impact on plan / report**: Store the narrow form at plan time, through a runner-adapter default and a `plan check` warning on a known test runner with no `gate_reruns`, rather than as orchestrator prose.

- **Library/API or file**: `claude/agents/verification.md:178` Step 3.4.2
- **Source**: file:line
- **Evidence-grade**: high
- **Finding**: Even with a template, the narrow rerun is skipped in four cases: more than 10 failed ids, an id holding `'`, no ids extracted (a crash, a `| grep -q` check, a runner the extractor does not parse), or a runner with no narrow form. Each of those flakes falls through to a fix round.
- **Details**: `FAILED_COUNT` must be 1 to 10, and `fill_rerun` (list.rs:437-440) returns None on no ids or a quote. Load-induced flakes, such as timeouts while 14 tests run at once (CLAUDE.md Build & test), can exceed 10 ids at once. Step 3.4.1's transient rerun covers only patterns the project documents.
- **Counter**: Recorded gates show no flake with more than 10 ids so far. The threshold is a latent gap, not an observed cost.
- **Impact on plan / report**: An adapter should carry a runner-level retry (nextest `--retries`/profile `retries`; Context7 /websites/nexte_st confirms FLAKY with exit 0). The runner then settles any number of flaky tests with no id extraction at all, and verification.md:174 already classifies the result.

- **Library/API or file**: `claude/skills/implement-v2-engine/references/gate-fix.md:27` and `:103-115`
- **Source**: file:line, with tomlctl-test-and-gate-cost and v2-run-loop gate records for suite durations
- **Evidence-grade**: medium (the cost is summed from the procedure and from recorded durations, not measured on an actual unsettled flake in dev-tools)
- **Finding**: An unsettled flake costs one fix round. That is a base rerun of the whole suite, a fix row and worker, the whole suite again as the narrow run, and the full list again: about 15 orchestrator calls, 3 verification dispatches and 3 extra suite runs. For tomlctl that is roughly 15 to 35 minutes, and it uses one of two capped rounds.
- **Details**: The base dispatch gets `timeout:` and `transient:` but no `rerun:` (gate-fix.md:27), so a flake that recurs at base reads as a base failure and becomes a user question. The narrow list runs the whole command when there is no template (list.rs:316-319). `--after-round` printed `narrowed: false` in all six of the private project's rounds (01-gates.md:139-141). Recorded tomlctl suite runs took 286 to 688 s.
- **Counter**: The minute range is wrong if the base tree's cold build (01-gates.md:427-431) or the user wait dominates. I could not time an actual flake fix round, because none is recorded in dev-tools.
- **Impact on plan / report**: Use this as the cost line for the case for storing reruns and retries. It also supports passing the `rerun:` line to the base dispatch.

- **Library/API or file**: `.claude/flows/v2-run-loop/plan.toml:3775` (gate A round 0)
- **Source**: `.claude/flows/v2-run-loop/gates/A-r0-s1-c4.log` tail; fix row reason "gate A round 1: … gate reap, gate base add … exit 1 on a failed --get"
- **Evidence-grade**: high
- **Finding**: Disconfirmation: the one other failure of the known-flaky `output_options` family was a real defect, and minting it was correct. The flake guard must not turn every failure of a flake-prone test into a pass.
- **Details**: The panic text names four gate verbs that exit 1 where a warning was expected. Any runner retry or narrow rerun would fail again deterministically and stay `fail`, which is the right outcome.
- **Counter**: None needed. This record only bounds the proposal: a retry that passes is what marks a flake, and a test-name allowlist would not.
- **Impact on plan / report**: Keep "passes on retry" as the flake criterion, and do not add a known-flaky name list.

Coverage: read in full 01-gates.md; read the relevant sections of verification.md (Steps 3-6 and hard rules), gate.md:17-85, gate-fix.md, list.rs:215-335 and 430-469, check.rs:895-925 and 05-implement.md:218-252. I listed every v2 `gate_round` fail, timeout and flaky row in `.claude/flows/*/plan.toml` (6 flows with fails, 1 flaky row) and read the logs under tomlctl-test-and-gate-cost/gates and v2-run-loop/gates. I read backlog B-fc6e271c and B-21a538e7 and the private project's `.config/nextest.toml`. Ruled out: the fails in v2-usage-audit-gaps, milestones-by-dependency, tomlctl-audit-fixes and implement-v2-run-hardening are real failures (compile, fmt, a narrow test failing again, timing checks), not flakes. The glimpse-v2-visibility A and milestone-cadence sightings of B-fc6e271c have no v2 gate_round flaky row (the records predate them, or the flows ran v1). The partnerhub_pages case is not on this machine, so I cite only its backlog record.
Searched: Context7 /websites/nexte_st "retrying flaky tests with --retries and profile retries" (2026-12-06; nexte.st/docs/features/retries, which notes flaky-result needs nextest 0.9.131+). I did not check vitest or bun runner-level retry output against verification.md's FLAKY_MARKERS regex.
