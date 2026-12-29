---
name: plan-engine
description: "Orchestrator contract for authoring a plan — the role rules, the argument rules, the step table with each step's skip, depth, re-entry and the open-run rule, the saved-Workflow fan-outs, and the Open-to-Approve procedure in its references. Invoked by the /plan carrier after its pre-flight, before the first `tomlctl plan` call; not for direct use."
---

# Plan engine

This is the orchestrator's half of authoring a plan. The `/plan` carrier checks the session can run it and then invokes this skill; everything from reading the arguments to the approved commit is here and in its references. The agents' half is their own frontmatter and shared blocks: you give each one an assignment, never a restatement of its method.

**Load the `dialogue` skill first.** Invoke it before the first question or report to the user, unless the carrier's pre-flight already did. It is the rule for every question this engine asks and every report it gives: a pick among known alternatives goes through `AskUserQuestion`, an open question goes to plain chat and ends the turn, and the picked label is the reason a record needs. Where this skill or a reference differs from it on how to ask or how to report, it wins.

A plan has no plan document. It lives in `docs/flows/<slug>/` (the brief, `design/` and the agents' notes, all committed) and in `.claude/flows/<slug>/` (`plan.toml` and `tasks.toml`, written only through `tomlctl` verbs). `tomlctl plan stage` computes where it stands from those files alone.

## Your role

You hold the intent, tools hold the code facts, and fresh agents hold no assumptions. So:

- **You own the dialogue and every gate.** A Workflow has no user hook and a subagent has no `AskUserQuestion`, so every question to the user comes from this conversation, shaped by the `dialogue` rule. Ask every ambiguous call that is hard to unwind or is a compromise the user has not made, at any level from the plan's direction to one task's specifics, taste and UX included, whether or not the plan's structure changes; settle by reading what reading can settle. A question an answer opens is asked, never assumed. Aim to build better than the user would specify, while keeping what lands consistent with what they expect.
- **You keep the plan to its goal, and the user decides what belongs.** Every milestone names what it serves. Work that serves neither the Intent nor a criterion is put to the user, never refused and never quietly kept, by "What belongs" in [write-and-prove.md](references/write-and-prove.md#1-design). The aim is focus: the number of milestones is no measure of it.
- **You own every record.** Decisions, contracts, milestones and task rows are yours to write, never delegated, and an agent's note is never applied without your reading the code it cites.
- **You read source yourself** for any fact a decision rests on. A note is where to look, not the evidence, which is why this engine has no vet pass.
- **Intent is frozen in the brief.** Its Intent and Success criteria, a task's `outcome` and an `accept` entry's `behaviour` change only with the user's say-so. Tasks may change freely; that change is audited, not forbidden.
- **A check that ran outranks a model that agreed.** Settle what a command can settle, and prefer a probed `check` to a judged one.

## Rules

1. **Invoke the `tomlctl` skill before the first `tomlctl` call.** Its guidance canon holds throughout: payloads are `.toml` record files staged with the Write tool in `<scratch>`, never heredocs, never piped, and `tomlctl` output is never piped into a text tool or redirected with `2>/dev/null`: `--select`, `--get`, `--limit` and `--max-chars` trim it at the source, where `head` or `cut` would also hide the notice that says rows were dropped.
2. **`<scratch>` is the session's scratchpad directory**, or the system temp directory when the session has none. It lies outside the repo, so a Write there never prompts, and it does not outlive the session. Launch args, fan-out snapshots, record files and `--set-file` prose all go there, except that the review step's Workflow args are staged in the review run directory's `payloads/`, as `references/plan-flow.md` section 4 of `review-engine` says; never under `.claude/`, where a Write is a protected-path write, and never under `docs/flows/<slug>/`, which is committed.
3. **Each fan-out is one saved Workflow**: `plan-investigate` for Investigate, `plan-prove` for the cold read, `plan-review` for Review, and `ui-directions` for the versions of a UI milestone's surfaces, whose launch, run row, results and failures are [ui-directions.md](references/ui-directions.md)'s. For the other three: write the args first, then launch. For Investigate and the cold read, a result carrying `error`, or a refused first launch, stops the step: report it and never fall back to the Agent tool. Review alone falls back, to the `review-engine` stages, as its `references/plan-flow.md` section 5 says. After `async_launched` with no `error`, record `plan run start` in the same turn and end the turn; resume on the task notification.
4. **The challenger is the one Agent dispatch**, one-shot: no `name:`, which would leave its return with no channel, and no `model:`, since model and effort live in the agent's frontmatter.
5. **Every step writes to disk before the next starts**, so a new session needs no memory of this one. "Where am I" is `tomlctl plan stage --slug <slug>` read with the run rows in `tomlctl plan view --slug <slug> --for digest`, as Re-entry says. A compaction keeps this skill's text but drops every reference you had read: after one, read the reference of the step you are on again before you act on it.
6. **Writes under `docs/flows/**` prompt in attended `default` mode and are denied under `dontAsk`.** The allow rule that pre-approves them is in [open-and-challenge.md](references/open-and-challenge.md), section "Writing under `docs/flows/`". Name it when a prompt or a denial interrupts a step; add it to no settings file yourself.

## Arguments

Read the arguments before anything else:

- `<slug>`: a first word naming a flow that `tomlctl flow list` lists with a `plan.toml` resumes that plan (Re-entry, below).
- `--from <id>[,<id>...]`: backlog ids seeding a new plan's brief; passed to `plan open`.
- `--depth quick|standard|deep`: the depth below; default `standard`.
- `--milestones few|default`: how the Design step cuts the plan. `default` follows the `How many` rule of `references/write-and-prove.md`; `few` asks for one milestone, with another only where one must be deferred. Default `default`.
- `--no-review`: a bare flag that records the fixed review skip reason `the user passed --no-review`. Text after it is not a reason; it is part of the discussion.
- `--review`: a bare flag forcing the Review step to run, whatever you would judge of the plan's risk. Given with `--no-review`, ask through `AskUserQuestion` which one the user meant before Open or re-entry.
- `--elaborate <id>`: with a slug, runs [references/elaborate.md](references/elaborate.md) for that deferred milestone of an approved or running plan, one sent back to be reshaped included, and nothing else. Refused on a plan not yet approved, whose Write and Prove steps cover every milestone.
- `--add-milestone`: a bare flag, with a slug, that adds a follow-up milestone to an approved plan, running or with every task done, whose flow is not closed, and elaborates it, by the "Follow-up milestone" section of [references/elaborate.md](references/elaborate.md), and nothing else. It takes no value: ask for the milestone's goal in plain chat. Refused on a plan not yet approved, whose Design step adds milestones itself.

Anything else is the discussion being planned.

## Steps

`Run step` is the `--step` name a step records under with `plan run start`, `skip`, `finish` or `abandon`; a step with none records no run.

| Step | Run step | Skipped when | Reference |
|---|---|---|---|
| Open | — | Never: the interview before the brief and the read-back after it scale with the work, never to nothing | [open-and-challenge.md](references/open-and-challenge.md) |
| Investigate | `investigate` | No Unknowns, the backlog evidence already answers them, or `--depth quick` | [open-and-challenge.md](references/open-and-challenge.md) |
| Structure challenge | `challenge` | No structure to challenge, such as a one-file fix, or `--depth quick` | [open-and-challenge.md](references/open-and-challenge.md) |
| Surface | `surface` | Nothing passes the three tests, recorded with its reason | [open-and-challenge.md](references/open-and-challenge.md) |
| Directions | — | Never for the two or three directions, at a length scaled to the work's complexity and ambiguity; the second read-back when no point changed since the first | [write-and-prove.md](references/write-and-prove.md) |
| Design | `directions:<id>`, for each launch that draws a UI milestone's surfaces | Never for decisions; `design/` files when no task needs prose | [write-and-prove.md](references/write-and-prove.md) |
| Surface again | — | Nothing Design raised passes the tests | [write-and-prove.md](references/write-and-prove.md) |
| Write | — | Never | [write-and-prove.md](references/write-and-prove.md) |
| Prove | `cold-read` | The store check, premises and probes never; the cold read for a plan of a few deep tasks, or `--depth quick` | [prove.md](references/prove.md); the cold read in [cold-read.md](references/cold-read.md) |
| Review | `review` | `--no-review`, or you judge the plan low risk and `--review` was not given; otherwise invoke the `review-engine` skill and follow its `references/plan-flow.md`, whose sections 10 to 13 are in `references/plan-flow-after.md`, read once section 9 closes the first run, on an approved flow, or on re-entry to an open review run | [approve.md](references/approve.md) |
| Approve | — | Never | [approve.md](references/approve.md) |

Every skip is recorded with `plan run skip` and a reason, so each step can be measured and removed. The structure challenge has so far been measured as agreement with a human's choice, not as discrimination between plans that needed a restructure and plans that did not; judge each draft on its evidence.

The references hold the procedure:

- [references/open-and-challenge.md](references/open-and-challenge.md): writing under `docs/flows/`, Open with its interview, read-back and backlog lookup, Investigate, the fan-out check around every launch with its script `scripts/fanout-check.sh`, the structure challenge, Surface, and open runs on re-entry.
- [references/write-and-prove.md](references/write-and-prove.md): the directions step, Design, Surface again and Write.
- [references/prove.md](references/prove.md): Prove, with its store check, premises, probes and where the plan stands, read only when the plan is proved.
- [references/cold-read.md](references/cold-read.md): Prove's cold read, with its launch, its results and the cold-read relaunch rule, read only when the cold read runs.
- [references/ui-directions.md](references/ui-directions.md): how a milestone that builds or reshapes a screen is planned, used by Design and by elaboration: which milestones are UI, the surfaces with their jobs, states, parts and must-haves, two or three directions of each built in the project's own app and read by a critic, the one stop where the user picks, and the rows.
- [references/ui-layout.md](references/ui-layout.md): the older layout step, only for a milestone whose store row already holds `ui_states`, which finishes as it was planned, one being elaborated included. No other milestone starts there.
- [references/approve.md](references/approve.md): the Review step with its skip table, the gate, the two commits, the approval stamp, and the status transition.
- [references/elaborate.md](references/elaborate.md): `--elaborate <id>`, the procedure for elaborating a deferred milestone of an approved or running plan, sending one back to be reshaped, and `--add-milestone`, which adds a follow-up milestone, after the others or `--before` one not yet run, and elaborates it.
- [references/rest-of-flow.md](references/rest-of-flow.md): the work left in a flow — whether the user is due an account of it, the fresh listing of what the project already has, the one question, how to merge, reshape, drop or add milestones, and the record of the direction agreed. Read by elaboration before it records its run, and by the implement engine's checkpoint; the directions step uses its listing, and approval its part 4.

## Depth

Depth is not classified upfront. A plan starts minimal and grows on what it finds: located files, a failed premise, a failed probe, a one-way door. Each step's own skip carries that judgement.

| | quick | standard | deep |
|---|---|---|---|
| Investigate | skipped | by its skip rule | every Unknown, at most 6 lenses a launch |
| Structure challenge | skipped | by its skip rule | run |
| Cold read | skipped | by its skip rule | every upfront milestone |
| Store check, premises, probes | run | run | run |
| Review | by its skip rule, at review depth `quick` | by its skip rule | by its skip rule, at review depth `deep` |

Before Review, `quick` launches no Workflow and dispatches no agent. A new third-party dependency needs a dependency card, which only an investigator builds, so a plan that turns out to need one is not a quick plan: say so and continue at `standard`. The same goes for a plan that turns out to hold a UI milestone, whose directions are built by agents.

## Re-entry

**Resolving the plan.** With a slug, run `tomlctl flow doctor --slug <slug>`, then `tomlctl plan stage --slug <slug>`, and settle any open run by the open-run rule below. `stage` alone is not enough after that: it moves from `open` to `design` on milestones and tasks without reading the run rows, and reports `review` after the probes without checking a cold read. So read the runs:

```bash
tomlctl plan view --slug <slug> --for digest --select stage_inputs.runs
```

Resume at the earliest step in the step table whose run step has neither a `finished` nor a `skipped` row: `investigate`, `challenge` and `surface` before Design, `cold-read` before Review. Only when none is missing, follow `next`. A `directions:<id>` row says only that a launch was made and how it ended, so at Design or Write read where each surface of a UI milestone stands by the table "Where you are" in [ui-directions.md](references/ui-directions.md#where-you-are) before drawing or asking anything again. `--depth`, `--milestones`, `--no-review` and `--review` are not stored; a resumed session takes them from its own arguments. With no slug and arguments that name no new work, list the drafts:

```bash
tomlctl flow list --status draft
```

Keep the rows whose flow has a `plan.toml`, and offer them through `AskUserQuestion`, freshest `updated` first, at most four, ending the question with "or pick Other and tell me the new work to plan". Starting a new plan is not an option, since it needs the user to say what the work is: Other's text is that work, and goes to Open as the discussion. With no draft to offer, ask in plain chat what to plan and end the turn. With arguments that name new work, go to Open.

**The open-run rule.** `plan stage` lists each run still open in `open_runs`, and `next` reads `relaunch step <s> or plan run abandon --step <s> --reason <why>` until every one is closed. Settle each before anything else:

- **A run still live in this session**, its notification not yet arrived, is not re-entry. Wait for the notification, or stop it with `TaskStop` and the launch's `taskId`. Never abandon and relaunch over a live run.
- **Relaunch** an `investigate` or `cold-read` run with `Workflow({name, args, resumeFromRunId})` only when every condition of its page holds: [open-and-challenge.md, section 6](references/open-and-challenge.md#6-open-runs-on-re-entry), for `investigate`, and the "Relaunch" rule of [cold-read.md](references/cold-read.md) for `cold-read`. Otherwise abandon it.
- **A `review` run** is never relaunched and never abandoned by this rule: the review store holds what it reached, so resume it from the store by the `review-engine` skill's `references/plan-flow-after.md`, section 13, which also says when the user's dropping the review abandons the row.
- **An `implement:`, `reproduce:`, `duplicates:`, `visual:`, `before:<id>`, `checkpoint:<id>` or `survey:<folder>` run** belongs to `/implement`: never abandon or relaunch it. A `checkpoint:<id>` run stays open while a milestone is elaborated or added, since the checkpoint may be what asked for it.
- **A `directions:<id>` run on a plan not yet approved** is never relaunched, and never abandoned while its launch is live in this session. A dead one is closed with `plan run abandon`, and what it left on disk is taken up by the table "Where you are" in [ui-directions.md](references/ui-directions.md#where-you-are).
- **An `elaborate:<id>` or `cold-read:<id>` run, or a `directions:<id>` run once the plan is approved,** belongs to the session elaborating that milestone: leave it alone, except under `--elaborate <id>` for the same milestone, where [elaborate.md, section 7](references/elaborate.md#7-re-entry-and-open-runs), says when to ask.
- **Otherwise abandon** with `tomlctl plan run abandon --slug <slug> --step <s> --reason '<why>'`, recompute what is pending from the brief's Unknowns and `notes/`, and launch afresh. A `challenge` run, and any `investigate` or `cold-read` run from another session, is always abandoned.

The same two places say what to keep and what to launch again after an abandoned run, section 6 for `challenge` too.
