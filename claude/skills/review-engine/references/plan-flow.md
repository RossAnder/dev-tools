# Plan review on a flow

A plan-family run reviews a flow that has `.claude/flows/<slug>/plan.toml`; this is **flow mode**, and this reference is the whole orchestrator procedure for it. `/plan` runs it as its Review step, and `/review-plan` runs it on the flow its engine stage 0 resolved.

Flow mode differs from the engine's stages in four ways:

- **Scope.** The scope is `docs/flows/<slug>/brief.md` plus every `docs/flows/<slug>/design/*.md`. The task store is already canonical.
- **Findings.** Findings target records (`task:<ref>.spec.accept[1]`, `decision:D3.why`, `brief#Background`) with an `expect` and a `new`, and tomlctl computes each one's `tier`. The reviewer side is `review-method`'s `references/plan-records.md`; the tool side is the `tomlctl` skill's `references/review.md`, section "Plan records".
- **Coverage.** The saved Workflow `plan-review` runs stages 2 to 6: the survey and baselines, a `plan-review-lead` composing the map, `review-pipeline` waves the lead settles, and the lead's audit. The engine's own stages are the fallback.
- **Close.** Tiered apply through `tomlctl review apply`, then a narrower re-check run reviews what the edits changed.

The engine's role rules hold throughout: read digests and projections, never rows; refer to findings by id; stage payloads and user prose with the Write tool under `<run-dir>/payloads/`; never quote user text into a shell argument. `<ids>` in a command is finding ids, comma-separated. `<scratch>` is the session's scratchpad directory, where the models table is staged because no run directory exists before the first run starts.

## Contents

1. Pre-flight
2. Run start
3. Survey signals and schemas
4. Launch
5. Reading the return, and the fallback
6. Mop-up
7. Triage by tier
8. Re-probe
9. Close the first run
10. Re-check, in [plan-flow-after.md](plan-flow-after.md)
11. Finish, in [plan-flow-after.md](plan-flow-after.md)
12. An approved flow, in [plan-flow-after.md](plan-flow-after.md)
13. Re-entry, in [plan-flow-after.md](plan-flow-after.md)
14. A small review of one milestone, in [plan-flow-after.md](plan-flow-after.md)

Sections 10 to 13 keep a stub here naming the trigger on which their file is read. Section 14 has none: only the elaboration of a later milestone opens it.

## 1. Pre-flight

1. When run from `/plan`, invoke the `flow-preflight` skill and run its `review-plan` row, since the `plan` row does not hold the names this review needs. Any failure it reports stops the review. Under `/review-plan` the carrier has already run that row.
2. Bind `<slug>`. `/plan` has it already. `/review-plan` takes it from the `flow resolve` call its engine stage 0 made. The engine's stage 0 listing of parked advisory and open blocked findings still runs.
3. Read where the plan stands:

   ```bash
   tomlctl plan stage --slug <slug>
   ```

   On `approved`, `running` or `done`, section 12 governs every edit. Settle any open review run by section 13 before anything else.

## 2. Run start

Read the `model:` line of each of the eight agents with Grep, under `<claude dir>/agents/`: the engine's seven (`review-surveyor`, `review-sweeper`, `review-checker`, `review-finder`, `review-finder-cf`, `review-verifier`, `plan-executor`) and `plan-review-lead`. Record the lead's model under `lead`. Stage the table as JSON with the Write tool, since the run directory does not exist yet: use the session scratchpad, then pass it by `@` path. Stage the scope list there too, as `<scratch>/review-scope.json` holding `["docs/flows/<slug>/brief.md","docs/flows/<slug>/design/*.md"]`.

```bash
tomlctl review run start --slug <slug> --command review-plan --family plan --depth <depth> --base HEAD --set-json 'scope=@<scratch>/review-scope.json' --set-json models=@<scratch>/review-models.json --set substrate=<workflow|agent-waves>
```

