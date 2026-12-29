# Compose — stage 3, and the stage 5 decisions

Composition is the run's core judgement step and the one stage nothing below you can do. `tomlctl` proposes a deterministic coverage map from the signals and the catalogue; you decide what the change actually needs, edit the map with a reason for every change, and account for everything you leave out. Every matched concern and every scope file ends up either in a cell or under a waiver, and `review run finish` refuses until that holds.

Your inputs are the surveyor's digest, `profile.md`, the proposal and the digest. You never read lens, facet or method bodies: a concern's id, its owned tags and the proposal's reasons are enough to compose with, and the agents read the bodies from the paths their cell binds.

Pass `--scope <scope>` in place of `--slug <slug>` for a flow-less store in every command below.

## 1. Judged candidates

The surveyor proposed judged signals (`trust-boundary`, `hot-path`, `new-seam`, any `project:` judged signal), each with evidence paths. Judged signals activate lenses (`trust-boundary` activates `security`; `new-seam` activates `contrarian`), so a careless accept spends cells and a careless reject drops coverage. Accept a candidate when its evidence paths show the thing its name says, inside the scope:

- `trust-boundary` — the change parses, deserialises, authorises or executes input that crosses a process, network, file or user boundary;
- `hot-path` — the code runs per request, per row, per file or inside a loop whose size the workload sets;
- `new-seam` — the change introduces an interface, trait, extension point or module boundary other code will build on.

Reject a candidate whose evidence shows only a name match or test code, and reject any candidate that cites a file outside the scope, whatever its other paths show: the surveyor cites only scope files, so an outside path means its reading left the change. Record every decision; an unrecorded candidate looks undecided in the run record:

```bash
tomlctl review run update <run> --slug <slug> --set-json 'signals=[{"name":"trust-boundary","accepted":true},{"name":"hot-path","accepted":false}]'
```

Only `accepted` may change on an existing judged signal; a retry of the same call is a no-op.

## 2. The proposal

```bash
tomlctl review plan --run <run> --slug <slug> --propose --accept-signals trust-boundary --lens +contrarian --lens -doc-drift --context-free --reserve <n> --out <run-dir>/proposal.ndjson
```

- `--accept-signals` names the candidates you accepted, comma-separated; omit it when you accepted none.
- `--lens` repeats once per user `--lens` flag, passed through unchanged; omit it when the user gave none.
- Add no lens yourself because the run is bound to a flow. On a code-family run whose flow has a `plan.toml`, the catalogue's `flow_at` key already owes `intent-fidelity` at every depth and `duplication` at `standard` and `deep`, each a cell or a waiver. A user's `--lens -<id>` still takes one out of the proposal, and the run then needs a waiver for it (section 6) that names the user's flag as its reason.
- `--context-free` is passed at `standard` and `deep` on a code run with a diff: the proposal then emits the context-free correctness cells itself (one per code-kind correctness slice, merged down to at most max(1, ceil(ceiling/6)) cells, admitted right after the floor lenses). Never append context-free rows of your own.
- `--reserve <n>` leaves `n` cells of the ceiling free for cells added after the proposal: pass the follow-up allowance of the depth (standard 1, deep 2; quick 0), so a follow-up wave fits. The summary reports `reserve`, `mechanical_pool` and `context_free`.
- `--out` keeps the proposal in the run directory, where you edit it.

