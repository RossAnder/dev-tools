Verdict: Nothing in v2 closes a flow today: `context.toml` status is written only by `plan open` (`draft`, tomlctl/src/flow/init.rs:146) and `plan approve` (`in-progress`, tomlctl/src/plan/approve.rs:592-595), the engine explicitly leaves it (claude/skills/implement-v2-engine/SKILL.md:97, references/report.md:61), and `flow resolve`'s registry steps never filter `complete` (tomlctl/src/flow/resolve.rs:266-335), so the closer must set `complete` and deregister in one verb, and resolve must skip `complete` on every implicit step.

```toml sources
read_at = "86f3e39f52ed4e788c854f094a322032594d8ce6"
dirty = ["docs/flows/harness-consolidation/brief.md"]

[[source]]
path = "tomlctl/src/flow/init.rs"
line = 146
claim = "init_flow (called by plan open) writes status = draft"

[[source]]
path = "tomlctl/src/flow/init.rs"
line = 353
claim = "deregister(slug) drops a registry entry, absent is not an error; plan open calls it"

[[source]]
path = "tomlctl/src/plan/approve.rs"
line = 308
claim = "approve refuses a status other than draft or in-progress (amend excepted), registers the flow and sets in-progress"

[[source]]
path = "tomlctl/src/plan/approve.rs"
line = 592
claim = "activate() writes status = in-progress and updated"

[[source]]
path = "tomlctl/src/flow/resolve.rs"
line = 266
claim = "steps 3 and 4 (active-binding, active-latest) read the registry with no status filter"

[[source]]
path = "tomlctl/src/flow/resolve.rs"
line = 185
claim = "steps 1b, 2 and 5 filter !is_complete(); step 1 (--flow) never filters"

[[source]]
path = "tomlctl/src/flow/resolve.rs"
line = 870
claim = "is_complete is status == complete only"

[[source]]
path = "tomlctl/src/backlog/target.rs"
line = 40
claim = "Target::is_closed treats review or complete as closed"

[[source]]
path = "tomlctl/src/backlog/reconcile.rs"
line = 221
claim = "promoted_claims: backlog rows with status promoted whose promoted_to resolves to the flow; classify buckets them"

[[source]]
path = "tomlctl/src/backlog/triage.rs"
line = 293
claim = "promotion into a closed flow refused without --allow-closed"

[[source]]
path = "tomlctl/src/review/fields.rs"
line = 117
claim = "finding status vocabulary"

[[source]]
path = "tomlctl/src/review/reconcile.rs"
line = 1
claim = "review reconcile moves scheduled findings by their apply task's state"

[[source]]
path = "tomlctl/src/plan/claims.rs"
line = 118
claim = "FlowPaths: flow-store commit covers flow dirs, backlog, inputs, flow review store; not .claude/active-flow.toml"

[[source]]
path = "claude/skills/implement-v2-engine/SKILL.md"
line = 97
claim = "engine does not move the flow's status"

[[source]]
path = "claude/skills/implement-v2-engine/references/report.md"
line = 61
claim = "report's Next says the status is still to be moved when every milestone is committed"

[[source]]
path = "claude/skills/implement-v2-engine/references/run-milestone.md"
line = 17
claim = "stage done path: settle handovers, report status still to be moved, stop"

[[source]]
path = "claude/skills/implement-v2-engine/references/finish.md"
line = 68
claim = "backlog reconcile --apply and apply-row review reconcile run after the stamp, before the flow-store commit"

[[source]]
path = "claude/skills/implement-v2-engine/references/finish.md"
line = 95
claim = "existing all-milestones-done test: plan emit schedule reports every milestone done or empty"

[[source]]
path = "claude/skills/review-v2-engine/SKILL.md"
line = 79
claim = "review stage 0 binds whatever the envelope resolves, with no status check"

[[source]]
path = "claude/skills/flow-contract-flow-context/SKILL.md"
line = 38
claim = "documented: complete filtered from scope-glob and branch-match only, explicit --flow still targets it"

[[source]]
path = "docs/ideas/consolidation/README.md"
line = 193
claim = "D2: report step closes once every milestone committed, via a verb that warns on open findings and backlog claims; drop review status"
```

## Answer