`substrate` follows the engine's rule: `workflow` when the Workflow tool is available in this session, otherwise `agent-waves`. `--command` is `review-plan` from either carrier. `<depth>` is the carrier's `--depth`, default `standard`. Bind `<run>` and `<run-dir>` from what it prints. A catalogue validation error halts the review, as the engine's stage 1 says; so does a refusal over `.claude/review-lenses`, which takes `--project` only on the user's say-so.

## 3. Survey signals and schemas

The survey records the deterministic signals, and `tomlctl review run show <run> --slug <slug>` returns them whenever they are needed; the surveyor reads them that way, so the wrapper is passed none:

```bash
tomlctl review survey --run <run> --slug <slug>
```

For each `unknown` signal it prints that would have activated a lens, add `--lens +<id>` to the steering, or leave it and name it in the close summary.

Fetch the two return schemas the waves need, and the ids of the catalogue's mechanical lenses that are not disabled, which the wrapper passes to the pipeline as `mechanical_lenses`:

```bash
tomlctl review schema cell-return
tomlctl review schema verdict-return
tomlctl review catalogue --family plan --rows entries --where type=lens --where mode=mechanical --where disabled=false --select id --lines
```

## 4. Launch

Write the args object with the Write tool to `<run-dir>/payloads/wrapper-args.json`, so a later session can see what was launched, then launch:

```text
Workflow({
  name: "plan-review",
  args: {
    slug: "<slug>",
    run: "<run>",
    mode: "full",
    depth: "<depth>",
    run_dir: "<run-dir>",
    ledger_line: "ledger: .claude/flows/<slug>/review.toml",
    signals: {
      steering: ["--lens +contrarian", "--probe \"<question>\""]
    },
    mechanical_lenses: ["<lens id>"],
    schemas: { cell_return: <cell-return schema>, verdict_return: <verdict-return schema> }
  }
})
```

- `signals.survey` is no longer read or checked: the surveyor reads its signals from the store.
- `mechanical_lenses` is section 3's catalogue output, one id per entry; omit it when the query printed none.
- `signals.steering` holds one flag per entry: `/review-plan`'s `--lens` and `--probe` flags, plus any `--lens +<id>` section 3 added. Omit it when there are none. `/plan` has no steering flags.
- `targets` is absent in `full` mode.

`/plan` records the step in the same turn, once the launch reports `async_launched`, with the run id the launch printed. `/review-plan` writes no `plan.toml` run rows, because those record `/plan`'s steps.

```bash
tomlctl plan run start --slug <slug> --step review --workflow plan-review --run-id <runId> --session "$CLAUDE_CODE_SESSION_ID"
```

End the turn and resume on the task notification. The wrapper writes nothing back but its index; every agent it runs writes the store itself.

## 5. Reading the return, and the fallback

The return is `{slug, run, mode, waves: [{wave, cells, verified, agents, settled}], unverified, audit, agents, errors, script_version, escalations}`. `agents` counts every dispatch the wrapper made, its own and each wave's. `escalations` holds `{from, text}` for each escalation the wrapper's own agents returned, the surveyor, the baselines `verification` agent and each lead phase, each text cut at 2000 characters; it is always present, empty when none escalated, and the close summary in section 11 reads it. Each wave's pipeline index also carries a top-level `escalations` array of `{cell, text}`, the cells' own; the wrapper hands that one to the lead's `settle` phase, whose return may carry `reverify`, ids of findings the wrapper re-verifies once, and the lead writes each cell escalation that gets no follow-up cell to `<run-dir>/payloads/escalations-w<wave>.md`, which section 11 reads too. Errors naming a lost cell return, a lost verdict or a missing baseline log are no fallback: section 6 mops up the unverified ids and unsealed cells, and the close summary names a baseline that was not recorded. With every wave settled and `audit` set, go to section 6, unless an error names a follow-up that was not launched (its table row below).

Otherwise, fall back to the engine at the first stage the store shows incomplete, and stay on the engine for the rest of the run. Never relaunch the wrapper over a run that already holds a wave: its compose phase would mint a second wave over the first. Read the store state with the digest and the run directory:

```bash
tomlctl review digest --run <run> --slug <slug>
```

