# tomlctl — plan run records reference

The five `plan run` leaves that record what an `/implement` invocation did, in `plan.toml`:
`plan run notes` (one `[[attempt]]` per dispatched task), `plan run gate` (one `[[gate_round]]` per
gate run, or with `--accept` one `[[gate_accept]]` per settled round), `plan run report` (one `[[report]]` per invocation), `plan run visual` (one
`[[visual_accept]]` per accepted visual round) and `plan run look` (one `[[look]]` each time the user
looked at a milestone's finished surfaces). Each takes the required `--slug`
and the write bundle described in [plan.md](plan.md), which also holds `plan run start`, `finish`,
`abandon` and `skip` and every other `plan` verb. The arrays' keys are
[plan-store.md](plan-store.md)'s. Which drain step reaches for each leaf is owned by the
[`implement-engine`](../../implement-engine/SKILL.md) skill.

## Contents

- [`plan run notes`](#plan-run-notes)
- [`plan run gate`](#plan-run-gate)
- [`plan run report`](#plan-run-report)
- [`plan run visual`](#plan-run-visual)
- [`plan run look`](#plan-run-look)

## `plan run notes`

Reads the run note of every task the milestone's latest `implement:<id>` run dispatched and upserts
one `[[attempt]]` per task, keyed on (`task`, the run's `run_id`); it writes no other part of
`plan.toml`. The run is the last unskipped `[[run]]` row of step `implement:<id>`, and its `tasks`
are the ids read. No such run is `kind=not_found`, and one recording no `tasks` is
`kind=validation`; a milestone the task store does not declare is refused as in
[`plan emit`](plan-engine.md#plan-emit).

Each note is `docs/flows/<slug>/notes/run/task-<n>.md`, parsed for its `Status:` line and its
`toml run-note` block; the attempt's keys are those of [plan-store.md](plan-store.md). A missing
note, or one that resolves outside `docs/flows/<slug>/` once symlinks are resolved, records an
attempt with `block = "absent"` and the task row's status. A note without a block keeps its prose
`TANGENTIAL:` lines, and a malformed block, or a first line that is not a `Status:` line, records
`block = "malformed"`. A check whose `result` is outside `pass`, `fail` and `not-run` does not
make the block malformed: that check is left out, the rest of the block is recorded, and the row's
`problem` names it. The same holds for a `[[sources]]` entry without its required keys, a
`[[provides]]` entry missing `symbol`, `path` or `use` (`changed` and `owns` may be left out and
read as empty), and a `[[reuse]]` entry missing `need` or `did`, or with a `did` outside `called`,
`extended`, `followed`, `copied` and `new` (`found` and `why` may be left out); an entry of any of
the three with an unknown key is left out too. None of these fails the command, and each row's
`problem` is also stored on its attempt. A second call over unchanged notes writes the same store.

An attempt's `checks` come from the `task-result.json` that [`plan task-check`](plan-task-check.md)
left under `.implement-runs/<slug>/checks/task-<n>/` when it exists and parses, one check per
entry with its `command`: an `outcome` of `pass`, `fixed` or `flaky` reads as `pass`, `fail` or
`timeout` as `fail`, and `noise`, `not_run` or `deferred_to_gate` as `not-run`; a `no_checks`
record gives the attempt no checks. Every other key of the attempt still comes from the note,
missing or not. A task with no such file, one that does not parse, or one that resolves outside
`.implement-runs/`, keeps the note's checks.

```bash
tomlctl plan run notes --slug <slug> --milestone <id>
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--milestone` | id | The milestone whose latest `implement:<id>` run's notes are read. | required |

Prints the milestone, the run id and one row per dispatched task, in the run's order; `--lines`
splits on `rows`:

```json
{"ok":true,"milestone":"A","run_id":"wf_1","rows":[{"task":1,"status":"done","block":"present","deviations":1,"tangential":0,"handover":false,"provides":1,"reuse":2,"problem":""}]}
```

| Key | Meaning |
|---|---|
| `task` | The task id. |
| `status` | The note's Status word, or the task row's status when the note is missing or has no `Status:` line. |
| `block` | `present`, `absent` or `malformed`. |
| `deviations` | How many deviations the block lists. |
| `tangential` | How many tangential discoveries the block, or a blockless note's prose, lists. |
| `handover` | Whether the block proposes a handover. |
| `provides` | How many `[[provides]]` entries were recorded. |
| `reuse` | How many `[[reuse]]` entries were recorded. |
| `problem` | `""`, or one line: the note is missing, the block is malformed and why, the task has no row, or the Status word differs from the task row's status. |

## `plan run gate`

Records one run of a milestone's gate as a `[[gate_round]]` keyed on (`milestone`, `round`, `seq`), from one row per command; it runs nothing and writes only that array and files under `.claude/flows/<slug>/gates/`.
`at` is the time of the call; the round's `outcome` is `pass` when every command is `pass`, `flaky`, a `not_run` proof or a `not_run` row marked `held = "judgement"`, `timeout` when every other one timed out or is a `not_run` command left behind one that did, and `fail` otherwise, so a `not_run` command that is neither a proof nor held never lets a run pass; an undeclared milestone is refused as in [`plan emit`](plan-engine.md#plan-emit). A `--blocks` file the list runner left in its run directory also records each command's tier, its proofs and its `base` mark; see [Run directories](#run-directories).

For a row whose outcome is not `pass`, the verb drops the pass lines of its `log` (nextest's `PASS [`, libtest's `test <name> ... ok`), then keeps the last 200, cut to the last 64 KiB, as `.claude/flows/<slug>/gates/<milestone>-r<round>-s<seq>-c<n>.log`, `n` being the command's 1-based position in the round after the merge, and stores that repo-relative path as `log`; a `pass` row, or one with no `log`, stores `""`.
A relative `log` resolves against the current directory. The verb reads a log only when its real path lies under the OS temp directory, where the verification agent's `mktemp -d` puts it, or under `.implement-runs/` at the repository root, where implement points a gate run's `run_dir`, since the kept tail is committed with the flow's stores; a log outside both, or one that cannot be read, stores `""` and is listed in `unread`, and never fails the record.

When the recorded run is full and its `outcome` is `fail`, after a `--rerun` merge too, the verb also writes its `tree`: one entry per path in the `files` of every row of the milestone, sorted, whether or not it changed, each with `raw`, the SHA-256 of the file's bytes, and `stripped`, the SHA-256 of those bytes with every ASCII whitespace byte (space, tab, LF, form feed, CR) removed. The files are read from disk under the repository root, with no git call; a path that cannot be read as a file stores `"deleted"` for both. A run whose outcome is not `fail`, and a narrow run, store no `tree`. A later [`plan emit gate-list --after-round`](plan-engine.md#plan-emit) compares a round's latest full run's tree with the files as they stand.

```bash
tomlctl plan run gate --slug <slug> --milestone <id> --round <n> --ndjson <path> [--rerun] [--narrow]
tomlctl plan run gate --slug <slug> --milestone <id> --round <n> --blocks <path> [--rerun] [--narrow]
tomlctl plan run gate --slug <slug> --milestone <id> --round <n> --blocks <path> --base
tomlctl plan run gate --slug <slug> --milestone <id> --round <n> --accept --json @<path>
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--milestone` | id | The milestone whose gate ran. | required |
| `--round` | integer | `0` for the milestone's first gate run, the fix round's number after that. | required |
| `--ndjson` | source | One row per command, `-` for stdin or a file path (a leading `@` is accepted, and a `.toml` path is a [record file](write.md)). `command` and `outcome` (`pass`, `flaky`, `fail`, `timeout`; `not_run` is refused, since only a proof or a command a [run directory](#run-directories) left unrun is recorded so) are required; an absent or `null` `exit` is omitted from the store; `duration_s` (whole seconds, a fraction rounded), `summary`, `failed_ids` and `log` default to empty. An unknown key or outcome, a blank `command` or a command named twice refuses the batch before any write, naming the line. | one of `--ndjson` and `--blocks` |
| `--blocks` | source | The `verification` agent's returned text as it was returned, `-` for stdin or a file path; excludes `--ndjson`. Each pass line and each block becomes one of the rows `--ndjson` takes, with the same refusals; see [Reading the verification agent's text](#reading-the-verification-agents-text). | one of `--ndjson` and `--blocks` |
| `--rerun` | flag | Merge into the round's latest run, replacing the commands named by `command`, appending new ones and keeping the rest; refused with `kind=validation` when the round has no run, or when `--narrow` is given and that run is full or omitted and it is narrow. Without it the call records a new run, `seq` one past the round's highest, so a later gate run never overwrites an earlier one. | off |
| `--narrow` | flag | Record a fix round's narrow run, stored with `scope = "narrow"`; see [Narrow runs](#narrow-runs). Excludes `--base` and `--accept`. | off: a full run, which stores no `scope` |
| `--base` | flag | The rows or blocks are the rerun at the milestone's base of the round's latest run's failing commands; see [Base reruns](#base-reruns). Excludes `--rerun`. | off |
| `--accept` | flag | Record the user's settling of the round's latest run as a `[[gate_accept]]` instead of a run; takes `--json` and excludes `--ndjson`, `--blocks`, `--rerun` and `--base`. See [Gate acceptances](#gate-acceptances). | off |
| `--json` | source | The acceptance payload as a JSON object; pass `-` to read from stdin or `@<path>` to read a file (a `.toml` path is a [record file](write.md)). Only with `--accept`, which refuses a call without it. | none |

Prints `{"ok":true,"milestone":"A","round":0,"scope":"full","outcome":"fail","gate_passed":false,"commands":[{"command":"cargo test","outcome":"fail","log":".claude/flows/<slug>/gates/A-r0-s1-c1.log"}],"unread":[]}`: `scope` is `full` or `narrow`, `outcome` the recorded run's, `gate_passed` whether the milestone's gate now stands passed, `commands` the round's stored commands after the merge, `unread` the commands of this call whose log was not read; `--lines` splits on `commands`. A command entry adds `source` and `summary` for a proof's row, `summary` for a `not_run` command, `base` when it is marked, and `"unjudged":true` on an unjudged proof's row, and the object adds `"pre_gate":true` when the run is marked so, and `owes` when the gate stands owing held commands or unjudged proofs: one `{"command","held"}` per held command no pass or `accept` has settled, `held` being `plan` or `judgement`, then one `{"command","source","unjudged":true}` per unjudged proof of the latest run (see [the standing](#narrow-runs)); none of these keys is printed otherwise.

### Run directories

When `--blocks` names a file, not `-`, whose directory holds a `list.toml` and at least one `<id>.log.passed`, which only [`gate run-list`](gate.md) leaves, the record reads that directory too. A directory without either, `--ndjson`, stdin and `--base` record as above and write none of the keys below.

- **Tier.** Each command of the call that `list.toml` lists stores its `tier` (`task`, `cheap` or `suite`; `suite` when the entry names none).
- **Commands not run.** A record without `--rerun`, full or narrow, owes a row for each command of its list. When the blocks give an owed command no row, the directory settles it. A command `list.toml` does not hold, such as one written out of the directory with `--hold`, is stored `not_run` with the summary `not run: held out of this run`, no tier and `held = "judgement"`. A command `list.toml` holds whose `result.json` row is `not_run` with reason `tier`, left behind an earlier tier's failure, is stored `not_run` with its tier and the summary `not run: tier <tier> failed first`, naming the `stopped_after_tier` of `result.json`. Any other owed command without a row, one left for a lock wait, a budget or a stop among them, or one `result.json` does not account for, still refuses the record. A `not_run` command is never `fail`, so a fix round's narrow list does not name it and the full list after that round runs it again. One left behind a tier keeps the round from passing until a `--rerun` records its row, so a round stopped after its `task` or `cheap` tier records as `fail` with `pre_gate`. A held row never counts against the run's `outcome`: a full run whose only unrun rows are held records `pass`, and the gate's standing owes each held command, `gate_passed` false and the command printed under `owes`, until the held run, recorded with `--rerun`, passes it or an `accept` names it. A stored `not_run` row with no `held` mark and no `source` is read as unrun, as before the mark existed. The `not_run:` line of the blocks file is never read as rows.
- **Proofs.** A full run, not `--narrow`, evaluates each proof [`plan emit gate-list`](plan-engine.md#plan-emit) prints for the milestone against `<id>.log.passed` and `<id>.log.ids` of its covering gate's entry, as the list runner leaves them after its last attempt, so a test that failed and then passed on the narrow rerun or the transient retry is a passed id. A proof is `pass` when at least one passed id matches its pattern and no failed id does; otherwise `fail`, with the summary `no passed test matches <pattern>`, or `<n> failed tests match <pattern>` with those ids as `failed_ids`. Each proof is a command row of its own: `command` the accept check as the spec stores it, `source = "accept:<task>:<n>"`, no `log`. A failed proof fails the round as any failed accept check does and is answered the same way; a `not_run` one does not. A proof is `not_run` for one of these reasons, its `summary` naming it: its gate is not in the call, timed out or was itself left `not_run`, or failed and left nothing to judge it by; or its gate passed or was flaky but could not judge it, because the gate left no `.log.passed`, no fresh report of the inner runner the check narrows through, or, for a gate proved by fully qualified name, no such names, a failed test with none, or no assembly of the check's project, or because its pattern could not be read. Only the second kind is marked `unjudged = true`. A proof whose gate did not finish or failed stays unmarked, since that gate's own row keeps the round from passing. An unjudged proof never counts against the run's `outcome`, but the gate's standing owes it, `gate_passed` false and the proof printed under `owes`, so [`plan next`](plan-next.md#plan-next) gives step `gate`, never `gate-fix`. It is settled through the held run: [`plan emit gate-list --held`](plan-engine.md#plan-emit) writes each unjudged proof of the milestone's latest run as its check, run whole, beside the held commands, and that run's row, recorded into the same full run with `--rerun`, replaces the unjudged row and keeps its `source`. A passing row settles the proof. A failing one fails the merged run, which goes to the fix rounds. It is never settled by a `--narrow` run, since the closing-run rule's coverage refuses a full run holding a `not_run` row. Under `--rerun`, a proof whose gate the call does not name keeps the row the run holds.
- **`pre_gate`.** The round stores `pre_gate = true` when at least one command is `fail` or `timeout` and every such command has tier `task` or `cheap`. A proof's row carries no tier, so a round whose failures include a proof, or are only proofs, is never `pre_gate`. It is recomputed after every merge.
- **`base = "skip"`.** A path is new when it exists in the working tree and is absent at `HEAD` (`git cat-file -e HEAD:<path>` fails). A `fail` command of the call stores `base = "skip"` in either of two cases. In the first, it names at least one target path (its `cd` directory, its manifest path, its scope's paths) and every one is new, whatever its log names. In the second, its log names at least one repo path at a line that [counts](plan-task-check.md#outcomes-and-exit) and every such path is new, resolved against the command's scope (its `cd` or `--cwd` directory, else the nearest directory holding a `[workspace]` `Cargo.toml` from its `--manifest-path` up, else that manifest's directory, else the repository root). So a failure whose log names no path keeps its base rerun when the command names no target path, or one that exists at `HEAD`. The record only marks the command; the run directory writer's `--base` list reads the mark.

A store holding any of these keys, or a `not_run` row, is stamped at least `9`, and one holding a `held` or an `unjudged` mark at least `10`.

### Narrow runs

A fix round gates the narrow list [`plan emit gate-list --narrow`](plan-engine.md#narrow-lists) prints.
When round `<n>` fails, the fix rows minted from it carry the reason `gate <milestone> round <n+1>: `;
once they are `done`, the list is `plan emit gate-list --narrow <n>` and the run is recorded with
`--round <n+1> --narrow`. When that run passes and the closing-run rule below does not let it stand, the
full list is `plan emit gate-list --after-round <n>`, recorded in the same round without `--narrow`, as
its next `seq`. A failed narrow or full run opens round `<n+2>` the same way.

A narrow record without `--rerun` must carry a row for exactly the commands of the narrow list of round
`<round> - 1`; a missing or an extra command is refused with `kind=validation`, naming each. `--narrow`
with `--round 0` is refused, since round 0 is the milestone's first full run.

The milestone's gate stands passed, as `gate_passed` prints and `plan next` and `plan checkpoint` read
it, when its latest run, by `round` then `seq`, is a full run that passed or failed only on base
failures a `base` acceptance waives with no command but a proof or a held command left `not_run`, or a
narrow run the closing-run rule lets stand, and no held command or unjudged proof is owed; or when an
`accept` of that run's round names every failing command the run holds, a later `--rerun` merge included, and every command it left unrun, and the run holds no unjudged proof. The held commands are each command the full gate list prints under `held`, an
external gate or a gate-owned accept check marked external, and each command a row of the milestone's
latest full run, or of a later run, marks `held = "judgement"`. One is settled when it passed in its
latest recorded run of the milestone up to the latest run, merged with `--rerun` or recorded in a narrow
run, by its own text or a narrowing standing for it, with no later row holding it again, or when an `accept` of the latest run's round names it. So a plan-marked external keeps a passing
full run from standing until it is settled, as a judgement hold does, and neither counts against the
run's `outcome`. An `accept` of the round that names only the failing commands settles them and leaves
the gate owing each held command it does not name. A full record's completeness check reads the
whitespace carry from the previous round's latest full run, round 1 reading round 0's. A store holding
a narrow run is stamped at least `8`.

**The closing run.** Let R be the narrow run and F the milestone's latest full run before it. R stands as
the passed gate, and no closing full run is owed, when all of these hold:

- **(a) Order.** R's round is F's plus one, and F is the latest run of its round.
- **(b) Outcome.** R passed, or its only failures are base failures a `base` acceptance waives and
  it left no command but a proof `not_run`.
- **(c) Coverage.** F holds no `not_run` command but held ones, R ran a command standing for each command F
  failed, matched through the narrow list's `narrows`, and R reran each command F timed out whole,
  its text the same as F's. A rerun of only the ids a timed-out command failed before its budget ran
  out does not cover it.
- **(d) No new commands.** Every command the milestone's gate list names now was among F's commands.
- **(e) No new rows.** Every row of the milestone added after F is one of F's fix rows, and none was
  added after R.
- **(f) Not the last milestone.** Another milestone, not upstream of this one and none of `done`,
  `empty` and `dropped` in [`plan emit schedule`](plan-engine.md#plan-emit), deferred ones counted, follows it. The
  flow's last milestone always runs the closing full run.
- **(g) Held commands run.** Each held command, plan-marked or held by judgement in F or a later run,
  passed in its latest recorded run of the milestone, R included. One never recorded keeps
  `gate_passed` false though R passed, and R owes it. Written with
  [`plan emit gate-list --held`](plan-engine.md#plan-emit), without `--narrow`, run, and recorded into
  R with `--narrow --rerun`, its pass lets R stand. A judgement hold left in a failed full run therefore
  stays owed after a narrow run closes every failure.

`close = "full"` at the top level of [`.claude/gates.toml`](gates-config.md) keeps the closing full run
owed whatever the rule says.

### Base reruns

With `--base`, the call records no run. Its rows, or the blocks of `--blocks`, map by order to the commands of the round's latest run whose `outcome` is `fail`, in the order that run lists them: the i-th row answers the i-th failing command, whatever its own `command` reads, since a rerun narrowed to the failed ids names a different command line. The call writes only those commands' `base_checked`, `base_failed_ids` and `base_whole_failed` (keys in [plan-store.md](plan-store.md)), replacing what an earlier base call wrote; it keeps no log and changes no `outcome`, `at` or `tree`.

A command not rerun at base, a held command or a forward accept check, holds its place with a skip: `skip: <command>` on a line of its own in `--blocks` text, or `{"command": "<command>", "skip": true}` in NDJSON, holding no other key. Its `command` must be the failing command at that position, and the command is left `base_checked = false`. A skip is read only with `--base`: without it a `skip:` line is ordinary text between entries and a `skip` row is refused.

Each answered command is set by its base result:

| Base result | `base_checked` | `base_failed_ids` | `base_whole_failed` |
|---|---|---|---|
| `pass` or `flaky` | `true` | empty | absent |
| `fail` with `failed_ids` | `true` | the command's `failed_ids` also in the base result's, in the command's order; a base id the command did not fail with is ignored | absent |
| `fail` with no `failed_ids`, the round's command having failed with ids | `false`, and the printed entry carries `base_summary` | empty | absent |
| `fail` with no `failed_ids`, the round's command having failed with none | `true` | empty | `true` only when the command is one of the milestone's `gates` |
| `timeout`, or a skip | `false` | empty | absent |

A command is a base failure when `base_checked` is true and either its `failed_ids` is non-empty and equals `base_failed_ids` as a set, or `base_whole_failed` is true; it is a partial base failure when `base_failed_ids` is a non-empty proper subset. So a whole command that fails in the round and passes at base is not a base failure, though its empty `base_failed_ids` equals its empty `failed_ids`, and an id-less command outside the gates that fails at base is checked but not a base failure.

Refused with `kind=validation`, writing nothing: a round with no recorded run, naming the call that records it; a count of rows or blocks other than the number of failing commands; and a skip naming a command other than the one at its position.

Prints `{"ok":true,"milestone":"A","round":0,"base":true,"commands":[{"command":"cargo test","base_checked":true,"base_failed_ids":["a::b"],"base_whole_failed":false,"base_failure":true}]}`, one entry per failing command in order, `base_failure` being the rule above. An entry whose base run failed with no ids where the round's command had some adds `base_summary`, the base run's summary, which is printed and never stored: the base failed for another reason, such as a project it does not hold, so the run says nothing about those ids. `--lines` splits on `commands`.

### Gate acceptances

With `--accept`, the call records no run. It upserts one `[[gate_accept]]` (keys in [plan-store.md](plan-store.md)) checked against the round's latest run, and writes no other part of `plan.toml`; `at` is the time of the call. An `accept` and an `extra-round` share the key (`milestone`, `round`), so either replaces an earlier one of the two for that round; a `base` record is keyed on (`milestone`, `round`, `kind`) and sits beside them. A store holding an acceptance is stamped at least `7`.

| Payload key | Meaning | Default |
|---|---|---|
| `kind` | `accept` (the user commits past the red gate), `extra-round` (the user grants one more fix round, raising the milestone's round cap by one per record) or `base` (failures that predate the milestone are waived). | required |
| `why` | Why the user settled the round so; refused when blank. | required |
| `backlog` | The backlog item that follows the waiver up: required and non-blank for `accept` and `base`, and empty or absent for `extra-round`. | `""` |
| `commands` | At least one `{command, failed_ids}`, each command named once. `failed_ids` is an array of strings, empty or absent naming the whole command. | required |

Each `commands` entry is checked against the round's latest run. Whatever the `kind`, its `command` names a command of that run either as the run holds it or as a full command it stands for, which its list entry's `narrows` names:

- For `accept` and `extra-round`, `command` must be a command of that run whose `outcome` is `fail`, and `failed_ids` a subset of its `failed_ids`. An `accept` may also name a held command of the milestone that did not run, by its `held` row or, for a plan-marked external, with no row, and with no `failed_ids`; it settles that command. An `accept` may name a command the run left `not_run` with no `held` mark and no `source`, behind an earlier tier's failure, with no `failed_ids`; it commits that command unrun. An `accept` must name every failing command of the run and every such unrun command, the refusal naming the command and its tier; an `extra-round` need not. An `accept` of a narrow run is taken only when the run failed, or the accept names only held commands, and conditions (a), (c), (d) and (e) of [the closing run](#narrow-runs) hold for it. One that names only held commands settles them and nothing else: the run stands only when the whole closing-run rule, `close = "full"` included, lets it with those commands counted as run, so on the flow's last milestone or under `close = "full"` the closing full run stays owed and `gate_passed` stays false.
- For `base`, `command` must name a base or partial base failure of that run (see [Base reruns](#base-reruns)). It is stored as the full command, so the waiver matches later full and narrow runs. `failed_ids` must be a non-empty subset of its `base_failed_ids`; the command may be named alone, with no ids, only when its `base_whole_failed` is true. A `base` record need not name every failing command.

Refused with `kind=validation`, writing nothing: a malformed payload or an unknown key, naming the field; a round with no recorded run; an `accept` while the round's latest run is narrow and passed or fails that rule, naming the `--after-round` list to run in full first; a run holding a `timeout` command, which the drain reruns with a larger budget first; and any entry the checks above reject, naming the entry, the command and the stray id.

Prints `{"ok":true,"milestone":"A","round":2,"kind":"accept"}`.

### Reading the verification agent's text

`--blocks` reads the two entry shapes `claude/agents/verification.md` returns, without changing that format.

- **A pass line**, `outcome: pass | command: <command> | duration: <n> | summary: <text> | log: <path>`, with an optional ` | retried: <why>` tail (`transient` or `retry`) that is dropped. `command` runs to the last ` | duration: ` followed by an integer and ` | summary: `, and `summary` to the last ` | log: `, so a command holding a shell pipe and a summary holding ` | ` are both kept whole. The row stores `exit = 0`.
- **A block**, for `fail`, `timeout` and `flaky`: a `command: <command>` line directly followed by a line starting `outcome: `, then `exit:` (`none` means absent), `duration_s:`, `log:`, `summary:` and an optional `failed_ids:`. `retried:`, `rerun:`, `TANGENTIAL:` and `tail:` produce no key, and the raw log lines after `tail:` are skipped. A tail ends at a `command: ` line directly followed by an `outcome: ` line, a line starting `outcome: pass | command: `, a line starting `not_run:`, under `--base` a line starting `skip: `, or the end of the text. A refused-command block, carrying only `command`, `outcome`, `exit: none` and `tail:`, takes the defaults.

`summary: none` is the empty summary in both shapes. The command is stored byte for byte, quotes and backslashes included, so `--rerun` replaces the same command rather than adding a second. Blank lines, fence lines and any other line between entries are skipped, except a line starting `outcome: ` that is neither a pass line nor directly after a `command: ` line: it is refused with `kind=validation` naming its line, since a block must open with its `command:` line. Text that yields no row is refused too. A full round (no `--rerun`, no `--base`, no `--narrow`) is also refused when its rows omit any command `plan emit gate-list` prints for the round, less those the previous round carries and those its run directory records as not run (see [Run directories](#run-directories)); the refusal names each missing command.

**Failed ids.** When `<log>.ids` exists beside a block's `log` and lies under the OS temp directory or the repository's `.implement-runs/`, the same rule the kept tail follows, `failed_ids` is its lines, one id each, so an id holding a space and every id past the twentieth are kept. Otherwise the block's `failed_ids:` value is split on spaces and a trailing `(+<n> more)` is dropped.

## `plan run report`

Records one `[[report]]`, what an orchestrator invocation left for a person, with one entry per row and, with `--include`, the entries it builds itself; it writes no other part of `plan.toml`. When the newest report names the same milestone and no `implement:<milestone>` run started at or after its `at`, the call is a re-record of that invocation and replaces that report; otherwise it appends one, and an earlier report is never removed, so the latest report describes the latest invocation.
`at` is the time of the call; an undeclared milestone is refused as in [`plan emit`](plan-engine.md#plan-emit).

```bash
tomlctl plan run report --slug <slug> --milestone <id> --why <text> [--ndjson <path>] [--include <kinds>] [--transcripts <dir>]...
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--milestone` | id | The milestone the invocation ran. | required |
| `--why` | text | Why the invocation stopped where it did. | required |
| `--ndjson` | source | One row per entry, `-` for stdin or a file path (a leading `@` is accepted, and a `.toml` path is a [record file](write.md)). `kind` (`parked`, `failed`, `handover`, `no-worker`, `withheld`, `gate`, `audit`, `out-of-lane`, `store-change`, `reconcile`, `request`) is required, with a non-empty `text`, or on an `audit` row a `ref` in its place or beside it (see the overrides below; a `ref` on any other kind is refused); a `request` entry reports a worker's request and how it was ruled (see [plan-request.md](plan-request.md)), and is written with `needs_person` `false` when the orchestrator ruled it without the user; `task` defaults to `0`, naming no task; `path` defaults to `""` and must be repo-relative with no `..`; `needs_person` defaults to `true`, and `false` marks a line that only informs. An unknown key or kind, or a bad value, refuses the batch before any write, naming the line. An empty source records no entries. | none: only the entries `--include` builds |
| `--include` | list | Comma-separated, any of `audit`, `handovers`, `ignored`: the entries the verb builds, described below. | none |
| `--transcripts` | dir | A directory of `agent-*.jsonl` transcripts for `audit`, read as [`agents audit`](agents.md) reads one; repeatable. Refused without `audit` in `--include`. | the directories the milestone's `implement:` runs kept |

**Kept transcript directories.** A transcript directory is a machine-local path, so it never goes in the plan store, which may be committed. With `--include audit` and no `--transcripts`, the report reads, for every `implement:<milestone>` run that was not skipped, in run order, the file `.implement-runs/<slug>/transcripts-<run_id>.txt` under the repository root, which the launch writes and git ignores: its first non-empty line, trimmed and taken from the repository root when relative, is the run's directory, counted once and only while it exists. So a relaunch is audited with the runs before it. Each such run with no run id, no kept file or a directory that is gone gets its own `run <run_id> not audited: no transcript directory was kept` entry, naming its step when it has no run id. `--transcripts` given replaces them all, and then no not-audited entry is built.

**Built entries.** Each has `needs_person` `true` unless said otherwise.

- `audit`: one `audit` entry per command `agents audit` reports from each `--transcripts` directory, with the default patterns and the milestone's gate list as its gates, a worker's own narrowed run kept so it is recorded as allowed, each tool call once however many transcript lines copy it, text `<agent>: <command> — allowed` or `— breach`, `ref` `<agent>:<hex>` where `<hex>` is the first 8 lowercase hex digits of the SHA-256 of the whole command, heredoc bodies included, with its whitespace runs collapsed to one space, `task` `0`, and `needs_person` `false` when allowed. A heredoc's body is dropped before anything is matched, unless a shell may read it, by the rule [`agents audit`](agents.md#agents-audit) follows with its default patterns, so a command that names a build only in a file it writes gets no entry, and the body is never stored. What is left is stored whole up to 200 characters; a longer one is cut to a 200-character window, each cut end marked `...`, around the first part that makes it a breach, or around its first match when it is allowed. The command is then split at `&&`, `||`, `;` and line breaks; each part, whitespace collapsed, drops the leading `time`, `timeout [options] <duration>`, `nice [options]`, `env [options]` and `VAR=value` words that [`agents audit`](agents.md#agents-audit) drops, and a part that is only `cd <dir>` is dropped. Only a part that matches one of `agents audit`'s default patterns or holds a gate command is judged; the command is allowed when every judged part is. A judged part is allowed when it extends a worker check (`cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests`, `cargo clippy` or `bun run type-check`, equal to it or with more arguments), is a worker's own run as [`agents audit`](agents.md#agents-audit) reads one (a `tomlctl plan task-check` call, a `dotnet build` of one project, a run the runner module tiers cheap that matches no default pattern, or a test run narrowed to named tests on any stack the runner module knows, a wrapped command declared in `.claude/gates.toml` included; a malformed gates config refuses the report with `kind=validation`), or is one of the parts of an accept check of a row of the milestone that is no gate command, the check's last part free to take more arguments. A part that runs a gate command verbatim, followed by nothing but a pipe or redirection, is allowed only as a worker check or a worker's own run, such as a cheap-tier gate, so the report agrees with `agents audit`. Anything else is a breach. A part that runs a git command that changes the index, a process kill by name, or a `bun` or `node` `-e` naming a file under `scripts/`, each as the `--pattern` row of [agents.md](agents.md#agents-audit) spells it, is a breach whatever check holds it, and so is a command that copies the tree or builds outside it. A part that only quotes one, such as a `git grep` for the text `git commit`, is judged like any other. With `audit`, no `--transcripts` and no unskipped `implement:<milestone>` run, the one entry is `run implement:<milestone> not audited: no transcript directory was kept`.
- `handovers`: one `handover` entry per undone handover, as `plan view --for digest` lists them under `open_items.undone_handovers`, `task` its `source_task`, text `<id> from task <n> (<reason>): <action> — when: <when>; done when: <done_when>`.
- `ignored`: one `reconcile` entry per path `plan emit commit-paths` lists as `ignored`, for `--for work` then `--for flow`, `path` the path, text `<path> is ignored by <source>:<line>:<pattern>`. What it builds follows the clone's tracking mode, as `flow tracking` reads it: `tracked` (the git config `tomlctl.flowStores = tracked`, or the legacy `"tomlctl": {"flowStoresTracked": true}` in `.claude/settings.json`) builds no entries; `local` builds none for a path under a root the local exclude block names, such as `.claude/flows/` or `docs/flows/`, and keeps the rest, such as an ignored work file; unset keeps them all.

An `--ndjson` row overrides a built entry: an `audit` row naming a `ref` every built `audit` entry carrying that ref, and a `ref` no built entry carries refuses the batch before any write, naming the line; an `audit` row with no `ref` the one whose text, as stored and so cut when long, matches its own once each drops its trailing `— allowed` or `— breach`, so a judged narrower gate run can be settled as allowed; any other row the one of the same `kind` and the same `text`. An overriding row takes the built entry's place and keeps its `ref`; a `ref` row with no `text` keeps the entry's `<agent>: <command>` and takes `— allowed` when its `needs_person` is `false`, `— breach` otherwise. The other rows come first, in their order, then the built entries. For example, `{"kind":"audit","ref":"agent-a1:3f9c0b12","needs_person":false}` settles that one command as allowed.

Prints `{"ok":true,"milestone":"A","entries":2,"recorded":[…],"replaced":false}`: `entries` is how many entries the report holds, `recorded` each of them as `{kind, task, text, path, needs_person}` with `ref` added when the entry carries one, and `replaced` whether the report replaced the newest one.

## `plan run visual`

Records the user's acceptance of a failed visual round as one `[[visual_accept]]`, keyed on (`milestone`, `round`); it writes no other part of `plan.toml`, and a second call for the same milestone and round replaces that record. `at` is the time of the call; an undeclared milestone is refused as in [`plan emit`](plan-engine.md#plan-emit). The verb cannot know which states failed and does not check it. It changes no run: the round's own `visual:<id>` run still finishes `failed` through [`plan run finish`](plan.md#plan-run-finish). A store holding an acceptance is stamped at least `6` (see [plan-store.md](plan-store.md)).

```bash
tomlctl plan run visual --slug <slug> --milestone <id> --round <n> --accept --json @<path>
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--milestone` | id | The milestone whose visual pass failed. | required |
| `--round` | integer | The visual round accepted. | required |
| `--accept` | flag | Record the acceptance. The only mode, and required. | required |
| `--json` | source | The payload below, `-` for stdin or `@<path>` for a file (a `.toml` path is a [record file](write.md)). | required |

| Payload key | Meaning | Default |
|---|---|---|
| `why` | Why the user accepted the round; refused when blank. | required |
| `states` | The states accepted, at least one, each one of the milestone's `ui_states` and named once; a `ui_controls` entry is refused, a control not being a state. | required |
| `looks` | Each `{task, accept}`: a look criterion waived, `accept` being the 0-based index `plan emit gate-list` prints in `visual.looks`. It must name a `run_by = "look"` accept entry of a row whose `milestone` is the milestone. | `[]` |
| `defects` | Each `{state, class, location, detail, note}`: a reported defect accepted. `state` is required and one of `states`; the other four are strings that may be empty or absent. | `[]` |
| `backlog` | The id of the backlog item that follows the waiver up; refused when blank. | required |

An unknown key, in the payload or in an entry, is refused naming the accepted set. Each refusal above is `kind=validation` and writes nothing.

Prints `{"ok":true,"milestone":"A","round":1}`.

## `plan run look`

Records what the user said of a milestone's finished surfaces as one `[[look]]`, and writes no other part of `plan.toml`. Every call appends a row, even one that repeats the last, so make it once for each time the user looked. `at` is the time of the call; an undeclared milestone is refused as in [`plan emit`](plan-engine.md#plan-emit), and one with `ui_states` is refused naming `plan run visual`. A store holding a look is stamped at least `11` (see [plan-store.md](plan-store.md)).

```bash
tomlctl plan run look --slug <slug> --milestone <id> --json @<path>
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--milestone` | id | The milestone whose surfaces the user looked at. | required |
| `--json` | source | The payload below, `-` for stdin or `@<path>` for a file (a `.toml` path is a [record file](write.md)). | required |

| Payload key | Meaning | Default |
|---|---|---|
| `answer` | `land` when every surface named lands, otherwise `change`; refused when the surfaces say the other. | required |
| `why` | The user's own words, or the picked option's label when they wrote none; refused when blank. | required |
| `backlog` | The backlog item that follows up a blocker landed standing. | `""` |
| `surfaces` | At least one entry with the keys below, each surface named once. A surface of the milestone may be left out only when an earlier look answered it and its newest answer is not `change`. | required |

| `surfaces` key | Meaning | Default |
|---|---|---|
| `id` | A surface of the milestone. | required |
| `answer` | `land`; `change`; `keep-old` to go back to the screen it replaces, refused for a surface without `replaces`; or `other-version` to take the version [`plan next`](plan-next.md#the-version-that-landed) prints as `other_version`, refused where that is `null`. Recorded twice, `other-version` takes the first pick back. | required |
| `blockers` | What still blocks the surface, each a line; `[]` says nothing does. `land` with one standing is refused without a `backlog`. | required |
| `word` | The critic's word on the surface; leave it out when no critic read it. | `""` |
| `departures` | What the build changed from the picked direction. | the `what` of each deviation in the builders' notes |
| `new_patterns` | The patterns the build added, by name. | the `new_patterns` of the builders' notes |

The builders' notes are the newest `[[attempt]]` of each row of the milestone whose spec names the surface as `surface`, so run [`plan run notes`](#plan-run-notes) first; a list given, `[]` included, is stored as given. They tell of the version the builder left in the tree, so `other-version` is refused without both lists. A later answer that leaves one out takes it from the look that last picked `other-version`, with what the notes of the rows minted for a change since then add.

An unknown key, in the payload or in an entry, is refused naming the accepted set. Each refusal above is `kind=validation` and writes nothing.

Prints `{"ok":true,"milestone":"B","answer":"land","surfaces":[{"id":"library","answer":"land","blockers":[],"departures":["filters moved into the heading"],"new_patterns":["Shelf"]}]}`; `--lines` splits on `surfaces`.