The proposal is deterministic and admits in phases: first judgement lenses and the context-free cells (floor lenses first, then lenses `--lens +<id>` or the project config forces in, then lenses `flow_at` owes to a flow-bound run, then signal-tier lenses whose signals matched, then lenses whose `always_at` is the run's depth, then candidate lenses ordered by how many of their signals matched), then the mechanical sweeper pool, then repeat passes. Slices are kind-aware: judgement lenses are sliced by subsystem, `security` sits where the trust-boundary evidence points, and `test-gaps` covers changed code and its tests. Same-mode concerns with identical slices are bundled, and every row carries `reason = "proposed"`. The ceiling is about one cell per 100 changed lines, floor 3, capped by the depth; the proposal never emits more cells than the ceiling minus the cells already planned and minus `--reserve`, check cells included, and it never cuts a lens the signals matched. Sweeper cells share a pool of ceil(ceiling/4) cells. Repeat cells (`pass = 2`) are added at `standard` and `deep` from the room left over, hotspot cells first, then floor cells. `over_cap` lists the sweeper cells the pool merged past 40 files. It also carries an estimated agent count, and lists the matched concerns that missed the ceiling under `unselected`, a cut check as `check:<id>` with reason `ceiling`. A concern an earlier wave's cell already carries is never listed as a ceiling cut. In the plan family, `plan-executor` cells hold up to 4 tasks each and sit outside the ceiling.

Read it with the Read tool. The rows are the cells you will write; each holds `slice`, `concerns`, `agent`, `reason`, and where present `pass`, `question` and `facets`.

## 3. Editing the map

Edit `<run-dir>/proposal.ndjson` into the wave's cell file, `<run-dir>/payloads/cells-w1.ndjson`. Leave a proposed row unchanged unless you can say why; every row you change, add or drop gets a reason. A changed or added row's `reason` replaces `proposed` with that reason in a sentence a later reader of `review stats` can act on. A dropped concern is accounted for by a waiver (section 6).

### Re-slicing

The proposal slices by rule; you slice by risk.

- **Hotspots get their own cell.** A churn hotspot from the surveyor's `hotspots:` that the proposal grouped with quiet files moves to a cell of its own, with the same concerns.
- **Split a slice a single agent cannot hold.** A `per-subsystem` slice spanning many unrelated files, or a judgement lens's whole-scope slice over a large diff, splits along the subsystems `profile.md` names. Re-split a judgement slice only by subsystem, and only when a proposal slice is still too wide for one agent. Sweeper cells arrive already pooled; re-split only an `over_cap` cell, and only when the ceiling has room for the extra cell.
- **Merge slivers.** Two one-file cells with the same concerns over closely coupled files become one; the saved cell can go to a probe or a candidate lens.
- **Keep slices repo-relative.** A slice entry is a path, a glob, or for `plan-executor` cells a task ref; never a directory outside the scope.

### Bundling

A cell bundles up to three concerns of one mode (two at `deep`); `review plan` refuses a mixed-mode bundle, a `probe:` concern bundled with anything, and a `check:` concern bundled with anything but other checks, of which a cell holds three at most.

- Bundle concerns that read the same code the same way (`correctness` with `type-design`; `idioms` with `duplication`), so one agent's reading serves both.
- Separate concerns that compete for attention on a risky slice: on a hotspot, `correctness` alone beats `correctness` plus two others.
- Never bundle across modes: `ripple` and `hygiene` are mechanical and go to `review-sweeper`; judgement lenses go to `review-finder` (or `review-finder-cf` for a context-free `correctness` cell); `plan-executor` is its own mode.

### Probes

A probe is a question the change raises that no catalogue lens owns. Add a `probe:<slug>` cell wherever the profile, the hotspots or the diff show such a risk: a retry loop with no backoff cap, a migration with no rollback, a cache with no invalidation story. Do not write a probe for a risk a lens already owns; re-slice that lens instead.

- `concerns` is exactly `["probe:<slug>"]`, the slug lowercase letters, digits and `-`.
- `question` is one paragraph: what could go wrong, where, and what would show it. The finder runs the method skill's probe template on it.
- `agent` is `review-finder`, never `review-finder-cf`, which takes only a `correctness` cell.
- `reason` opens with the nearest concern tag, `nearest <tag>:`, then why no lens covers it. Probe promotion is judged from recurring tags across runs, so pick the closest tag from the vocabulary's concern tags.

**User probes.** Each `--probe "<question>"` the user gave becomes one probe cell: write the question as given, slice it to where it applies (the whole scope when it names nowhere), and give it the reason `user probe`. A user probe is never dropped or merged into a lens cell.

### Facet edits

`review plan` attaches facets where a cell's slice meets the facet's signal roots and the cell's lenses are in the facet's `attaches_to`. Edit with `facets` on the row: `"+<id>"` attaches one the roots missed (a TypeScript file vendored under a Rust root), `"-<id>"` removes one that does not apply (the `tokio` facet on a slice that only names the runtime in a comment). Give the reason in the row's `reason`.

### Plan family

- Keep the proposed `plan-executor` cells; edit only their task selection, within the depth envelope's plan-executor row (L and M tasks first).
- Keep the cell-run checks (`two-control-probe`, `falsifiability`, `acceptance-contradiction`) exactly as the proposal composes them into the `plan-checks` cell on `review-finder`. Do not hand-compose them.

### The ceiling

The depth's cell ceiling counts every wave, repeat cells included; plan-executor cells sit outside it. `review plan --ndjson` refuses a wave whose cells would pass the ceiling, writes nothing and names the numbers. Edits that add cells must stay within it: drop a candidate-tier cell, merge slivers, or cut a repeat pass first. Never drop a floor lens to make room; floor lenses run on every run of their family.

To go over the ceiling, ask the user with `AskUserQuestion`, by the `dialogue` skill's question rule; never otherwise. Offer "Go over the ceiling" with the numbers and why the change needs the extra cells in its description, and "Stay within it" as the leave-it option, the recommended one first. On "Go over the ceiling", stage the reason with the Write tool as a reason file under `<run-dir>/payloads/`: that description, or the user's note when they wrote one, never a second ask. Then append with it:

```bash
tomlctl review plan --run <run> --slug <slug> --ndjson <run-dir>/payloads/cells-w<n>.ndjson --over-ceiling-file <run-dir>/payloads/over-ceiling-w<n>.md
```

The override is recorded on the run and shown in the report and in `review stats`.

### Family deltas

The carrier adds its own cells here, written into the same cell file with the reason the carrier gives. `/review`'s context-free correctness cells are no longer one of them: they come from `--propose --context-free`.

### Copies-only runs

On a `--copies` run, skip section 2 and the rest of this section. Write `<run-dir>/payloads/cells-w1.ndjson` by hand, with these cells and no others: no floor lens, no context-free cell, no repeat pass. A `--lens` flag has no effect here; say so in the run's opening lines when the user gave one.

| What the folder holds | Cells | `question` |
|---|---|---|
| Code | `["duplication"]`, one per sub-folder or language group | `Copies-only run: which copies are already in this slice, whoever wrote them and whenever?` |
| Prose that guides a reader, such as skills, agent bodies and docs | `["doc-consolidation"]`, one per sub-folder | `Copies-only run: no doc has changed, so read every doc in this slice as one that grew. Which guidance is already written twice? Report a copy only when the two tell a reader different things, and no obsolete docs.` |
| Whatever a `--probe` asks about | one `probe:<slug>` cell each, as under User probes | the user's, as given |

- Every cell's `agent` is `review-finder`, and its `reason` is `copies only` (`user probe` for a probe).
- Write each `question` as the table has it: the `duplication` lens counts copies that were already there only when its cell's question opens `Copies-only run`.
- No line has changed, so size cells by files: about 60 to a cell. Join small sub-folders, split a large one, and give files lying directly in the folder to one of the cells. When the map would pass the ceiling, make the cells larger first.

Sections 4 to 7 then hold as written, with two points of their own. In section 6, waive every concern the digest lists, `correctness` and `ripple` included, with the reason `copies only`, and waive by `file`, a glob where it fits, whatever is neither code nor prose. In section 7, a follow-up lens cell keeps its lens and the opening words of its question, and a `doc-consolidation` one also keeps the limit that a copy is reported only when the two tell a reader different things.

## 4. The agent-count statement

Recompute the estimate for the edited map with the proposal's formula: cells, plus 1 surveyor, plus one verifier batch per cell, plus one checker batch per 20 expected cleanup rows (counted as 5 per cell), plus the one `verification` dispatch that carried every baseline command. State it in your message before launching: `expected agents: <n> (<cells> cells)`. When it exceeds 25, add one sentence saying why the change needs that breadth; when you cannot justify it, cut cells until you can.

## 5. Confirm at deep

At `deep` only, show the user the composed map before writing it: one line per cell (id-to-be, slice, concerns, agent), the expected agent count and its justification, and the waivers you intend. Ask with `AskUserQuestion`, by the `dialogue` skill's question rule: "Launch as composed (Recommended)", with the map shown in chat before the question, and "Leave it", ending the question "or pick Other and tell me what to adjust". On an adjustment given under Other, apply it and ask again over the new map. "Leave it" writes no map and launches nothing: the run stays open, and the close names it as not launched.

An empty answer (a headless session, or one auto-resolved on inactivity) launches the map as composed, the one exception to the `dialogue` rule that never answers for the user, because the user chose `deep` for this run; the close summary records that the map was not confirmed. At `quick` and `standard`, state the map in one line per cell and launch without asking.

## 6. Writing the map and the waivers

Write the cells, then read what landed:

```bash
tomlctl review plan --run <run> --slug <slug> --ndjson <run-dir>/payloads/cells-w1.ndjson
```

It validates every row, binds each concern's content hash, path and methods, attaches facets, applies your facet edits, and appends the cells as `C<n>` with status `assigned`. A refused row is reported with its reason: fix it and resubmit only the refused rows, because a call appends. Keep each minted cell id with its `agent`; that list is the wave's `cells` for stage 4.

Then read the digest's accounting:

```bash
tomlctl review digest --run <run> --slug <slug>
```

It lists the **unselected** matched concerns and the **unsliced** scope files without a waiver. A concern a project disabled shows as `disabled` and needs no waiver. Write one waiver per listed item, as a JSON array with the Write tool to `<run-dir>/payloads/waivers.json`:

```json
[
  {"concern": "doc-consolidation", "reason": "doc-growth matched on CHANGELOG.md only; no prose in scope duplicates another doc"},
  {"file": "tomlctl/README.md", "reason": "prose only; doc-drift covers the code it describes"}
]
```

```bash
tomlctl review run update <run> --slug <slug> --set-json waivers=@<run-dir>/payloads/waivers.json
```

Each waiver names exactly one `concern` or one `file`, and a repeated key replaces its reason. A reason says why the concern cannot matter here, or what else covers it. A waiver given only for budget says so plainly, `ceiling: 16 cells at standard; correctness and security took priority`, so `review stats` can tell a judgement from a squeeze. Re-read the digest until it lists nothing unwaived.

## 7. Follow-up and mop-up — the stage 5 decisions

After each wave, `review resolve` and `review digest --since-wave <wave>` give you the wave's outcome. Decide in this order.

### Mop-up first

An **unverified id** in the digest is a finding whose verification did not land: a lost return, a restarted agent, a checker batch that never came back, an unknown route. A mop-up is not a new wave of cells; it dispatches verifiers and checkers from the store, per `agent-waves.md` (Mop-up). Run it whenever the digest lists an unverified id, at every depth, and before deciding a follow-up. An id that fails a second mop-up stays unverified and is named in `run finish --incomplete-file`.

A cell still `assigned` after its agent notified gets one re-dispatch with the identical prompt (`agent-waves.md`, The wave barrier). A cell that fails twice is a follow-up candidate, not a mop-up.

### Duplicates

The digest's `duplicate_candidates` are pairs from different cells whose places match. The plain digest prints only their count; when it is above zero, read the pairs themselves:

```bash
tomlctl review digest --run <run> --slug <slug> --since-wave <wave> --with duplicates,ruled-out
```

A candidate is a question, never a fold: decide each pair, and write one line of reasoning per pair, `<a>/<b>: linked <dup>=<target> — <why>` or `<a>/<b>: distinct — <why>`, with the Write tool to `<run-dir>/payloads/duplicates-w<wave>.md`.

- **The same defect** — one failure, one fix, whatever lens or wording each cell gave it. Link it, the later-verified or weaker-evidenced row as the duplicate:

  ```bash
  tomlctl review resolve --run <run> --slug <slug> --same-as F12=F7 --same-as F15=F9
  ```

  Each `--same-as` sets the duplicate's `same_as` and resolves the pair in the same call by the target's status table, whatever wave the duplicate is in. A pair listed under `pending` is still awaiting the duplicate's verdicts; it resolves at the next `review resolve` once they land. One refused pair refuses the whole call and writes nothing: read the reasons, drop or fix that pair, and rerun.
- **Distinct** — the same place, but a different failure or a different fix. Leave the pair alone; both rows are applied separately.

A linked pair leaves the digest once the two rows' `same_as` / `merged_into` chains meet. Settle duplicates before triage: a duplicate linked here becomes `merged` and leaves `open`, so `/apply` schedules only its target, while an unlinked true duplicate is scheduled as a second fix of the same defect.

### Rule-out hits

Each `ruled_out_hits` row is a finding whose place another cell recorded as deliberate, with that cell's reason. The plain digest prints only their count; the rows come from the same `--with duplicates,ruled-out` read as the duplicates, or `--with ruled-out` alone when there are no duplicate candidates. The verifier saw the rule-out in its projection, so check that its verdict answers it:

```bash
tomlctl review show <finding> --slug <slug> --for audit
```

A hit matches on place, not on claim, so first ask whether the rule-out's reason speaks to the finding's claim at all. One that rules out a different claim at the same place, such as a lock-order rule-out beside a finding about how a config load fails, needs nothing: write one line for it, `<finding>: rule-out by <cell> is about <its claim>, not this finding`, in `<run-dir>/payloads/duplicates-w<wave>.md`. For a rule-out that does speak to the claim: when the latest verifier rationale addresses it — says why the ruling cell's reason does not hold, or refutes the finding on it — the verdict stands. When it does not mention it, re-verify: dispatch one `review-verifier` for the finding with the Verifier prompt (`agent-waves.md`); its projection carries the rule-out, and its verdict replaces the earlier one. Each re-verification is one of your own dispatches and counts in the run's `agents`, as the engine's stage 4 defines that total. A finding refuted on the rule-out needs nothing further.

### Escalations

The wave's escalations arrive as the Workflow index's top-level `escalations`, `[{cell, text}]`, each cut to 2000 characters; under the Agent-wave fallback, they are the `escalate` entries of the cell-returns. `escalations` is the index's last key, so a result cut short loses escalation text first: when the result says it was truncated, read the notification's output file before deciding. After each wave is settled, record its escalations on their cells, so triage can dispose of them after a session break and the report lists them: save the index as the Workflow returned it (the notification's output file when the result was cut) to `<run-dir>/payloads/index-w<n>.json`, then run:

```bash
tomlctl review escalation record --run <run> --slug <slug> --index <run-dir>/payloads/index-w<n>.json
```

Each is stored as `<cell>:<n>` with status `open`. Give each escalation exactly one disposition:

1. **A follow-up cell** — the escalation needs judgement in a place no cell covered: a `probe:<slug>` cell or a lens cell, by the Follow-up table below, within the allowance and the ceiling.
2. **A mechanical row for the next cell** — the escalation is a grep-provable edit with exact `old` text that its cell could have written as an out-of-lens cleanup row under a lens the run's catalogue marks mechanical for this family (the `review-method` skill's "Mechanical-cleanup exception"). Put it in the `question` of a cell the next wave runs over that file, asking it to write the row; this adds no cell. With no such cell coming, or when the family has no mechanical lens, it takes disposition 3.
3. **A close-summary item** — out of budget, or anchored outside the scope and not a ripple row. Name it in the close summary and offer it as a backlog capture through the `backlog check` gate (`triage-and-close.md`).
4. **The user's fix at triage** — an escalation the user picks to fix at triage reaches `/apply` through its settle route; `triage-and-close.md` gives the command.

### Follow-up

A follow-up is a new wave of cells, written through `review plan` as the next wave and launched through stage 4. It is allowed only within the depth envelope: `quick` 0, `standard` 1, `deep` 2, and the cell ceiling counts its cells. Launch one only for these reasons, each with a reason on the new cell:

| Trigger | New cell |
|---|---|
| a cell sealed `uncovered` | the same concerns over a narrower slice, so one agent can cover it; the note says what it could not reach |
| a cell sealed `thin` | the same concerns over the files the note names, with a `question` naming what was thin |
| a cell that failed twice | the same row, re-sliced smaller |
| an escalated sweeper candidate | a `probe:<slug>` cell on `review-finder` whose `question` carries the candidate and whose slice is its file |
| a gap the findings revealed | a probe or a lens cell on the place the gap points: a defect pattern that likely recurs in sibling files, or a finding in a file no cell sliced |
| an `after_wave` lens the run enabled, such as an opted-in `synthesis` | the lens over the whole scope, after the wave it names |

**Escalations at `quick`.** `quick` allows no follow-up wave and its ceiling is full after wave 1. For code and perf runs there is no probe cell: the recorded escalations go to triage, where the user picks fix or a backlog capture. The plan family keeps its probe: `plan-review-lead` reserves one cell for it.

**Reserve.** Pass `--reserve` equal to the depth's follow-up allowance at proposal time (standard 1, deep 2), so a follow-up wave fits under the ceiling without an override.

Do not launch a follow-up for a cell sealed `covered` with no findings; a clean result is a result. Do not re-run a lens on a slice it already covered to "double-check" a finding; verification owns that. When the allowance or the ceiling is spent and a trigger remains, the cell stays as sealed, and its status shows in the report's coverage map.

### Then stage 6

When no unverified id remains and no follow-up is warranted or allowed, go to the audit in `triage-and-close.md`.