| What failed | `errors` reads | Resume at |
|---|---|---|
| The launch was refused, errored, the name was unknown, or the notification carried no result | — | the first row below the store matches |
| The args were refused | ends `no agent launched` | fix the args from `errors` and launch once more; nothing ran |
| The surveyor failed or stopped `missing:` | `surveyor …; no cell composed` | engine stage 2, in flow mode, per `survey.md` |
| Compose failed or wrote nothing | ends `fall back to engine stage 3` | engine stage 2's surveyor and baselines once more, then stage 3 |
| A wave threw, ran no cell, or its settle failed | ends `no audit ran` | engine stage 4 for the unsealed cells when the digest lists any, else stage 5 |
| Only the audit failed | `lead audit …` | engine stage 6 |
| A follow-up was not launched | names its cells | stage 5's follow-up decision: launch those cells as the next wave, within the envelope, or waive them |

Two reasons the compose row restarts at stage 2. The surveyor's digest went to the Workflow, not to you, so you hold neither its candidates nor its `verification:` lines. And stage 4 waits on a recorded baseline for every one of those lines; the Workflow records them from one `verification` dispatch with `keep_going: true`, and `tomlctl review run show <run> --slug <slug>` lists the keys recorded. A second surveyor on the same run rewrites `profile.md` and `pack.md` in place.

A store with no `profile.md` in `<run-dir>` is at stage 2; one with no cells in the digest is at stage 3, handled as the compose row; one with unsealed cells is at stage 4. Engine stage 4 for unsealed cells launches `review-pipeline` with only those cells, as `agent-waves.md` ("What recovering a Workflow run costs") describes, or runs them as Agent waves. A fallback at stage 3 or later composes, settles and audits as the engine's stages say, in flow mode: the surveyor prompt carries `flow: <slug>` in place of `plan:`, and each cell assignment names the flow.

The wrapper records no `substrate` change. Name a fallback in the close summary, as section 11 says, with the stage it fell back to.

## 6. Mop-up

The wrapper cannot dispatch outside its script, so the `unverified` ids it returns, and any cell it left unsealed, are yours. Settle the store and read the whole run:

```bash
tomlctl review resolve --run <run> --slug <slug>
tomlctl review digest --run <run> --slug <slug>
```

- Each unverified id gets a mop-up dispatch by its route, per `agent-waves.md`, section "Mop-up". Repeat until none is left or an id fails twice.
- Each unsealed cell gets one re-dispatch with the identical cell prompt, per `agent-waves.md`, section "The wave barrier". Never re-compose it through `review plan`, which would mint a second cell beside it.
- An id that two mop-ups failed to verify stays `unverified`, and section 9 finishes the run with `--incomplete-file` naming it.

The audit sampled the digest before the mop-up, so findings verified here are not in its sample. Do not re-audit them.

The run's agent total is the engine's stage 4 definition, with the wrapper's index standing as a wave index: its `agents` already counts the wrapper's own dispatches, so add only what you dispatch outside it. Section 9 records it before the finish.

At `deep`, the lead wrote the map without asking the user. Say in the close summary that the map was not confirmed.

## 7. Triage by tier

Read every open finding with its `tier`, `target`, `expect` and `new`:

```bash
tomlctl review list --slug <slug> --run <run> --status open --for implementer
```

Group the rows by `tier`. Tiers are computed when a finding opens and frozen after, so read them; never re-derive one. On an approved flow, section 12 replaces this section's first two steps.

### Mechanical and cited

Apply every open mechanical and cited defect or cleanup row without asking, in one call, previewed first:

```bash
tomlctl review apply <ids> --slug <slug> --dry-run
tomlctl review apply <ids> --slug <slug>
```