- **Statuses.** `context.toml` `status` is `draft` from `plan open` (init.rs:146, then `deregister`, open.rs:82) and `in-progress` from `plan approve` (approve.rs:323, 592-595; it also upserts the registry, approve.rs:577). No v2 file or verb writes `review` or `complete`; the 12 closures of 2026-12-14 were hand `tomlctl set` (README.md:159). `review` survives only as v1 vocabulary: `Target::is_closed` (target.rs:40), the v1 execution-record schema (record_schema.rs:117) and `flow-contract-flow-context`. Dropping it means `is_closed` becomes `complete` only.
- **Progress lives elsewhere.** The engine reads `plan stage` (`done` = every row done) and `plan emit schedule` (per-milestone `done`/`empty`/`deferred`/...), never `context.toml` status (run-milestone.md:17, 54-77).
- **Registry.** `.claude/active-flow.toml`, written by `plan approve` (register) and `plan open`/`flow active remove` (deregister). Closed flows stay registered: `human-only-handovers` and `v2-apply` are `complete` and still listed.
- **Resolution leak.** `flow resolve` filters `complete` on steps 1b, 2, 5 only; steps 3/4 (registry) do not, and step 1 (`--flow`) never does. Probed: a scratch repo with a `complete` flow newest in the registry resolves to it via `active-latest`, with or without `--path`. So the review commands, whose stage 0 binds what resolves with no status check (review-v2-engine SKILL.md:79), resolve closed flows today.
- **Where the report runs.** finish.md step 10: stamp, `backlog reconcile --flow <slug> --apply` (finish.md:68), apply-row `review reconcile`, then the report record (only when Next ends the invocation there) and the flow-store commit; step 11 / report.md prints it. The "status still to be moved" lines are report.md:61, run-milestone.md:17 (stage `done` re-entry) and SKILL.md:97. The all-done test already exists: schedule all `done`/`empty` (finish.md:95).
- **Open findings on a flow.** The flow store `.claude/flows/<slug>/review-v2.toml` via `review list --slug <slug> --status <s>` / `--count-by status`; plus findings in other stores scheduled into the flow (`apply_flow`, linked by `[[finding_links]]`), which `review reconcile` already moves to `resolved` or back to `open`. Real done flows still hold `parked` advisory (v2-run-loop 1, v2-apply 4) and no `open`/`unverified`, so the warning set is a choice: actionable = `unverified`, `open`, `scheduled`.
- **Backlog claims.** `backlog reconcile --flow <slug>` (read-only without `--apply`) already lists `promoted` rows claiming the flow, bucketed; after the step-10 `--apply`, anything left (`unlinked`, `stalled`, `in-progress`) is the warning set, and becomes `orphaned` once the flow is closed (reconcile.rs:419).

## Findings

- **Library/API or file**: tomlctl/src/flow/resolve.rs:266 `resolve` steps 3 and 4
- **Source**: scratch repo probe `tomlctl flow resolve` with flow `a` (`status = "complete"`, newest `last_used`) and `b` (`in-progress`): output `"slug":"a","source":"active-latest"`; same with `--path x`
- **Evidence-grade**: high
- **Finding**: The registry steps resolve a `complete` flow, so closing by status alone does not stop the review commands binding it; the closer must deregister, and resolve should filter `complete` on steps 3 and 4 too.
- **Details**: `best_binding_match` (resolve.rs:758) and `pick_active_latest` (resolve.rs:807) score `ActiveEntry` rows with no context read; only `enumerate_flows` rows carry `is_complete()` (resolve.rs:870). Deregistering alone fixes the newly closed flows but not the 2 already-closed v2 flows (and others) still registered, nor a hand-set `complete`; filtering in resolve covers both. Step 1 (`--flow`) is documented to still target complete flows (flow-contract-flow-context SKILL.md:38-40); whether the review commands refuse an explicit `--flow` on a closed flow is the planner's call. Tests pinning today's behaviour: tomlctl/tests/flow_resolve.rs:318, :597.
- **Counter**: A resolve caller that already reads `status` and refuses `complete` would make this moot; review stage 0 (review-v2-engine SKILL.md:79) and flow-bootstrap do not.
- **Instances**: resolve.rs steps 3 (line 295) and 4 (line 319); complete
- **Impact on plan / report**: Closer verb = set `status = complete` + `updated` and `init::deregister`; resolve filters `complete` in steps 3/4 (warn and fall through, as for a missing context). W1's single `flow resolve` stage 0 then stops resolving closed flows.

