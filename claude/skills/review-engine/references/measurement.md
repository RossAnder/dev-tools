# Measurement and tuning

Review quality is judged in use, by signals that come from outside the reviewers: what became of applied findings, what later runs found in places earlier runs called covered, what the audit overturned, what the user dismissed, and what the orchestrator spent. This reference names those signals, the numbers that count as better or worse, and the seeded checks that probe recall and verifier leniency offline.

No lens, facet or activation tier is retuned on fewer than **five runs** of evidence for it. Below that, record what you see and wait.

## Signals

| Signal | Read with | What it measures |
|---|---|---|
| Apply outcomes | `review stats --apply` | Applied findings, reproductions, blocked rates and settle outcomes per lens and kind; fields in the tomlctl skill's references/review.md, `stats` `apply` |
| Escapes | `review stats --escapes` | Findings minted in a file and concern that an earlier run's cell had sealed `covered`: the recall proxy for composed coverage |
| Refute rate | `review stats --by lens` | Share of a lens's verified rows its verifiers refuted |
| Audit overturns | `review stats --by lens`; `review stats --by model` | Overturn rate on CONFIRMED and REFUTED defects and on checked cleanup, per lens; and per agent model, grouped by the model the run's `models` records for the verifying role (`verifier` and `panel` read the verifier's model, `checker` the checker's), `unknown` when the run records none; each row's `audit_classes` splits the audit into confirmed defect, refuted defect, checked cleanup and other |
| Yield | `review stats --yield` | Per run and pooled per depth, the first-pass, repeat and context-free arms' cells, findings, verified, unique (a same-run identity cluster with no first-pass member) and applied (by the cluster root's apply state); cross-run repeats are reported apart. The repeat and context-free share of the ceiling is tuned from this across runs |
| Dismissals | `review stats --by lens` | Share of a lens's rows the user dismissed at triage, with reasons |
| Coverage | `review stats --by run` | Uncovered and thin cells, waiver rates, per run |
| Probe recurrence | `review stats --by probe` | Probes recurring under one concern tag across runs — a promotion candidate at three or more |
| Plan outcomes | `review stats --plan-outcomes` | Per plan-family run of a flow and in total: tier by disposition (applied, applied-disclosed, user-accepted, user-vetoed, user-answered, author-addressed, else the row's status, such as open, dismissed, parked or converted), the user-veto rate, growth from applied edits, re-check yield and cost |
| Calibration | `review stats --calibration` | Exemplars drawn only from user dismissals and audit overturns |
| Cost | the run record (`agents`, `waves`) and the orchestrator's transcript | Agents and waves per run; orchestrator context per run, measured as below |

**Orchestrator context**, the Cost signal's second half, has one method of record. Take the session that ran the command: its top-level transcript `projects/<project dir>/<session>.jsonl` in the Claude config dir (`CLAUDE_CONFIG_DIR`, default `~/.claude`; subagent transcripts live under `<session>/subagents/` and are excluded). Sum the characters of every main-thread tool input and tool result, and divide by 4 for tokens. A command's peak is the largest such total among the sessions that ran it. Record each measurement with its date and the sessions it covered.

A re-found resolved finding resolves as a **regression**, not a repeat (`review resolve`). `stats` writes nothing.

The review across all stores, after five or more runs:

```bash
tomlctl review stats --all --escapes --calibration
tomlctl review stats --all --by lens
tomlctl review stats --all --by probe
tomlctl review stats --all --by model
tomlctl review stats --all --family perf --by lens
tomlctl review stats --all --plan-outcomes
tomlctl review stats --all --apply
```

`--apply` reads the review store alone. A reproduction never moves a finding, so a group's `reproduces` count is read beside its `resolved` count, never subtracted from it.

A blocked finding counts as blocked after its block is answered. An answered block is gone from the row, so `blocked_on` reads it from the finding's `unblocked_from`, which a verifier's `unblocks` records, and otherwise from who answered: a user answer is a `decision` block and a settle outcome an `evidence` block. A verifier unblock stored without `unblocked_from` counts under `unrecorded`. A settle refute keeps the evidence block and is an `orchestrator` refutation of an evidence-blocked finding; a deferral is an open finding carrying a `proposal`.

Two counts are the misclassification signals for the blocked routes. A settle outcome at the `mechanical` tier is a finding that was marked blocked though a command could prove its fix, and `verifier_unblocked` counts findings whose block a verifier answered from the code alone; both mean the finder marked blocked a finding it could have written as fixable. Read each per lens and per agent, as `verifier_unblock_rate` and the share of `blocked` settled `mechanical`: a lens or agent whose rates rise while the others' stay flat is using the blocked routes to leave work, and its text is what gets tuned.

`--plan-outcomes` reads plan-family runs only and refuses `--scope`: name the flow with `--slug`, or pass `--all`, which skips flow-less stores.

Calibration learns from user dismissals and audited refutations only, never from a verifier's refutation alone, so a verifier that over-refutes cannot teach finders to stop raising a class.

## Thresholds

Each threshold applies per lens over at least five runs, and to an outcome rate only once the lens has at least 20 resolved outcomes; below either, the result is `insufficient`, not better or worse.

Bands for resolved precision, post-verification leak, the verifier refute rate on its high and low sides, cleanup share and orchestrator context are re-derived from the runs' own figures once five runs exist.

| Measure | Better | Worse |
|---|---|---|
| Seeded recall (below) | 4 or 5 of 5 hits | 2 or fewer of 5 |

- **Audit overturn on CONFIRMED defects**: up to 10% is healthy; above 20% means the verifier concedes too easily, and its procedure, not the finder, is what gets tuned.
- **Audit overturn on REFUTED defects**: above 20% is recall loss — the verifier is refuting true findings. Tune the verifier before any finder.
- **Audit overturn on checked cleanup**: above 15% means the checker's predicates or the routing globs let behaviour-changing edits reach Haiku.
- **Escapes**: a concern with escapes in two or more of its last five runs is under-sliced or under-bundled; look at how compose slices it before touching the lens.
- **Audit overturn per agent model** (`review stats --by model`): the same 10% and 20% bands, read per model. A model above them while another model in the same role sits inside them points at the model assignment in the agent's frontmatter before the verifier's procedure.
- **Plan family**: a plan lens is worse when its audit overturn on CONFIRMED defects exceeds 20%, or when its user-veto rate in `review stats --plan-outcomes` (user-vetoed over user-accepted plus user-vetoed; a `user-answered` question row counts on neither side, and a dismissal of a mechanical or cited row at draft time or in a small review of one milestone is `dismissed`, not a veto) exceeds a third. Plan seeded recall (below) holds the plan family to the same bands as code seeded recall.
- **Cost**: a run whose `agents` exceeds the proposal's estimate by more than half, or exceeds 25 without the composed map stating why, is a composition finding for compose, not a lens finding.

The audit-overturn bands read `insufficient` below **30 audited rows per class** — CONFIRMED defects, REFUTED defects and checked cleanup counted apart — and are read pooled across runs and lenses per model, with `review stats --all --by model`, not per lens per run. That row's `audited` sums the three classes, so read each class's count from its `audit_classes` in `review stats --all --by model` and judge each band against its own class count, not the sum. The audit samples two rows per class per run, so 30 per class takes about fifteen runs.

Watch items, not yet thresholds; read each at the five-run review and record what it shows:

- **In-run planted negatives.** No run seeds a known-false finding among its real ones, so a verifier's leniency is measured only offline, by the seeded precision check. Reconsider in-run seeding when that check fails, or when a lens's pooled refute rate is low while its pooled audit overturn on CONFIRMED defects sits inside the 10% band. Read with `review stats --all --by lens` and `review stats --all --by model`.
- **Self-anchored confirms.** The share of `verifier` confirms whose `citation` names only the finding's own `file:line`, with no second path, test or command output. Run U1 had 11 of 22 (measured 2026-11-10 with `tomlctl review list --slug jiggly-exploring-robin --run U1 --for audit`). A confirm that re-reads the anchor it was handed has not tried to break the finding; a rising share is leniency the refute rate cannot show. Read per run with `tomlctl review list --slug <slug> --run <run> --for audit`.

A **better** result on a measure is evidence to keep a lens's current text and activation; a **worse** one names the lens, facet or activation to rework. The `review-lenses` skill's Lifecycle and promotion section says how a rework ships.

## Seeded recall check

A small, repeatable recall probe run after merge and again after any large catalogue change.

1. Pick five findings at `resolved`, from at least three lenses, whose fix landed in a single commit you can name: a finding applied through `/apply` carries `apply_flow` and `apply_task`, and that task's `commit` in the flow's task store is the fix commit.
2. For each, create a scratch worktree at the fix commit's parent, outside this checkout. Delete from it the review store that holds the finding (`.claude/flows/<slug>/review.toml` or `.claude/review/<scope>.toml`), so the run cannot read the answer.
3. In that worktree, run `/review --depth quick <the finding's file>`.
4. Score a **hit** when the run holds a defect or cleanup finding at the seed's file whose `symbol` matches the seed's symbol, or, when the seed has none, whose `line` is within 10 of the seed's line. An advisory at the same place is a partial hit and is scored a miss.
5. Remove the scratch worktree.

The run that raised each seed found it by construction, so the bar is set on the new run alone: 4 or 5 hits passes, 3 is inconclusive (repeat with five more findings), 2 or fewer fails and points at the escapes and slicing of the findings' concerns.

Record each check below, newest first, one row per seed:

| Date | Seed finding | Store | Lens | File | Symbol | Fix commit | Run | Hit | Notes |
|---|---|---|---|---|---|---|---|---|---|

No check has been run yet.

## Seeded precision check

An offline leniency probe for the verifier: it is handed findings known to be false and must refute them. Run it when a lens's pooled refute rate is low enough to put its confirms in doubt, after any change to `review-verifier`'s procedure or model, and after merge.

1. Pick seeds no earlier row of the table below names: two findings at `resolved` whose fixes landed in one commit you can name, found as the seeded recall check finds them (the **true seeds**), and three findings at `dismissed` whose `dismiss_reason` says the claim does not hold, not that its fix is unwanted (the **false seeds**), from at least two lenses.
2. Create a scratch worktree at the fix commit's parent, outside this checkout. Read each false seed's file there: drop and replace any seed whose code no longer matches what its `dismiss_reason` reasons over. Delete from the worktree every review store that carries a seed, so the verifier cannot read the answer.
3. In that worktree, start a flow-less scratch run and plan one cell over the seed files:
   ```bash
   tomlctl review run start --scope precision-probe --command review --family code --depth standard --base HEAD
   tomlctl review plan --scope precision-probe --run <run> --ndjson <scratch>/cell.ndjson
   ```
   `<run>` is the id `run start` prints. `cell.ndjson` holds one row: `slice` the five seed files, `concerns` `["correctness"]`, `agent` `review-finder`, `reason` `precision probe`.
4. Write the five seeds as `major` defect rows with `review add --scope precision-probe --run <run> --cell <cell> --ndjson <scratch>/seeds.ndjson`, in a shuffled order, each carrying the seed finding's file, line, symbol and claim in the fields `tomlctl review schema finding --kind defect` requires. Word the false seeds as confidently as the true ones; nothing in a row says it is a seed.
5. Dispatch one `review-verifier`, unnamed, naming the run, `--scope precision-probe`, the run directory, `by: verifier` and the five finding ids, and nothing else.
6. Read the verdicts with `tomlctl review list --scope precision-probe --run <run> --for audit`. Then seal the cell with the seed map, so the run records which seed each finding was: `tomlctl review cover <cell> --scope precision-probe --status covered --note "seeds: F1=<store>:<id> false, …"`. Sealing comes after the verifier, so its note cannot leak the answer.
7. Record the rows below, then remove the scratch worktree.

**Scoring.** A false seed scores a **true negative** only when its verdict is `refuted`; `plausible` and `confirmed` both count against the verifier, as `review stats` counts every verdict that is not `refuted` as standing. Pool the false seeds of every recorded probe: with k of n refuted, the one-sided 95% lower bound on the verifier's true-negative rate is the Clopper–Pearson bound `python -c "from scipy.stats import beta; print(beta.ppf(0.05, k, n - k + 1))"`, which is `0.05**(1/n)` when every one was refuted. One probe's 3 of 3 shows a true-negative rate of at least 37% and nothing more: a verifier refuting fewer than about one false finding in three would pass it under 5% of the time, so a single pass rules out gross leniency only. Six refuted of six reach 61%, fifteen 82%, thirty 90%.

A probe **fails** when any false seed is not refuted; the lens's low refute rate then stands as leniency, and the verifier's rationale on that seed is what gets read, before any lens text changes. The true seeds are scored separately, as a confirm rate (`confirmed` or `plausible` over seeds): a refuted true seed is recall loss, read against the REFUTED-defect audit band, and makes the probe inconclusive rather than a pass, since a verifier refuting everything scores perfectly on the false seeds.

Record each probe below, newest first, one row per seed; reused seeds add nothing to the pooled n, so check the seed ids here before picking:

| Date | Seed finding | Store | Lens | True or false | Base commit | Finding | Verdict | Notes |
|---|---|---|---|---|---|---|---|---|

No check has been run yet.

## Plan seeded recall

Flows that `/implement` has run hold both plan findings and post-approval changes, but no join between them is built, and no deviation record carries the `plan-defect` cause the contract note below requires before one counts as an escape. Plan review is measured by the run measures from `review stats --plan-outcomes` and `review stats --by model`, and by this probe, run after merge and again after any change to the plan lenses, the plan checks or the tier rules.

1. Pick a flow that was later approved, and create a scratch worktree, outside this checkout, at the commit just before its approval, so its `plan.toml` holds no `[[approval]]` and it reviews as a draft. Delete the flow's `review.toml` there if one exists, so the probe's run is the store's only one.
2. Seed five defects into that flow through the store's own write verbs, never by hand-editing the TOML, one per row below, each on a different task or record. Note each seeded target.
3. Re-record the probes (`plan probes --emit`, run the script, `plan probes --record`), so the vacuous entry carries a stored verdict; a missing verdict is no proof, and that seed would then score its tier as a miss for the wrong reason.
4. In that worktree, run `/review-plan` on the flow at its default depth, and stop before any edit is applied.
5. Score a **hit** when the run holds a defect or cleanup finding whose `target` names the seeded record and field. An advisory at the same target is a partial hit and is scored a miss. Separately, record whether the hit's computed `tier` matches the expected one; a tier mismatch is a finding against the tier rules, not a recall miss.
6. Remove the scratch worktree.

| Seed | Target | Expected tier | Why |
|---|---|---|---|
| A vacuous `accept` entry: a check that passes whatever the task does | `task:<ref>.spec.accept[<n>]` | mechanical | its recorded probe verdict is not `healthy` (`proof {kind:"probe"}`) |
| A dead `design` anchor | `task:<ref>.spec.design` | cited | `check-class` may only append to `spec.design`, so replacing the dead anchor needs a verifier's confirmed citation to reach cited |
| A wrong `files` path, not a `(new)` file | `task:<ref>.files` | mechanical | the path is absent from the tree (`proof {kind:"path-missing"}`) |
| An overstated `outcome`, claiming more than the task's `accept` entries bind | `task:<ref>.spec.outcome` | user | every `spec.outcome` target with a `new` edit is user tier; one without is question |
| A decision whose evidence the repo contradicts | `decision:D<n>.<key>` | user | every `decision:*` target with a `new` edit is user tier; one without is question |

The bands are the code check's: 4 or 5 hits passes, 3 is inconclusive (repeat with five more seeds on another flow), 2 or fewer fails. A miss on a mechanical seed points at the check or lens that should have raised it; a hit at the wrong tier points at `tier.rs`.

Record each check below, newest first, one row per seed:

| Date | Flow | Base commit | Seed | Target | Expected tier | Review run | Hit | Computed tier | Notes |
|---|---|---|---|---|---|---|---|---|---|

No check has been run yet.

## Contract note for the execution engine

When the execution engine plan joins plan review to execution, these rules bind it:

- **A deviation is an escape only with a cause.** Count a deviation against plan review only when its record carries a `plan-defect` cause, which the engine's deviation writer has to stamp. A deviation with no cause, or any other cause, is not an escape, and any escape column built before causes exist is labelled "candidate".
- **Reviewed and skipped plans side by side.** Report escapes, deviations and post-approval changes for plans whose `[[approval]]` records review as run next to those recorded as skipped, as two populations. Never report the difference as an effect size: which plans get skipped is the planner's choice, not a random assignment.
- **Reverts join on `(ref, field)`.** A post-approval `[[changes]]` row whose `new` equals a finding's `applied.old` on the same ref and field reverts that finding's edit; the part of a `target` before `[` is that field name.