- **Refusal.** The verb refuses the whole call, writing nothing, and lists each refused id with its reasons. Drop the refused ids, report each with its reason, and apply the rest. A refused id stays `open`, and shows at the gate under `risks` when it is a critical or major defect.
- **Stale.** `skipped_stale` rows lost a race with an earlier edit to the same record. Name them in the close summary as changed during the review and never retry them; the next review reads them through `PRIOR`.
- **Already.** `already` ids were made before, by a session that died before stamping them; the verb stamps them now.
- **Mid-batch failure.** `applying <id> failed; stamped before it: […]` leaves at most that one edit unstamped. Re-run the call with only the ids not listed as stamped: the stamped ids are no longer `open`, so the verb would refuse a call naming them, and the unstamped edit that did land is recognised as `already`.

Keep the `target` of every `applied` and `already` row. Section 8 re-probes from them, and section 10 re-checks them through `review recheck-targets`, which reads them back from the store. A record `review apply` writes counts as reviewed by the run that applied it, so it never shows in the approval's `review_delta`; a hand edit to the same record later still does.

Cited edits are applied without asking but are disclosed: the approval gate lists every applied edit under `review_edits`, decisions first, then user, cited and mechanical.

### User tier

A user-owned target is a decision, a handover, a `spec.outcome`, or the brief's Request, Intent, Non-goals, Scope budget or Success criteria. A row on one is asked whatever its evidence. It is user tier when it is a defect or cleanup with a `new`, an edit `review apply` can write; any other row on such a target is question tier, below. Read the batch through the implementer projection, which carries the fix and the edit:

```bash
tomlctl review show <ids> --slug <slug> --for implementer
```

Ask in `AskUserQuestion` batches of up to four, one question per finding, by the `dialogue` skill's question rules. Each question names the record in the user's terms, the finding's summary, and the current value against the proposed one in its text, and offers **Accept the edit (Recommended)**, **Veto the edit** and **Not now**, none of them with a preview, by that skill's platform limits.

- **Accept the edit.** Apply the accepted ids together:

  ```bash
  tomlctl review apply <ids> --slug <slug> --user-accepted
  ```

  The verb records `by = "user"`. Its refusals, stale rows and failures read as above.
- **Veto the edit.** Stage the reason with the Write tool, the label `Veto the edit`, or the user's note on the pick when they wrote one, and dismiss. `review stats --plan-outcomes` counts a dismissed user-tier row as a veto.

  ```bash
  tomlctl review triage <ids> --slug <slug> --dismiss-file <run-dir>/payloads/veto.md --expect-status open
  ```

- **Not now, or no answer.** The rows stay `open`, as they do in a headless session or on a dismissed question. `plan approve --review ran` refuses while any user-tier or question-tier finding is open, and `plan stage` counts them as a blocker. Say in the close summary that these questions are pending.

### Question tier

A question-tier row is an advisory, or a defect or cleanup with no `new`, on a user-owned target, a handover among them: a handover finding with a new value is user tier, so it is asked and applied once accepted, except a `done` edit, which is never applied, since only `plan handover done` marks a step performed, and one without a value is question tier. It carries no edit, so `review apply` refuses it, and `review triage --park` refuses it too: only the user answers it. Ask it in the same `AskUserQuestion` batches, naming the record in the user's terms, its current value in the question's text and the finding's summary, never offering Accept or Veto, and giving no option a preview. Offer **Keep as is**, **Propose an edit** and **Not now**, the one the finding's evidence favours first and marked "(Recommended)", and end the question with "or pick Other and tell me what to change".

- **Other: a revision.** The user's revision is Other's text. It goes through the `plan` verbs that own the record, as an attended edit. Then record the row as addressed, staging `revised by user` followed by that text, so the re-check covers the revised record. The targets default to each row's own `target`; add `--targets <targets>` when the revision changed other records too:

  ```bash
  tomlctl review triage <ids> --slug <slug> --addressed-file <run-dir>/payloads/revised.md --expect-status open
  ```

- **Keep as is.** Nothing changed, so resolve the row, staging the label `Keep as is`, or the user's note on the pick when they wrote one. `review stats --plan-outcomes` counts a resolved question row as `user-answered` and an addressed one as `author-addressed`, both outside the veto rate.

  ```bash
  tomlctl review triage <ids> --slug <slug> --resolve-file <run-dir>/payloads/kept.md --expect-status open
  ```
