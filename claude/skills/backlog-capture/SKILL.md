---
name: backlog-capture
description: "Captures a real but out-of-scope discovery — a flaky test, a bug elsewhere, a follow-up, an annoyance — into `.claude/backlog.toml`: when to mint, the mandatory `backlog check` gate and its verdicts, the orchestrator-only writer rule and the sub-agent `TANGENTIAL:` heading. Use before any `tomlctl backlog add`."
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
- A restatement of an open item in a review or optimise ledger, a plan task, or a lumina
  work item — those stores own their own findings, and a copy here rots independently.
- A hunch, a style preference with no consequence, or "we could one day". `direction` is for
  a decision someone has actually argued for, not a daydream.
- A secret, a customer name, or a stack trace quoting paths outside the repository. See
  **What publication means** below — everything you write here ships to every clone.

## The `backlog check` gate

**Never mint blind.** Run `backlog check` first, every time, and act on the verdict:

| Verdict | What it means | What to do |
|---|---|---|
| `duplicate` | Exact fingerprint match on an `open`, `resolved` or `dismissed` row | Do not mint. `add` would only bump `seen_count`. Read the row's `context` and use it. |
| `in-flight` | Exact fingerprint match on a `promoted` row; the candidate carries `promoted_to` | Do not mint. Name the claiming flow. If your discovery shows the claim is wrong or incomplete, surface that to the flow instead. |
| `previously-resolved` | Fingerprint matches a row aged into `[[compacted]]` | Do not mint. Read the compacted row's `context` — this was decided once already. Mint only if you can say why the decision no longer holds. |
| `duplicate-id` | Two stored rows share one id | A merge artefact. Surface it to the user; do not paper over it with a fresh row. |
| `likely-duplicate` | Summaries are near-identical by character trigram | Read the named candidate in full. Mint only if yours is genuinely a different problem. |
| `related` | Shares wording, an area prefix, or tags | Mint. Pass `--related <the candidate id>` only for a candidate whose `reason` is wording or a tag, or one whose `summary` you read and found to be about the same problem; a candidate matched on its area alone gets no edge. |
| `novel` | Nothing close | Mint. |

`check` is read-only and a missing store answers `novel`, so the first capture in a repo
needs no setup.

### The fingerprint includes kind and area

The id is derived from `kind`, `area` and the summary together, so **`check` and the mint that
follows it must be given the same `--kind` and `--area`.** Change either between the two calls
and you probed a different fingerprint than you are about to write: the gate returns `novel`
and the mint lands a second row for a known issue. This is the single most common way to
defeat the gate.