- **Library/API or file**: tomlctl/src/plan/claims.rs:118 `FlowPaths::new`
- **Source**: file read; claude/skills/plan-v2-engine/references/approve.md:136,230 (approval stages the registry by hand)
- **Evidence-grade**: high
- **Finding**: The flow-store commit list (`plan emit commit-paths --for flow`) never includes `.claude/active-flow.toml`, so a closer that deregisters inside finish.md step 10 leaves the registry edit uncommitted unless the list or the step adds it.
- **Details**: `exempt_stores` holds backlog, inputs and the flow review store with sidecars; the registry is a tomlctl store (holders.rs:81) but only the approval's second commit names it. apply-v2-engine SKILL.md:216 stops on a dirty registry, so an uncommitted deregister would block the next `/apply-v2`.
- **Counter**: If the closer only sets status and leaves the registry, this is moot, but then the first finding's resolve filter is mandatory.
- **Impact on plan / report**: Add the registry and sidecar to `FlowPaths.exempt_stores` (or the closing step adds them), so the close lands in the last flow-store commit.

- **Library/API or file**: claude/skills/implement-v2-engine/references/finish.md:73 and :105, report.md:69
- **Source**: file read
- **Evidence-grade**: medium
- **Finding**: The report is recorded before the flow-store commit only when Next ends the invocation at this milestone; after the last milestone without `--milestone`, Next goes back to run-milestone step 2, ends on an empty pick, and the report stays uncommitted. A closer placed in the report step inherits that; place it in step 10, after the reconciles and before the flow-store commit, gated on the schedule's all `done`/`empty`.
- **Details**: The same predicate gates "Remove the base tree" (finish.md:95). A deferred milestone keeps the flow open (schedule never all done). The stage-`done` re-entry (run-milestone.md:17) is the second call site, for flows finished before the closer existed (D17's four in-progress flows here all read `plan stage` = `done`).
- **Counter**: If the planner reads finish.md:105 as ending the invocation at the last milestone, the report already lands in that commit and step 11 is a valid site too.
- **Impact on plan / report**: Two call sites: finish.md step 10 (last milestone) and run-milestone.md:17 (stage `done`); report.md:61 and SKILL.md:97 become the close result with its warnings.

- **Library/API or file**: tomlctl/src/backlog/target.rs:40 `Target::is_closed`
- **Source**: file read; sweep `rg -n "is_closed\(\)" tomlctl/src glimpse/src`
- **Evidence-grade**: high
- **Finding**: Dropping `review` (D2) touches `is_closed` (`review || complete`), its test (target.rs:308 seeds a `review` flow) and triage's `--allow-closed` guard (triage.rs:293); glimpse renders any status string (header.rs:291) and its tests seed `review` (glimpse/src/flows.rs:214, :234).
- **Details**: `record_schema.rs:117` FLOW_STATUSES goes with D1's execution-record cut; `flow-contract-flow-context` goes with D5.
- **Counter**: A v2 path writing `review` would keep it live; a sweep of the v2 engine skills and carriers found none.
- **Instances**: tomlctl/src/backlog/target.rs:40, :308; tomlctl/src/backlog/triage.rs:1444; glimpse/src/flows.rs:214, :234; tomlctl/src/flow/record_schema.rs:117; claude/skills/flow-contract-flow-context/SKILL.md:17; incomplete (≥7), sweep strings `is_closed()`, `"review"` in flow-status contexts
- **Impact on plan / report**: `is_closed` becomes `complete` only, in the closer's milestone.

Coverage: read in full or in the relevant ranges: flow/resolve.rs (1-420, 758-880), flow/schema.rs, flow/active.rs head, flow/init.rs:340-380, plan/approve.rs:290-330, 536-610, plan/open.rs:1-90, plan/commit_paths.rs, plan/claims.rs:110-136, backlog/reconcile.rs, backlog/target.rs:30-50, backlog/triage.rs:280-305, review/fields.rs:100-200, review/reconcile.rs head, implement-v2-engine SKILL.md, finish.md, report.md, run-milestone.md:10-86, review-v2-engine SKILL.md:70-90, flow-contract-flow-context, flow-bootstrap.md, consolidation README D2/W1/W2. Checks run: `tomlctl flow resolve` (here and in a scratch repo), `plan stage`, `backlog reconcile --flow v2-run-loop`, `review list --count-by status` on two done flows, `backlog list --status promoted` (no claims anywhere today). Ruled out: `flow list`/`flow doctor` as status writers (read-only for status); `plan approve --amend` on a closed flow (it keeps `from`, so no reopen risk). Out of lens: the engine-self-edit and migration lenses.