- **Propose an edit.** Convert the advisory, as below, and ask the replacement once it is verified.
- **Not now, or no answer.** As for the user tier: the row stays `open` and blocks `plan approve --review ran` and `plan stage`.

A question-tier advisory can also become a proposed edit. When the user picks **Propose an edit**, or the review can propose one worth asking, convert the advisory with `review triage <id> --slug <slug> --convert defect|cleanup --ndjson <path>`, staging a replacement that carries the `new`, written by the flow-mode convert rule at the end of this section. `--convert` accepts a question-tier row, unlike `--park`. The replacement keeps the user-owned target, so once verified it is tiered `user` and asked with **Accept the edit** and **Veto the edit** as above; a replacement without a `new` is a question again. It still applies only with `review apply --user-accepted`, so conversion does not let anyone but the user approve the edit.

A row stamped `user` before the question tier existed keeps `user`: tiers are frozen. One that carries no `new` is refused by `review apply`; close it as a question.

### Advisory, and what the tiers leave

Present, in one message, with a recommendation and a one-line reason for each item as the engine's stage 7 says:

- the advisory rows, recommending park, backlog, convert or dismiss;
- defect and cleanup rows whose tier is `advisory`: no `new`, a proof that did not hold, or a citation the cited test did not accept. One that carries a `new` is offered as an edit for the user to accept: name its target, current value and proposed value, as for the user tier. The user may also dismiss or defer any of them; one left `open` shows at the gate under `risks` when it is critical or major;
- the ids the applies above refused.

Dispositions are the user's, asked as pickers as at the engine's stage 7, whose picked label is the staged reason. The engine's mapping from a pick to a verb holds, without its `apply` hand-off to `/apply`, which the plan family never makes. In its place:

- **Accept an advisory-tier edit.** A defect or cleanup row carrying `new` that the user accepts is applied with the user's acceptance, previewed first. The verb keeps the compare-and-set on `expect` and records `by = "user"`; without `--user-accepted` it refuses such a row, and it never applies an advisory-kind row. Its refusals, stale rows and failures read as under Mechanical and cited, and an applied `spec.accept` target is re-probed by section 8:

  ```bash
  tomlctl review apply <ids> --slug <slug> --user-accepted --dry-run
  tomlctl review apply <ids> --slug <slug> --user-accepted
  ```

- **Fixed by hand.** A finding the author already fixed by editing the plan is recorded as addressed, never dismissed: a dismissal would count the fix as a rejection and keep its records out of the re-check. Stage what the author changed, and name `--targets <targets>` when the hand edit changed records other than the finding's own `target`; a row with no `target` is refused without it:

  ```bash
  tomlctl review triage <ids> --slug <slug> --addressed-file <run-dir>/payloads/addressed.md --expect-status open
  ```

  The row becomes `resolved` with its `addressed` targets, which section 10 re-checks.

  A hand fix that brings in an outside value, such as a version, an image or package tag, a CLI flag, an API field or a console label, cites a fetched source covering that same object, never the local toolchain's own output or an analogous object; without one, fetch it under the `research-methods` source hierarchy, or send it to an investigator, before editing. A version or tag pin also gets an existence check, usually a `--gate-probe` on the gate that consumes it, and is re-probed by section 8. Name the source in the staged `addressed` text. The rule is the `plan-engine` skill's `references/write-and-prove.md`, **Outside facts**.

A `convert` in flow mode writes the replacement with `target`, `expect` and `new` per `plan-records.md`, as one JSON object staged with the Write tool at `<run-dir>/payloads/convert-<id>.ndjson`. Leave `summary` out so it defaults from the advisory's own, and keep every field you do write within the caps `tomlctl review schema finding --kind <kind>` prints for the kind you convert to; check them while composing the payload, since the verb refuses an over-cap row before it writes. The replacement is minted `unverified`, carrying `converted_from` with the advisory's id, and is verified in this run before section 9 by a one-row verifier dispatch per `agent-waves.md`. The verifier judges a converted row by whether its `new` does what the row says and nothing else, never by whether the documented intent it came from is a defect. Backlog picks go through the `backlog-capture` skill, as the engine's stage 8 says.