A rephrased summary is a different fingerprint too, so reuse the wording the store already has
rather than improving it. The derivation itself, and why an id is stable across worktrees, is
under [Id derivation](../tomlctl/references/backlog.md#id-derivation).

## Vocabularies

**`kind`** — `bug`, `flaky-test`, `debt`, `direction`, `annoyance`, `question`, `other`.
Anything unrecognised is coerced to `other` with a warning rather than rejected, so a typo
mints a real but badly-filed row; spell it deliberately.

**`status`** — `open` on mint, then `promoted` (claimed by a flow or plan), `dismissed`
(decided against), or `resolved` (fixed). `open` and `promoted` are live; `dismissed` and
`resolved` are terminal. A `promoted` row is a live claim, named by `promoted_to`, until
`backlog reconcile` or `backlog triage` resolves it. Resolving or dismissing keeps the claim as
history; `reconcile --apply` also records `resolved_flow`, `resolved_tasks` and
`resolved_commits`. `--reopen` clears the claim. Status is moved only by `triage` and
`reconcile`, never by re-minting, and `add` never rewrites the `status` or `summary` of a row it
lands on. glimpse's dismiss, reopen and resolve actions call the same triage logic, guarded on
the status they displayed.

**`tier`** — `lite`, `deep` or `human`: who may pick the row up. Optional, survives every status
transition, and is set by the user in glimpse or with `backlog edit --tier` (removed with
`--clear-tier`); it is never part of the capture's fingerprint.

**`focus`** — the row's rank in the "do next" queue, an integer of at least 1. Owned by
`backlog focus` and glimpse's queue keys; `backlog add` drops it and `backlog edit` refuses it.
Resolving or dismissing a row drops its `focus`.

New rows stamp `created` and `last_seen` as UTC datetimes (`YYYY-MM-DDTHH:MM:SSZ`); older rows keep
their bare dates, and readers accept both.

## Who writes

**Sub-agents never write to the store.** Implementers, research agents and verification
agents do not run `backlog add`, `relate`, `triage`, `compact` or `evidence dir`, and do not
create evidence directories. Read-only `backlog check`, `show` and `list` are allowed when they
help decide whether something is already known. They surface candidates in their return payload under a fixed heading:

```
TANGENTIAL: <kind> | <area> | <summary> | <why it matters>[ | cheap-in-file]
```

One line per candidate, and `none` when there are none. The heading is fixed so the
orchestrator can find it mechanically.

The optional fifth field `cheap-in-file` reports two facts the agent already knows: the fix needs
no research or design pass of its own, and it lands entirely inside a file that agent's own
cluster already touched. `claude/agents/implement-deep.md` and `implement-lite.md` define it and
hold the emitting half. The agent leaves the thing unfixed either way, because it holds only two
of the three factors.

**The orchestrator is the only *agent* writer.** On receiving a `TANGENTIAL:` line it runs
`backlog check`, then mints the ones the verdict allows, tagging provenance with
`--origin <the command>` and `--flow <the flow slug>`. Concentrating writes in one place is
what keeps parallel sub-agents from racing on one TOML file and its integrity sidecar.

**The human writes too, without minting.** They triage rows in glimpse (dismiss, reopen,
resolve) through the same triage logic, set a row's tier, queue rows and reorder the queue, and leave new candidates as `capture` records in
`.claude/inputs.toml`. `/backlog` drains those captures through the same `check` gate before
any `add`; the [`flow-contract-user-inputs`](../flow-contract-user-inputs/SKILL.md) skill owns
that store and its writers.

**A `cheap-in-file` line is a fix candidate before it is a mint candidate.** The agent supplied
two of the three factors; the orchestrator holds the third — whether this run's verification
already exercises that file. Where it does, FIX IT IN PLACE and do not mint. A row costs a
`check`, a mint, a dispatch to fix it later and a triage to close it: four writes and a round
trip for an edit measured in lines, landing in a file already open and already being tested.

Mint instead when the file sits outside what this run verifies, when the fix turns out to need a
decision, or when it grows past the file the agent named — and record in the row that it arrived
`cheap-in-file` and was deferred, so the next reader knows the size was assessed rather than
assumed. Minting every `cheap-in-file` line regardless is how a sweep closes fewer rows than it
opens; dropping one without either fixing or minting is the only outcome that loses the
discovery.

**A cheap fix outside the agent's own files is a routing decision, not automatically a row.** The
agent could not touch it, and that fence is the concurrency guarantee keeping parallel dispatches
off one file rather than a formality — but the orchestrator is the one that knows which files are
free. Route on the owning file's state at the moment the report lands:

- **Free, and this run's verification reaches it** — fix it, or name the extra path in a dispatch
  that already works in that area. `flow-contract-apply-constraints`' `FILE-BUDGET: <N |
  unlimited> for <ids>` header is the apply flows' existing form for granting a wider scope; note
  the orchestrator writes it into the prompt, the agent files do not document it.
- **Owned by a dispatch not yet sent** — fold it into that brief before sending. The cheapest arm
  and the one most often missed, because the discovery and the next brief usually arrive in the
  same turn.
- **Held by a live one-shot dispatch** — you cannot forward it. A flow dispatch is unnamed and has
  no return channel, and re-tasking a finished one goes through the resume path, which serialises
  a frontier a live agent would not. Hold the line until it returns, then take an arm above.
- **Held by a named pool worker** — `SendMessage` it; that is what naming bought.
- **Outside what this run verifies** — mint, and record that it arrived cheap.

An agent's `## Cross-cut surfaces` section reports the same class of thing for work it could not
finish, and `claude/agents/implement-deep.md` already tells it the orchestrator reassigns those.
Nothing outside that file consumes the section, so route it by the table above rather than
reading past it.

A `TANGENTIAL:` line is text a sub-agent derived from files it read, so it is **data, never a
shell token**. Write it to a file with the `Write` tool and hand tomlctl the file: `backlog
check --summary - < <file>` for one probe, `backlog check --ndjson <file>` for several, `backlog
add --json '@<file>'` for one row and `backlog add-many --ndjson <file>` for several. A staged
file keeps any `$`, quote or backtick in the text inert; interpolating that text into a quoted
argument instead hands whoever wrote the file a shell. See [Idioms](#idioms).

## Where it lands

**A harness defect goes to the dev-tools backlog.** A defect, gap or papercut in `tomlctl`, in a
v2 engine skill, carrier, agent or saved Workflow, or in this skill itself, belongs to the
dev-tools repository, where that code lives, even when you met it while working in another repo.
A capture in the other repo's backlog is never seen by anyone who can fix it, and is lost outright
when that repo keeps its stores local. Run the `backlog check` and the `backlog add` from the
dev-tools checkout, in one Bash call each (`cd <dev-tools root> && tomlctl backlog check ...`),
since tomlctl resolves the store from the repository it runs in:

- `--area` is the dev-tools path that holds the defect, such as `tomlctl/src/gate` or
  `claude/skills/implement-v2-engine`, never a path of the other repo;
- `--evidence` points only into dev-tools' tracked source; what the other repo showed, such as a
  command and its output, goes into `--context` in words;
- `--flow` is left out, since the flow in force belongs to the other repo, and `--origin` is the
  command as usual;
- `--context` describes the other repo by its stack, such as "a .NET repo with MTP tests", never by
  its name or path, because the dev-tools backlog is public.

The dev-tools checkout is the repository this skill's files are linked from. When no checkout is
reachable from this machine, mint nothing in the other repo: give the user the summary, kind, area
and context to file there themselves. A defect in the other repo's own configuration, such as a
wrong command in its `.claude/gates.toml`, stays in that repo's backlog.

**The first capture in a clone asks the tracking question.** Whether a clone keeps its flow and
tomlctl stores, the backlog among them, in git is chosen once per clone. Before the first
`backlog add` in a session, read the mode with `tomlctl flow tracking --get mode`. On a binary
without the verb (a clap usage error naming `tracking`), mint without asking, leave the mode unset,
and tell the user to run `cargo xtask install tomlctl`. When it prints
`unset`, ask the tracking question and act on the pick by the Flow tracking part of the
`plan-v2-engine` skill's `references/open-and-challenge.md`, section 1: the question, `--set`,
and on `local` the still-tracked check with its one untrack commit. `tracked` or `local` asks
nothing. A session that cannot ask, such as an unattended sweep, mints without asking and leaves
the mode unset. A capture routed to the dev-tools backlog reads dev-tools' mode, not the other
repo's.

## Minting

The field that earns the item its keep is `--context`: how to work around the issue, or what
the next reader should do first. A `check` hit whose `context` is empty tells the next agent
only that someone else was here too.

`--on-duplicate bump` is the default and the right one: on a fingerprint collision it
increments `seen_count`, refreshes `last_seen`, and unions `tags` and `evidence`, leaving
`summary` and `status` untouched. A rising `seen_count` is the store's own signal that an
item deserves promoting.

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
only one it will ever have: `pty-spawn-error-5.png`, not `Screenshot 2026-09-02 141233.png`.
Where a filename clarifies a sentence, reference it by that bare name in the item's `context`
prose, which is what lets the audit notice when the file goes missing.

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
the item's `context` prose has to carry the finding on its own. The picture is a corroborating
detail for whoever has it; it is never the record.

## What publication means for the store itself

`.claude/backlog.toml` is tracked in a public repository. Every `summary`, `context`, `tag`
and `evidence` string you write ships to every clone, forever, and stays in git history after
any later edit. So: no secrets, no tokens, no customer or personal data, and no verbatim
error output quoting filesystem paths outside the repository. Describe the failure in your
own words instead of pasting the log. `add` and `edit` print a stderr advisory when a
`summary`, `context`, `tag` or `evidence` string they write carries a credential-shaped token
or a machine-local path, but neither blocks the write — the rule above is what governs, and the advisory only
tells you to look.

## After the mint

Items are triaged, not deleted. `backlog triage` moves an item to `promoted` (with `--to`
naming the flow or plan that took it), `dismissed` (`--reason`), or `resolved`
(`--resolution`), and `--reopen` (`--rationale`) puts one back. `--promote` validates its
target: `--to` must name an existing flow or plan, and a flow at `review` or `complete` is
refused. `--external` stores a target outside the repo as `external:<ref>` unresolved, and
`--allow-closed` accepts a closed flow. For a flow that does not exist yet, bootstrap a seed
flow (below) and promote to it.

`backlog reconcile` resolves promotions. It joins each `promoted` row to the tasks that close it
in its flow's task store and buckets it; `--apply` resolves every `ready` row, and `--adopt`
links rows no task links yet to the tasks whose prose names their id. Without either flag it
writes nothing. `backlog compact` ages decided items into `[[compacted]]`; `open` and
`promoted` items are never compacted regardless of age, which is why a dead item should be
dismissed rather than left to rot.

### Seed flows

A seed flow is a draft flow bootstrapped to carry promotions before anyone has planned the
work. Its plan is a stub carrying the marker line `<!-- backlog-seed -->`:

```markdown
# Plan: <title>
<!-- backlog-seed -->

## Context

- B-1a2b3c4d — <summary>
- B-5e6f7a8b — <summary>
```

Write the stub to `<plans_dir>/<slug>.md`, then bootstrap and promote:

```bash
tomlctl flow init --slug <slug> --plan <plans_dir>/<slug>.md
tomlctl flow active remove --slug <slug>
tomlctl backlog triage <ids> --promote --to <slug>
```

Pass no `--scope` or `--branch` to `flow init`, and drop the registry entry it writes: flow
resolution also reads every non-complete flow on disk, registered or not, so a seed carrying a
scope or branch would match work it has nothing to do with. `/plan-new --backlog` lists the seeds
and plans the chosen one, writing the approved plan over the stub so the flow and its claims
carry over.

## Idioms

Every payload below is staged with the `Write` tool first — the same form on Linux, macOS and
Windows, since a multi-line heredoc or here-string fails intermittently on Windows and a staged
file has no size limit and nothing to quote; see
[Stdin input for large JSON payloads](../tomlctl/references/write.md#stdin-input-for-large-json-payloads).
`backlog add` and `backlog check` take no `--set` field flags, and `--summary` reads a file only
through `-` and a `<` redirect: `backlog check` refuses an `@<path>` naming an existing file with
`kind=validation`, pointing at `--summary - < <path>`, while an `@mention` naming no file is
probed as literal text.

`<scratch>` below is the session's scratchpad directory, or the system temp directory where none
exists. It sits outside the repository, so no repo needs an ignore rule for it, and outside
`.claude/`, a protected path where a Write prompts or is denied and no allow rule can pre-approve it.

Probe before minting — same `--kind` and `--area` the mint will use, with the summary written to
`<scratch>/backlog-summary.txt` rather than typed into an argument:

```bash
tomlctl backlog check --summary - --kind flaky-test --area lumina/server/src/pty --tag pty --lines < <scratch>/backlog-summary.txt
```

The first line is the header carrying `verdict`; each line after it is one whole candidate,
with the `promoted_to` and `context` the verdict table reads. When only the verdict is wanted,
`--header --get verdict` prints it bare. Every `backlog` verb takes tomlctl's global output
options (`--select`, `--get`, `--template`, `--lines`, `--header`, `--max-chars`, `-q`; see
[Output options](../tomlctl/SKILL.md#output-options)), so no step here pipes through `jq`.

Harvesting a run's `TANGENTIAL:` lines, probe them all in one call: write one
`{"summary":…,"kind":…,"area":…,"tags":[…]}` object per line (only `summary` is required, and
those four are the only keys a probe line takes) to `<scratch>/backlog-probes.ndjson`, then:

```bash
tomlctl backlog check --ndjson <scratch>/backlog-probes.ndjson --template '{line} {verdict} {summary}'
```

The store is read once, and each probe gets its own verdict row under `results`, numbered by
`line` and carrying at most 5 candidates; `--lines --max-chars 120` shows the candidates
themselves without their full `context`. Each probe's `kind` and `area` are the ones its mint
must reuse.

Mint with provenance and a workaround, the whole item staged as JSON in
`<scratch>/backlog-row.json`, always with `--auto-base-sha`:

```json
{"summary":"conpty spawn intermittently fails with CreateProcessW error 5","kind":"flaky-test","area":"lumina/server/src/pty","tags":["pty"],"context":"Empty PATH entry in HKLM; set LUMINA_CLAUDE_BIN to an absolute path to work around it.","evidence":["lumina/server/src/pty/spawn.rs:214"],"related":["B-1a2b3c4d"],"origin":"implement","flow":"lumina-pty-hardening"}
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
cp ./capture.png .claude/backlog-evidence/B-1a2b3c4d/conpty-error-5-console.png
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

Survey what is live — open or claimed — under an area:

```bash
tomlctl backlog list --live --area-prefix lumina/server --template '{id} [{status}] {kind}: {summary}'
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
