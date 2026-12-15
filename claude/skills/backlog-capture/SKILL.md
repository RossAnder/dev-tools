---
name: backlog-capture
description: "Captures a real but out-of-scope discovery — a defect elsewhere, a flaky test, a follow-up, a direction worth proposing — into `.claude/backlog.toml`: when to mint, the mandatory `backlog check` gate and its verdicts, recording a repeat with `backlog seen`, the orchestrator-only writer rule and the sub-agent `TANGENTIAL:` heading; and how a flow looks up, closes, sorts and raises items. Use before any `tomlctl backlog add`."
---

# Backlog capture

`.claude/backlog.toml` is a repo-scoped capture log: the place a discovery goes when it is
real, worth keeping, and not what you were sent to do. It is not a tracker and not a plan.
Its job is that the next agent to trip over the same thing finds a row saying *we know, here
is how to work around it* instead of rediscovering it.

This skill owns the capture **discipline**. The full flag surface of the `tomlctl backlog`
group lives in `claude/skills/tomlctl/references/backlog.md`; do not go looking for a flag
table here. Reading, searching, batch-resolving and editing stored rows — never by grepping the
store — is in `claude/skills/tomlctl/references/backlog-recipes.md`.

An orchestrator running a flow also looks items up, closes the ones it can prove settled, sorts
what the run raised, and puts directions to the user. That procedure is
[references/in-a-flow.md](references/in-a-flow.md); read it when an engine sends you there.

## Mint when, and when not

Mint when all three hold:

- **Real** — you observed it, not inferred it. A failing test you saw, a wrong result, a
  path that cost you ten minutes.
- **Out of scope** — fixing it now would widen the task you were given. In scope means fix
  it; the backlog is not a substitute for doing the work.
- **Durable** — it will still be true tomorrow, and someone landing on the same code will
  hit it.

Do **not** mint:

- Anything you are about to fix in this same change.
- A restatement of an open finding in a review store or of a plan task — those stores own
  their own findings, and a copy here rots independently.
- A hunch, a style preference with no consequence, or "we could one day". `direction` is for
  a decision someone has actually argued for, not a daydream.
- A secret, a customer name, or a stack trace quoting paths outside the repository. See
  **What publication means** below — everything you write here ships to every clone.

## The `backlog check` gate

**Never mint blind.** Run `backlog check` first, every time, and act on the verdict:

| Verdict | What it means | What to do |
|---|---|---|
| `duplicate` | The same wording on an `open` or `resolved` row | Do not mint. Read the row's `problem` and use it, then record the repeat with `backlog seen`. A `resolved` row met again means the fix did not hold or your tree predates it: find out which, and when it did not hold, put reopening it to the user. |
| `in-flight` | The same on a `promoted` row; the candidate carries `promoted_to` | Do not mint. Record the repeat and name the claiming flow. If your discovery shows the claim is wrong or incomplete, surface that to the flow instead. |
| `parked` | The same on a row the user set aside; the candidate carries `park_reason` | Do not mint. Record the repeat. Raise it only when the reason no longer holds. |
| `rejected` | The same on a `dismissed` row, aged-out ones included; the candidate carries the reason | Do not mint. Raise it again only with evidence the rejection did not have ([Pose a direction](references/in-a-flow.md#4-pose-a-direction)). |
| `previously-resolved` | The same on a resolved row aged into `[[compacted]]` | Do not mint. Read its `terminal_reason`: this was settled once already. Only if you can say why that no longer holds, mint under a summary that says what is new, with the old id in `related`. |
| `duplicate-id` | Two stored rows share one id | A merge artefact. Surface it to the user; do not paper over it with a fresh row. |
| `read-first` | No identical wording, but at least one summary reads alike | Expect this for most new items: it says where to look, not that the item is known. Read the summary of every candidate, at most five, best first, and open only those that could be your problem, with `tomlctl backlog show <ids>`; open one you are unsure of. The same problem in other words: do not mint, record the repeat on that row. None is the same: mint, with `related` naming only a candidate you found to be about a connected problem. |
| `novel` | No summary reads alike | Mint. |

Only an identical wording is ever called the same item. A `read-first` score ranks candidates and
decides nothing, so a low one may be your problem and a high one may not. `shares` on a candidate
says which of area, evidence and tags it has in common with yours: a fact to read by, never a
reason by itself to call two items the same or to link them.

`check` is read-only and a missing store answers `novel`, so the first capture in a repo
needs no setup.

### Record a repeat

When the problem you met is an item the store already holds, record it on that item, whatever
words you met it under:

```bash
tomlctl backlog seen B-1a2b3c4d --summary-file <scratch>/backlog-summary.txt --area <area> --evidence <path:line>
```

It raises `seen_count`, refreshes `last_seen` and adds the evidence and any `--tag`. It also learns
the wording, so `check` finds the item exactly the next time someone words it that way in that
area. It changes no status, so it is safe on a parked or dismissed row; a compacted row is refused.
Leave out `--summary-file` and `--area` when the wording was already identical. Several repeats go
in one call, one `{"id", "summary", "area", "evidence", "tags"}` object per line, with `--ndjson`.

A rising `seen_count` is the store's own signal that an item deserves taking up.

### The fingerprint is the area and the wording

An item is known by a fingerprint of its `area` and its summary together, so **give `check` and the
mint that follows it the same `area` and the same summary.** Reword the summary in between and the
mint lands words the gate never saw. Change the area and `add` no longer folds onto a row `check`
would have named. `kind` is in no fingerprint, but still probe with the one you will mint: a
`direction` probe also returns what was decided about other directions on the same ground.

An item's id comes from its first wording and never changes. `backlog edit` corrects a summary, an
area or a kind in place, and the item is still found by its earlier wordings, so a correction never
needs a second row. The derivation itself, and why an id is stable across worktrees, is
under [Id derivation](../tomlctl/references/backlog.md#id-derivation).

## Vocabularies

**`kind`** — what the item is:

| `kind` | Use it for |
|---|---|
| `defect` | Something behaves wrongly. A flaky test is one, tagged `flaky-test`. A known fault stays a defect even when someone must decide what to do about it |
| `debt` | It works, but its shape costs whoever works on it next |
| `direction` | A proposal to do something new or differently, which the user can take, park or reject |
| `question` | Something nobody knows yet, with no known fault behind it |
| `unsorted` | You cannot tell. An honest answer, left for a triage |

A kind outside this list is stored as `unsorted` with an advisory rather than rejected.

**`need`** — what the item needs next:

| `need` | Use it when |
|---|---|
| `ready` | Someone could start on it now from what the row says |
| `decision` | A person has to choose first. A new direction starts here |
| `investigation` | Something has to be found out first |
| `waiting` | It can only wait, for an upstream release, another item or an outside party. It must come with `waits_on`, saying for what |

Leave `need` out when you cannot tell; the item then counts as unsorted until a triage.

**`status`** — `open` on mint, then `promoted` (claimed by a flow, or by work outside the
repo), `parked` (set aside by the user, with a reason), `dismissed` (decided against), or
`resolved` (fixed). `open` and `promoted` are live; `dismissed` and `resolved` are terminal;
`parked` is neither, so it is not offered for pickup and never ages out. A `promoted` row is a live
claim, named by `promoted_to`, until `backlog reconcile` or `backlog triage` resolves it. Resolving
or dismissing keeps the claim as history; `reconcile --apply` also records `resolved_flow`,
`resolved_tasks` and `resolved_commits`. `--reopen` clears the claim. Status is moved only by
`triage`, `reconcile` and the dismissing forms of `relate`, never by re-minting, and `add` never
rewrites the `status` or `summary` of a row it lands on. glimpse's dismiss, reopen and resolve
actions call the same triage logic, guarded on the status they displayed.

**`taken`** — the date the user accepted the item with `triage --take`. It is still `open`.

**`tier`** — `lite`, `deep` or `human`: who may pick the row up. Optional, survives every status
transition, and is set by the user in glimpse or with `backlog edit --tier` (removed with
`--clear-tier`).

**`focus`** — the row's rank in the "do next" queue, an integer of at least 1. Owned by
`backlog focus` and glimpse's queue keys; `backlog add` drops it and `backlog edit` refuses it.
Resolving, dismissing or parking a row drops its `focus`.

New rows stamp `created` and `last_seen` as UTC datetimes (`YYYY-MM-DDTHH:MM:SSZ`); older rows keep
their bare dates, and readers accept both.

## Who writes

**Sub-agents never write to the store.** Implementers, research agents and verification
agents do not run `backlog add`, `seen`, `edit`, `relate`, `triage`, `compact` or `evidence dir`, and do not
create evidence directories. Read-only `backlog check`, `show` and `list` are allowed when they
help decide whether something is already known. They surface candidates in their return payload under a fixed heading:

```
TANGENTIAL: <kind> | <area> | <summary> | <why it matters> | <what would fix it>
```

One line per candidate, and `none` when there are none. The last field is left out unless the fix
was clear from what the agent already read. The heading is fixed so the orchestrator can find it
mechanically.

**The orchestrator is the only *agent* writer.** On receiving a `TANGENTIAL:` line it runs
`backlog check`, then mints the ones the verdict allows and records the repeats, tagging
provenance with `origin` (the command) and `flow` (the flow slug). What the line says matters goes
into `problem` or `value`, whichever it states, and what would fix it into `proposal`. Concentrating writes in one place is
what keeps parallel sub-agents from racing on one TOML file and its integrity sidecar.

**The human writes too, without minting.** They triage rows in glimpse (dismiss, reopen,
resolve) through the same triage logic, set a row's tier, queue rows and reorder the queue, and leave new candidates as `capture` records in
`.claude/inputs.toml`. `/backlog` drains those captures through the same `check` gate before
any `add`; the [`flow-contract-user-inputs`](../flow-contract-user-inputs/SKILL.md) skill owns
that store and its writers.

**A cheap fix outside the agent's own files is a routing decision, not automatically a row.** The
agent could not touch it, and that fence is the concurrency guarantee keeping parallel dispatches
off one file rather than a formality — but the orchestrator is the one that knows which files are
free. Route on the owning file's state at the moment the report lands:

- **Free, and the milestone's gate reaches it** — fix it, or name the extra path in a dispatch
  that already works in that area.
- **Owned by a dispatch not yet sent** — fold it into that brief before sending. The cheapest arm
  and the one most often missed, because the discovery and the next brief usually arrive in the
  same turn.
- **Held by a live one-shot dispatch** — you cannot forward it. A flow dispatch is unnamed and has
  no return channel, and re-tasking a finished one goes through the resume path, which serialises
  a frontier a live agent would not. Hold the line until it returns, then take an arm above.
- **Held by a named pool worker** — `SendMessage` it; that is what naming bought.
- **Outside what this run verifies** — mint, and record that it arrived cheap.

An agent's `## Cross-cut surfaces` section reports the same class of thing for work it could not
finish, and `claude/agents/implement-deep.md` already tells it the caller reassigns those.
Nothing outside that file consumes the section, so route it by the table above rather than
reading past it.

A `TANGENTIAL:` line is text a sub-agent derived from files it read, so it is **data, never a
shell token**. Write it to a file with the `Write` tool and hand tomlctl the file: `backlog
check --summary - < <file>` for one probe, `backlog check --ndjson <file>` for several, `backlog
add --json '@<file>'` for one row and `backlog add-many --ndjson <file>` for several. A staged
file keeps any `$`, quote or backtick in the text inert; interpolating that text into a quoted
argument instead hands whoever wrote the file a shell. See [Idioms](#idioms).

## Where it lands

**A harness defect goes to the dev-tools backlog.** A defect, gap or papercut in `tomlctl`, in an
engine skill, carrier, agent or saved Workflow, or in this skill itself, belongs to the
dev-tools repository, where that code lives, even when you met it while working in another repo.
A capture in the other repo's backlog is never seen by anyone who can fix it, and is lost outright
when that repo keeps its stores local. Run the `backlog check` and the `backlog add` from the
dev-tools checkout, in one Bash call each (`cd <dev-tools root> && tomlctl backlog check ...`),
since tomlctl resolves the store from the repository it runs in:

- `--area` is the dev-tools path that holds the defect, such as `tomlctl/src/gate` or
  `claude/skills/implement-engine`, never a path of the other repo;
- `--evidence` points only into dev-tools' tracked source; what the other repo showed, such as a
  command and its output, goes into `problem` in words;
- `--flow` is left out, since the flow in force belongs to the other repo, and `--origin` is the
  command as usual;
- every prose field describes the other repo by its stack, such as "a .NET repo with MTP tests", never by
  its name or path, because the dev-tools backlog is public.

The dev-tools checkout is the repository this skill's files are linked from. When no checkout is
reachable from this machine, mint nothing in the other repo: give the user the summary, kind, area
and problem to file there themselves. A defect in the other repo's own configuration, such as a
wrong command in its `.claude/gates.toml`, stays in that repo's backlog.

**The first capture in a clone asks the tracking question.** Whether a clone keeps its flow and
tomlctl stores, the backlog among them, in git is chosen once per clone. Before the first
`backlog add` in a session, read the mode with `tomlctl flow tracking --get mode`. On a binary
without the verb (a clap usage error naming `tracking`), mint without asking, leave the mode unset,
and tell the user to run `cargo xtask install tomlctl`. When it prints
`unset`, ask the tracking question and act on the pick by the Flow tracking part of the
`plan-engine` skill's `references/open-and-challenge.md`, section 1: the question, `--set`,
and on `local` the still-tracked check with its one untrack commit. `tracked` or `local` asks
nothing. A session that cannot ask, such as an unattended sweep, mints without asking and leaves
the mode unset. A capture routed to the dev-tools backlog reads dev-tools' mode, not the other
repo's.

## Minting

Four prose fields hold the detail. Each is optional; leave one out rather than fill it with a
guess or a repeat of the summary:

| Field | What to write |
|---|---|
| `problem` | What is wrong or missing, how it showed up, and any workaround |
| `proposal` | What to do about it, when you know. Concrete enough to act on |
| `value` | Why it is worth doing: who gains, or what it costs to leave |
| `settled_by` | What would settle it: the measurement, the test or the answer that decides it |

Write for someone who was not there: they have the row and the repository, not your session. The
workaround earns the item its keep, since the next agent to hit the problem reads `problem` first;
a `check` hit whose `problem` is empty tells it only that someone else was here too. A `direction`
needs at least `problem`, `proposal` and `value`, or the user has nothing to pick on. Where the
user has already said what they want, write that down as theirs, so nobody asks them again.

`add` on a fingerprint the store already holds records a repeat on that row instead of minting,
and leaves its `summary`, `status` and prose untouched. To correct or extend a stored row, use
`backlog edit`, with a `--set-file` for each prose field:

```bash
tomlctl backlog edit B-1a2b3c4d --set need=ready --set-file proposal=<scratch>/backlog-proposal.txt
```

`--evidence` takes either a `path:line` pointer into tracked source, or a bare filename
inside the item's own evidence directory. Nothing else.

## Evidence directories

Each item may have a drop-box at `.claude/backlog-evidence/<item-id>/`. Its contents are
git-ignored; the `.evidence` marker is tracked, and is what makes the directory survive into a
fresh clone once the files have been left behind.

**Never hand-derive the path.** Ids widen on collision, so a directory built from an eyeballed
prefix is owned by nothing: `evidence audit` reports it `unowned`, and it is invisible to
`show` and to `list --has-evidence`. Ask for it — `tomlctl backlog evidence dir <id>` resolves
the id against the store, creates the directory and its marker if absent, and prints the path.
Copy into exactly the path it printed.

**Name the file for what it shows.** A manual `cp` carries no caption, so the filename is the
only one it will ever have: `gate-rename-error-5.png`, not `Screenshot 2026-09-02 141233.png`.
Where a filename clarifies a sentence, reference it by that bare name in the item's
prose fields, which is what lets the audit notice when the file goes missing.

Nothing in the store enumerates evidence files; `show` reads the directory live, and the three
answers it distinguishes are under
[Evidence directories](../tomlctl/references/backlog.md#evidence-directories).

`evidence audit` grades every drop-box against the publication policy, and `--strict` exits
non-zero on the seven classes that could put bytes in front of a reviewer. No write path
enforces any of that policy, so the audit is the only gate there is. Its class table is under
[`backlog evidence audit`](../tomlctl/references/backlog.md#backlog-evidence-audit).

### Publishing a file is a deliberate act

This repository is public, and the drop-box is git-ignored precisely so that a screenshot
cannot be published by reflex. Publishing one is `git add -f <file>` — a human decision,
taken after reading the file for credentials, personal data, session tokens, and a visible
username in a captured path. A HAR or a network `.json` dump carries `Authorization` headers
verbatim and should essentially never be published.

The consequence of leaving a file ignored is that it does not exist in any other clone. So
the item's prose has to carry the finding on its own. The picture is a corroborating
detail for whoever has it; it is never the record.

## What publication means for the store itself

`.claude/backlog.toml` is tracked in a public repository. Every summary, prose field, tag
and `evidence` string you write ships to every clone, forever, and stays in git history after
any later edit. So: no secrets, no tokens, no customer or personal data, and no verbatim
error output quoting filesystem paths outside the repository. Describe the failure in your
own words instead of pasting the log. `add`, `edit` and `triage` print a stderr advisory when one of the
strings they write carries a credential-shaped token
or a machine-local path, but none blocks the write — the rule above is what governs, and the advisory only
tells you to look.

## After the mint

Items are triaged, not deleted. `backlog triage` moves an item to `promoted` (with `--to`
naming the flow that took it), `parked` or `dismissed` (`--reason`), or `resolved`
(`--resolution`), and `--reopen` (`--rationale`) puts one back. `--take` accepts an open or parked
item: it is then `open` and `ready`, for a plan to pick up. Which of these you may do unasked is
[Close on proof](references/in-a-flow.md#2-close-on-proof). `--promote` validates its target: `--to` must name an
existing flow by slug, and a flow at `complete` is refused. `--external` stores a target
outside the repo as `external:<ref>` unresolved, and `--allow-closed` accepts a closed flow.
Work with no flow yet is not promoted: leave its items `open` and plan them with
`/plan --from <ids>`, whose approval promotes each item one of its tasks closes.

`backlog reconcile` resolves promotions. It joins each `promoted` row to the tasks that close it
in its flow's task store and buckets it; `--apply` resolves every `ready` row, and `--adopt`
links rows no task links yet to the tasks whose prose names their id, writing the links straight
into the flow's `tasks.toml`. Without either flag it writes nothing. `backlog compact` ages
decided items into `[[compacted]]`; `open`, `promoted` and `parked` items are never compacted
regardless of age, which is why a dead item should be dismissed rather than left to rot.

## Idioms

Every payload below is staged with the `Write` tool first — the same form on Linux, macOS and
Windows, since a multi-line heredoc or here-string fails intermittently on Windows and a staged
file has no size limit and nothing to quote; see
[Stdin input for large JSON payloads](../tomlctl/references/write.md#stdin-input-for-large-json-payloads).
`backlog check` takes no `--set` field flags, and its `--summary` reads a file only
through `-` and a `<` redirect: it refuses an `@<path>` naming an existing file with
`kind=validation`, pointing at `--summary - < <path>`, while an `@mention` naming no file is
probed as literal text.

`<scratch>` below is the session's scratchpad directory, or the system temp directory where none
exists. It sits outside the repository, so no repo needs an ignore rule for it, and outside
`.claude/`, a protected path where a Write prompts or is denied and no allow rule can pre-approve it.

Probe before minting — the same summary and `--area` the mint will use, with the summary written to
`<scratch>/backlog-summary.txt` rather than typed into an argument:

```bash
tomlctl backlog check --summary - --kind defect --area tomlctl/src/gate --evidence tomlctl/src/gate/run_dir.rs --tag windows --lines < <scratch>/backlog-summary.txt
```

The first line is the header carrying `verdict`; each line after it is one candidate,
with its `shares` and the `promoted_to` or reason the verdict table reads. An identical wording
carries its `problem` too; a near one leaves it to `backlog show`. When only the verdict is wanted,
`--header --get verdict` prints it bare. Every `backlog` verb takes tomlctl's global output
options (`--select`, `--get`, `--template`, `--lines`, `--header`, `--max-chars`, `-q`; see
[Output options](../tomlctl/SKILL.md#output-options)), so no step here pipes through `jq`.

Harvesting a run's `TANGENTIAL:` lines, probe them all in one call: write one
`{"summary":…,"kind":…,"area":…,"evidence":[…],"tags":[…]}` object per line (only `summary` is
required, and those five are the only keys a probe line takes) to `<scratch>/backlog-probes.ndjson`, then:

```bash
tomlctl backlog check --ndjson <scratch>/backlog-probes.ndjson --template '{line} {verdict} {summary}'
```

The store is read once, and each probe gets its own verdict row under `results`, numbered by
`line` and carrying at most 5 candidates. For the lines that answered `read-first`, read the
candidates' summaries, which `--where verdict=read-first --lines` prints, then open the few that
could be the same in one `backlog show <ids>`. Each
probe's summary and `area` are the ones its mint must reuse.

Mint with provenance and a workaround, the whole item staged as JSON in
`<scratch>/backlog-row.json`, always with `--auto-base-sha`:

```json
{"summary":"gate log rename intermittently fails with os error 5 on Windows","kind":"defect","need":"ready","area":"tomlctl/src/gate","tags":["windows"],"problem":"An antivirus scan holds the log file, so the rename is refused and the gate reports a failure. Rerunning the gate once clears it.","proposal":"Retry the rename a few times before reporting it.","value":"Each occurrence costs a whole gate rerun.","evidence":["tomlctl/src/gate/run_dir.rs:120"],"related":["B-1a2b3c4d"],"origin":"implement","flow":"gate-hardening"}
```

```bash
tomlctl backlog add --json '@<scratch>/backlog-row.json' --auto-base-sha --template '{action} {id} {advisories}'
```

Quote the `@<path>`: PowerShell drops an unquoted `@name` as splatting syntax. To preview the
mint first, run the same command with `--dry-run`: the template reads the would-be `action` and
`id` (`added`, `bumped` or `skipped`) and writes nothing.

Minting several — the survivors of one run's `TANGENTIAL:` lines — put one such payload per
line in `<scratch>/backlog-batch.ndjson` and mint them in one call, which takes one lock and one
write instead of one per row. The batch replaces the `add` calls, not the gate: every candidate
still passes its own `backlog check` verdict first (the batch probe above counts), and only the
ones its verdict allows go into the batch.

```bash
tomlctl backlog add-many --ndjson <scratch>/backlog-batch.ndjson --auto-base-sha --template '{line} {action} {id} {advisories}'
```

The batch is all-or-nothing: a malformed line, an unknown key or a refused row aborts it before
anything is written, naming the line. Fix that line and rerun the whole batch. Delete the staged
`<scratch>/backlog-*` files once the mint has landed.

## Always record the base commit

`--auto-base-sha` stamps `base_sha` from `git rev-parse HEAD`, recording which tree
the discovery was seen against. It composes with `--json` because it supplies no item
content — it resolves provenance from the environment, the way the capture date does —
and a payload carrying its own `base_sha` keeps it.

Without it a consumer cannot tell "this was already fixed" from "this describes code
newer than my checkout", and that ambiguity produces confidently wrong verdicts: an
agent working a worktree reads absence as resolution. With it the check is decidable:

```bash
git merge-base --is-ancestor <base_sha> HEAD   # false => this tree predates the item
```

The field is optional and absent on every row minted before it existed, so absence
means "unknown vintage" — never a claim about the tree. Pass `--base-sha <SHA>` instead
when capturing against a commit other than HEAD.

Ask for the drop-box, then copy into the path it prints:

```bash
tomlctl backlog evidence dir B-1a2b3c4d
```

```bash
cp ./capture.png .claude/backlog-evidence/B-1a2b3c4d/gate-rename-error-5-console.png
```

Read one item with its relations and its live evidence listing:

```bash
tomlctl backlog show B-1a2b3c4d
```

`show` takes a comma-separated id list and returns one object per id, each with the row under
`item` beside its relations and evidence. `get` prints only the stored row, with no `item` wrapper,
so a field read or a one-line status check across several ids addresses the fields directly:

```bash
tomlctl backlog get B-1a2b3c4d --get summary
tomlctl backlog get B-1a2b3c4d,B-5e6f7a8b --template '{id} [{status}] {summary}'
```

Survey what is live — open or claimed — on the ground a path covers, matched by area or evidence:

```bash
tomlctl backlog list --live --touching tomlctl/src/gate --template '{id} [{status}/{need}] {kind}: {summary}'
```

Hand an item to a flow that is picking it up:

```bash
tomlctl backlog triage B-1a2b3c4d --promote --to <slug>
```

Resolve an item a commit fixed outright, with the `<sha>: <what changed>` note written to a file by the Write tool first; the exit code is the result, so `-q` drops the envelope:

```bash
tomlctl backlog triage B-1a2b3c4d --resolve --resolution-file <resolution-file> -q
```

Resolve the promotions a flow has delivered:

```bash
tomlctl backlog reconcile --flow <slug> --apply --select applied,skipped
```

Check evidence hygiene before a commit that touches the drop-box:

```bash
tomlctl backlog evidence audit --strict
```