## 8. Re-probe

An applied edit to a `spec.accept` entry drops that entry's probe, so the plan's stage returns to `prove`. `plan approve --review ran` also refuses while an entry an applied finding changed has no probe. Re-probe whenever any `applied` or `already` target from section 7, or any target a row was recorded as addressed with, is a `task:<ref>.spec.accept` target, with or without an index:

```bash
tomlctl plan probes --slug <slug> --emit > <run-dir>/payloads/probes.sh
```

Read the script before running it: each line runs a stored command with your rights, and running it through `bash` puts none of them in front of a permission prompt.

```bash
timeout 540 bash <run-dir>/payloads/probes.sh > <run-dir>/payloads/probes.out
tomlctl plan probes --slug <slug> --record <run-dir>/payloads/probes.out
```

`--record` needs a capture covering every probeable control of the pending rows, so it re-probes the whole plan, not only the edited entries. On exit 124 record nothing, and narrow the run with `--milestone <id>` on both `--emit` and `--record`.

- **Unhealthy.** A recorded verdict other than `healthy` is a `plan check` error that blocks approval. Fix it as the cited edit would have: a new finding for the next review, or, under `/plan`, its Prove step's spec fix and probes again.
- **No probe line.** The emit skips an entry whose `check` is empty or whose `writes_build` is not `false`, so the edit leaves that entry unprobed and approval refuses. Name such entries in the close summary as blockers for the user.

## 9. Close the first run

In this order:

1. **Park.** Park every advisory the digest still lists as untriaged, except user-tier and question-tier rows, with one staged reason, `untriaged at the close of <run>`. Those stay `open` for the user, and `review triage --park` refuses them:

   ```bash
   tomlctl review triage <ids> --slug <slug> --park-file <run-dir>/payloads/park-untriaged.md --expect-status open
   ```

2. **Report.**

   ```bash
   tomlctl review report --run <run> --slug <slug> --out <run-dir>/report.md
   ```

3. **Finish.** Record the run's agent total first, as section 6 says:

   ```bash
   tomlctl review run update <run> --slug <slug> --set-json agents=<total>
   tomlctl review run finish <run> --slug <slug>
   ```

   It refuses while an id is `unverified`, a `same_as` is unresolved, an unselected concern or unsliced file lacks a waiver, or a cell is unsealed. Fix the cause and finish again. Finish with `--incomplete-file <path>` only for a gap this run cannot close, the staged reason naming each open id or gap.

The first run finishes before the re-check starts. A finished run is a fixed `PRIOR` for the re-check's finders, and when the re-check cannot launch, the first run has already settled what it can.

## 10. Re-check

**Trigger:** read [plan-flow-after.md](plan-flow-after.md), section "10. Re-check", once section 9 has closed the first run, or when `/plan`'s Approve step opens the re-check from approval. It runs the review's one re-check when section 7 recorded an `applied` or `already` row or a row as addressed, and otherwise sends you to section 11.

## 11. Finish

**Trigger:** read [plan-flow-after.md](plan-flow-after.md), section "11. Finish", once the review's last run has closed: the first run when no re-check ran, the re-check's otherwise. It closes `/plan`'s step row with its outcome and prints the close summary.

## 12. An approved flow

**Trigger:** read [plan-flow-after.md](plan-flow-after.md), section "12. An approved flow", before section 7's triage whenever `plan stage` reads `approved`, `running` or `done`, since `plan.toml` then holds an `[[approval]]`: every edit is then the user's, whatever its tier, and `review apply` refuses any call without `--user-accepted`.

## 13. Re-entry

**Trigger:** read [plan-flow-after.md](plan-flow-after.md), section "13. Re-entry", when `plan stage` lists a `review` row under `open_runs`, or the review engine finds an unfinished plan-family run. Such a row is settled by the store, never by relaunching the wrapper.
