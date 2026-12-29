# tomlctl — plan store reference

The on-disk shape of `.claude/flows/<slug>/plan.toml` and what each record's keys mean. The verbs
that write it are [plan.md](plan.md); the check classes are [plan-check.md](plan-check.md); the probe
verdicts are [plan-probes.md](plan-probes.md).

## Contents

- [`plan.toml` store shape](#plantoml-store-shape)

## `plan.toml` store shape

```toml
schema_version = 16
last_updated = 2026-11-05

[binding]
branch = "main"
scope = ["src/**"]

[id_high_water]
D = 1

[[decision]]
id = "D1"
decision = "what to do, phrased as an instruction"
why = "one line"
provenance = "agent-assumed"
door = "two-way"
class = "structure"
binds = ["3", "src/a.rs"]
evidence = "what was read"
if_false = "what changes"
revisit_if = ""
check = ""
surfaced = false
vetoed = false

[[decision.rejected]]
option = "the alternative"
because = "the fact that sank it"

[[contract]]
id = "C1"
kind = "invariant"
claim = "what holds across the tasks"
check = "a command that exits non-zero when it does not"
tasks = [3, 5]
provides = ""
consumes = ""

[[approval]]
commit = "<sha>"
at = 2026-11-05T12:00:00Z
brief_sha256 = "<hex>"
by = "user"
review = "ran"
reason = ""
delta_waiver = ""

[[run]]
step = "investigate"
workflow = "plan-investigate"
args_hash = "<hash>"
run_id = "wf_1"
session = "<session id>"
started = 2026-11-05T12:00:00Z
finished = ""
skip_reason = ""
tasks = [3, 5]

[[handover]]
id = "H1"
reason = "restart"
action = "Restart open Claude Code sessions."
when = "Once the run reports done."
done_when = "The new command appears in a fresh session's command list."
source_task = 3
done = false
blocks = [6]
ready_check = "grep -q '^API_TOKEN=' .env"
note = "token is in .env, checked 2026-11-21"

[[attempt]]
task = 7
run_id = "wf_4e7f630b-d4a"
milestone = "B"
status = "done"
summary = "the one line after the dash"
block = "present"
files_touched = ["glimpse/src/nav.rs"]

[[attempt.deviations]]
what = "Kept the selector overlay rather than adding a links overlay"
why = "The selector already lists and dispatches rows"
means = "Add a links overlay"

[[attempt.tangential]]
kind = "debt"
area = "glimpse/src/app.rs"
summary = "what was found"
why = "why it matters"

[[attempt.checks]]
command = "cargo clippy --manifest-path glimpse/Cargo.toml"
result = "pass"

[[attempt.sources]]
url = "https://developers.cloudflare.com/analytics/graphql-api/"
query = ""
claim = "workersInvocationsAdaptive carries cpuTimeUs per scriptVersion"
how_verified = "queried live with the account token; 3 rows returned"
fetched_at = 2026-11-20
version = ""

[[attempt.provides]]
symbol = "dates::parse_iso"
path = "src/dates.rs"
use = "parse an ISO date, with or without a time"
changed = "a bad month now names the column"
owns = "ISO date parsing"

[[attempt.reuse]]
need = "parse an ISO date"
found = "src/dates.rs parse_iso"
did = "extended"
why = ""

[attempt.handover]
reason = "restart"
action = "Restart glimpse."
when = "After the commit."
done_when = "The overlay opens."

[[gate_round]]
milestone = "B"
round = 0
seq = 1
at = 2026-11-12T10:00:00Z
outcome = "fail"

[[gate_round.commands]]
command = "cargo test --manifest-path glimpse/Cargo.toml"
outcome = "fail"
exit = 101
duration_s = 84
summary = "412 passed; 2 failed"
failed_ids = ["view::plan::tests::sections"]
log = ".claude/flows/<slug>/gates/B-r0-s1-c1.log"
base_checked = true
base_failed_ids = ["view::plan::tests::sections"]

[[gate_round.tree]]
path = "glimpse/src/view/plan.rs"
raw = "<sha256 of the file's bytes>"
stripped = "<sha256 of the bytes with every ASCII whitespace byte removed>"

[[report]]
at = 2026-11-12T10:30:00Z
milestone = "B"
why = "gate failed after round 2"

[[report.entries]]
kind = "gate"
task = 0
text = "milestone B failed after round 2: cargo test — view::plan::tests::sections"
path = ""
needs_person = true

[[request]]
id = "Q1"
run_id = "wf_2"
milestone = "B"
task = 3
at = 2026-11-12T10:10:00Z
status = "ruled"
ruled_at = 2026-11-12T10:12:00Z
applied = false

[[request.paths]]
path = "src/a.rs"
why = "The caller lives here."
ruling = "granted"
by = "orchestrator"
reason = "No other remaining row holds it."

[[request.changes]]
field = "accept"
what = "Check the new flag too."
evidence = "tests/a.rs"
ruling = "denied"
by = "orchestrator"
reason = "The accept check is the plan's to change."

[[visual_accept]]
milestone = "B"
round = 1
at = 2026-11-12T11:00:00Z
why = "The clipped badge waits on the font update."
states = ["list-full"]
backlog = "B-1a2b3c4d"

[[visual_accept.looks]]
task = 7
accept = 0

[[visual_accept.defects]]
state = "list-full"
class = "clipping"
location = "the badge"
detail = ""
note = ""

[[gate_accept]]
milestone = "B"
round = 2
at = 2026-11-21T10:00:00Z
kind = "accept"
why = "two browser cases flake under load; solo reruns pass"
backlog = "B-1234abcd"

[[gate_accept.commands]]
command = "bun run test:ui"
failed_ids = ["|browser| src/a.test.ts > renders"]

[[look]]
milestone = "B"
at = 2026-12-23T16:00:00Z
answer = "land"
why = "Land it"
backlog = ""

[[look.surfaces]]
id = "library"
answer = "land"
word = "no longer dull; the shelf carries it"
blockers = []
departures = ["filters moved into the heading"]
new_patterns = ["Shelf"]

[[duplicates]]
milestone = "B"
source = "check"
folder = ""
note = "docs/flows/my-flow/notes/run/duplicates-B.md"
at = 2026-12-27T16:00:00Z

[[duplicates.found]]
what = "parsing an ISO date"
copies = ["src/forms/date_field.rs:40", "src/import/rows.rs:112"]
home = "src/dates.rs"
class = "differs"
shipped = true
older = true
own = false
outcome = "fixed"
tasks = [12]
item = ""
why = ""
```

Keys are written in that order, each root key but `schema_version` omitted while empty. Every write
restamps `last_updated`, re-emits the store from this shape, so an unknown key is dropped, and
LF-normalises free text. A `schema_version` newer than the binary's is refused rather than read.

The stamp is `16` while the store holds a `[[duplicates.found]]` with `own`. Otherwise it is `15` while the store holds a `[[request]]` with an `accept` or a `check` on a `changes` item. Otherwise it is `14` while the store holds an attempt with an `owns` in its `provides`. Otherwise it is `13` while the store holds a `[[duplicates]]` row. Otherwise it is `12` while the store holds an attempt with `provides` or `reuse`. Otherwise it is `11` while the store holds a `[[look]]`. Otherwise it is `10` while the store holds a gate command with a `held` or an `unjudged` mark. Otherwise it is `9` while the store holds a `[[gate_round]]` with `pre_gate`, or a gate command with a `source`, `tier` or `base` mark or the outcome `not_run`. Otherwise it is `8` while the store holds a `[[gate_round]]` with `scope = "narrow"` or a `[[request]]` with a `writes` item. Otherwise it is `7` while the store holds any of: a `[[gate_accept]]`, a gate command with `base_checked`, `base_failed_ids` or `base_whole_failed` set, a gate round with a `tree`, a handover with `blocks`, `ready_check` or `note`, an attempt with `sources`, or an approval with a `delta_waiver`. Each of those keys is written only when set, so a store using none of them keeps its stamp. Otherwise the stamp is `6` while the store holds a `[[visual_accept]]`, otherwise `5` while it holds a `[[request]]`, otherwise `4` while any decision carries a `class`, otherwise `3` while the store holds an
`[[attempt]]`, `[[gate_round]]` or `[[report]]`, and `2` while it holds none of those. A binary that
predates those keys or arrays therefore refuses such a store rather than rewriting it without them,
and a store that holds none reads and writes as it did before they existed. Removing what raised the
stamp returns it to the lower value. An attempt's `new_patterns` raises no stamp: a binary that
predates it drops the key, and `plan run notes` reads it from the note again. An absent `schema_version` reads as `2`.

`[binding]` holds the branch and scope a draft keeps here until approval, so that it matches no
flow-resolver step before then.

`[id_high_water]` is the highest number each prefix has been assigned. Decisions mint `D<n>`, contracts
`C<n>`, handovers `H<n>` and requests `Q<n>`. Records are permanent and no plan verb removes one: a decision is retired
by `vetoed` and a handover by `done`. The mark matters after a `--raw-store` repair deletes a row, whose
id is then never minted again.

| `[[decision]]` key | Meaning |
|---|---|
| `id` | Minted under the lock. |
| `decision` | What to do, phrased as an instruction. |
| `why` | The reason, in a line. |
| `provenance` | `user-stated`, `user-confirmed` or `agent-assumed`. A surfaced decision counts as unanswered while it is still `agent-assumed`. |
| `door` | `one-way` for a choice that is costly to reverse, otherwise `two-way`. |
| `class` | Optional: `structure`, `look`, `ux`, `cost`, `vocabulary`, `architecture` or `compromise`. Written only when set; the approval screen groups agent-assumed decisions by it. An unknown value is refused. |
| `binds` | What the decision applies to. An all-digit entry names a task id and nothing else, so a file named `3` cannot satisfy it; any other entry is a path, which must be on some row's `files` or exist under the repo root. A directory reaches every file under it in the worker view. |
| `rejected` | The options turned down, each exactly `{option, because}`. |
| `evidence` | What was read to reach it. |
| `if_false` | What changes if the assumption turns out false. |
| `revisit_if` | The condition that reopens it. |
| `check` | A command that tests it, when one exists. |
| `surfaced` | The decision was put to the user. There is no separate question record. |
| `vetoed` | The user turned the default down. |

| `[[contract]]` key | Meaning |
|---|---|
| `id` | Minted under the lock. |
| `kind` | `invariant` for what must stay true, `interface` for what one task provides and another consumes. |
| `claim` | What holds across the tasks. |
| `check` | The command that tests it at the join. `plan check` requires one. |
| `tasks` | Task ids the contract spans; each must be a row. |
| `provides` / `consumes` | The two sides of an interface. |

| `[[approval]]` key | Meaning |
|---|---|
| `commit` | `HEAD` at approval, a commit that holds the plan. |
| `at` | When it was stamped. |
| `brief_sha256` | The brief's digest. The newest stamp is the one in force. |
| `by` | `user`. |
| `review` | How plan review was settled: `ran`, `skipped-low-risk` or `skipped-flag`. |
| `reason` | Why review was skipped. |
| `delta_waiver` | The user's reason for approving with plan records changed since the last finished review run left unreviewed. Absent while empty. |

| `[[run]]` key | Meaning |
|---|---|
| `step` | The flow step, a free-form name. `plan stage` and `plan gate` read `review`; `plan next` and `plan checkpoint` read `checkpoint:<id>`, a checkpoint between milestones scoped to milestone `<id>`, which blocks nothing while open. `plan checkpoint` also reads `direction`, the user's say on the work left in the flow, started and finished together once they have given it, and `elaborate:<id>`, the writing out of one milestone. [`plan duplicates`](plan-duplicates.md#plan-duplicates) reads `duplicates:<id>`, `implement:<id>` and `survey:<folder>`, a survey of one folder for copies, which blocks nothing while open either. Nor, once the plan is approved, does `directions:<id>`, a launch that draws the directions of milestone `<id>`'s surfaces. |
| `workflow` / `args_hash` | The saved Workflow launched and a digest of its arguments. Absent while empty: on a skip, on a one-agent step, and whenever `plan run start` was not given them. A stored `""` reads the same and is dropped by the next write. |
| `run_id` | The run id from the Workflow's result. `""` on a skip and on a one-agent step, which has none. |
| `session` | The session that launched the step, from `CLAUDE_CODE_SESSION_ID`. With `run_id` it locates an open run's Workflow results. Absent while empty. |
| `started` | When the row was written. |
| `finished` | A datetime, or `""` while open. A skip stays `""`. An abandoned row carries the time it was abandoned. |
| `skip_reason` | Set when the step was not run. |
| `outcome` | `ok`, `errors`, `stopped`, `failed` or `abandoned`; `failed` is a run that returned but whose step did not pass. Absent on an open or skipped row and on rows written before the key existed; an unknown value is refused on read. |
| `reason` | Why the run was abandoned; absent while empty. Distinct from `skip_reason`, which means the step never ran and settles the review stage. |
| `tasks` | The task ids the launch dispatched, from `plan run start --tasks`, in the order given with repeats dropped. Absent while empty, so a skip and a row written without the flag carry none. `plan emit reproduce-units --since-launch` reads the list of every `implement:<id>` run started since the latest `reproduce:<id>` run that finished `ok` started, or of all of them with no such run, and treats one with none as touching every unit. |
| `store_digest` | A table of the task store's digest by section (`rows`, `specs`, `milestones`, `changes`, `rest`), each a 16-hex SHA-256 prefix, on an `implement:<id>` step: the one `plan emit launch-args` took before the launch, from `plan run start --store-digest`, or one `plan run start` took itself. Absent on any other step and on a run written before the key existed. `plan emit lane-check` compares it. |
| `digest_at` | When `store_digest` was taken, from `plan run start --digest-at`. `plan emit lane-check` opens its window here, at `started` when absent. Absent on a run whose digest `plan run start` took itself. |

| `[[handover]]` key | Meaning |
|---|---|
| `id` | Minted under the lock. |
| `reason` | Why only a person can do it: `restart`, `permissions`, `attended`, `observe`, `credentials` or `external`. An unknown value is refused; absent reads as unset and `plan check` reports it. |
| `action` | The one thing to do, with the exact command or setting when there is one. |
| `when` | The trigger for doing it. |
| `done_when` | What the user can observe to know it is done. |
| `source_task` | The task id that makes it necessary. `plan check` reports an id no row carries. |
| `done` | Set by `plan handover done`. |
| `blocks` | Task ids that may not launch until this handover is done. Absent while empty. |
| `ready_check` | A read-only command the orchestrator runs, never tomlctl, that exits 0 once the input is in place. It tests presence (`grep -q '^NAME=' .env`, `test -n "$NAME"`) and never prints or holds a secret's value, since `plan.toml` is committed. Absent while empty. |
| `note` | What was observed when the handover was marked done: where an input lives and its kind, never its value. Absent while empty. |

`blocks`, `ready_check` and `note` are written through `plan handover set`.

The three run-record arrays are written by the orchestrator through `plan run` leaves only; workers
never write `plan.toml`, so a worker's `tasks update` cannot drop them.

`[[attempt]]` is one worker's run note, written by `plan run notes`, which upserts it on
`(task, run_id)`.

| `[[attempt]]` key | Meaning |
|---|---|
| `task` | The task id the note is for. Required. |
| `run_id` | The Workflow run the attempt belonged to. |
| `milestone` | The milestone the task sits in. |
| `status` | The note's `Status:` word, as written. |
| `summary` | The one line after the status word's dash. |
| `block` | `present`, `absent` or `malformed`: whether the note's structured block was found and read. An unknown value is refused. |
| `files_touched` | The paths the worker reported editing. |
| `deviations` | Each `{what, why, means}`; `means` names the suggested means departed from, `""` when none. |
| `tangential` | Each `{kind, area, summary, why}`, plus `proposal`, what would fix it, when the note gave one: the note block's `[[tangential]]` entries, or the `TANGENTIAL:` lines of an older note, which carry no proposal. `kind` is kept as written. |
| `checks` | Each `{command, result}`, `result` one of `pass`, `fail` or `not-run`. A note's check with any other `result` is left out and named in `problem`. |
| `sources` | Each `{url, query, claim, how_verified, fetched_at, version}`, from the note block's `[[sources]]` table: an outside fact the worker verified. `claim` and one of `url` or `query` are required, `fetched_at` is a date and required, and `version` names the library, API or platform version the claim holds for, `""` when none. Absent while empty. |
| `new_patterns` | The names of the interface parts or patterns the worker made that the project had none of, from the note block's `new_patterns`, a list of strings. Absent while empty. |
| `provides` | Each `{symbol, path, use, changed, owns}`, from the note block's `[[provides]]` table: what later work can call, or the heading of a rule, with its file, what it is for and what an existing user of it sees differently (`""` for nothing). `owns` is the concern it answers, as the task's `(owns: <concern>)` file note words it, from which a commit stamp [fills the owner's `symbol`](owners.md#writers-and-readers); absent when the note gives none. `provides` is absent while empty. |
| `reuse` | Each `{need, found, did, why}`, from the note block's `[[reuse]]` table: what the worker needed, what its search found (`""` for nothing) and what it did, `did` one of `called`, `extended`, `followed`, `copied` or `new`, with `why` for a copy. Absent while empty. |
| `problem` | The one line `plan run notes` reported as the row's `problem`: a missing or malformed note with the reason, a Status that disagrees with the task row, or the checks left out. Absent when there was none. |
| `handover` | The handover the worker proposed, `{reason, action, when, done_when}`; absent when it proposed none. `reason` is kept as written. |

`[[gate_round]]` is one run of a milestone's gate, written by `plan run gate` and keyed on
`(milestone, round, seq)`. A call without `--rerun` records a new run of its round, one `seq` above
the highest recorded for it; `--rerun` merges into the latest run of the round, replacing the
commands it names.

| `[[gate_round]]` key | Meaning |
|---|---|
| `milestone` | The milestone gated. Required. |
| `round` | `0` for the first gate run, `n` for the run after fix round `n`. Required. |
| `seq` | `1` for the round's first gate run, one more for each later run of it. Required. |
| `at` | When the run was recorded. Required. |
| `scope` | `narrow` for a fix round's narrow run (`plan run gate --narrow`), which never passes the milestone's gate. Written only as `narrow`; an absent `scope` reads as `full`, so a store written before the key existed reads unchanged. |
| `outcome` | `pass` when every command is `pass`, `flaky`, a `not_run` proof or a `not_run` row marked `held`, `timeout` when every other command timed out or was left `not_run` behind one that did, otherwise `fail`. |
| `pre_gate` | `true` when at least one command is `fail` or `timeout` and every such command has tier `task` or `cheap`; recomputed after every merge. Written only when `true`. |
| `commands` | Each command's `{command, outcome, exit, duration_s, summary, failed_ids, log}`, plus the base-rerun keys below. `outcome` is `pass`, `flaky`, `fail` or `timeout`, or `not_run`, stored only for a proof, a held command or one an earlier tier's failure left; `exit` is absent when the agent reported none; `log` names the kept log, `<milestone>-r<round>-s<seq>-c<n>.log`, or `""` when none was kept. |
| `tree` | Written when a full run's outcome is `fail`: each `{path, raw, stripped}`, one per path in the `files` of every row of the milestone at record time, changed or not, read from disk with no git call. `raw` is the SHA-256 of the file's bytes and `stripped` the SHA-256 of its bytes with every ASCII whitespace byte removed; a path that does not exist reads `"deleted"` in both. Absent while empty. |

A gate command's further keys, each absent while unset:

| `[[gate_round.commands]]` key | Meaning |
|---|---|
| `source` | `accept:<task>:<n>` for a proof's row, the accept check it evaluates; absent for a command. |
| `tier` | `task`, `cheap` or `suite`, as the list runner's `list.toml` names it. |
| `base` | `skip` on a `fail` command whose base rerun is skipped, by the `base = "skip"` rule of [Run directories](plan-run.md#run-directories). |
| `held` | `judgement` on the `not_run` row of a command held out of a full run's list (`plan emit gate-list --hold`). The row never counts against the run's `outcome`; the gate's standing owes the command until a passing row or an `accept` settles it. A `not_run` row with no `source` whose `held` is not `judgement` is read as unrun. |
| `unjudged` | `true` on a proof's `not_run` row whose covering gate passed or was flaky but could not judge it; written only when true. The row never counts against the run's `outcome`; the gate's standing owes the proof until a row for its check, run whole by the held run and merged with `--rerun`, replaces it ([Proofs](plan-run.md#run-directories)). |
| `base_checked` | `true` once a rerun at the milestone's base has settled the command, as the table of [Base reruns](plan-run.md#base-reruns) says. |
| `base_failed_ids` | The subset of `failed_ids` that also failed at base. |
| `base_whole_failed` | `true` when a whole-command base rerun failed. |

A command is a base failure when `base_checked` is true and either `failed_ids` is non-empty and `base_failed_ids` equals it as sets, or `base_whole_failed` is true and the command is one of the milestone's `gates`. It is a partial base failure when `base_failed_ids` is a non-empty proper subset of `failed_ids`.

`[[report]]` is what one invocation left for a person, appended by `plan run report`, one per
invocation.

| `[[report]]` key | Meaning |
|---|---|
| `at` | When the report was written. Required. |
| `milestone` | The milestone the invocation ran. |
| `why` | Why the invocation stopped. |
| `entries` | Each `{kind, task, text, path, needs_person}`, and `ref` on an `audit` entry `plan run report` built from a transcript: `<agent>:<hex>`, the first 8 lowercase hex digits of the SHA-256 of the command with its whitespace runs collapsed, which an override row names to settle that command. Absent on every other entry. `kind` is `parked`, `failed`, `handover`, `no-worker`, `withheld`, `gate`, `audit`, `out-of-lane`, `store-change`, `reconcile` or `request`; `task` is `0` when the entry names none; `path` is a repo-relative path or `""`; `needs_person` is `false` for a line that only informs and reads as `true` when absent. |

`[[request]]` is one worker's one request of one run, written by `plan request add` and ruled by `plan request rule`; the verbs are [plan-request.md](plan-request.md). Each path or change item carries its own ruling, so a request can be granted in part.

| `[[request]]` key | Meaning |
|---|---|
| `id` | `Q<n>`, minted under the lock. |
| `run_id` / `milestone` | The open `implement:<milestone>` run that dispatched the task. |
| `task` | The requesting task id. |
| `at` | When the request was posted. |
| `status` | `open` while any item awaits a ruling, otherwise `ruled`. |
| `ruled_at` | When the last item was ruled; absent while open. |
| `applied` | Set by `plan request applied` once the drain wrote the granted items to the task store. |
| `paths` | Each `{path, why, ruling, by, reason}`: a file the task needs and does not hold. |
| `changes` | Each `{field, what, evidence, ruling, by, reason}`: a correction to the task's own `accept`, `means`, `constraints`, `detail` or `files`. An `accept` item may add `accept`, the position from 0 of the entry it corrects, and `check`, the corrected command ([plan-request.md](plan-request.md#naming-an-accept-entry)); each is absent when not given. |
| `writes` | Each `{path, from, ruling, by, reason}`: a file under `.claude/` the task needs written, `from` being the staged content under `.implement-runs/<slug>/`; written as `[[request.writes]]`. |

`ruling` is `open`, `granted`, `denied` or `needs-user`; `by` is `tomlctl` for a mechanical ruling, `orchestrator` for one made by `plan request rule`, and `""` while open.

`[[visual_accept]]` is the user's acceptance of a failed visual round, written by `plan run visual --accept` ([plan-run.md](plan-run.md)) and keyed on (`milestone`, `round`): a second acceptance of the same round replaces the first.

| `[[visual_accept]]` key | Meaning |
|---|---|
| `milestone` | The milestone whose visual pass failed. Required. |
| `round` | The visual round accepted. Required. |
| `at` | When the acceptance was recorded. Required. |
| `why` | Why the user accepted the round. |
| `states` | The states accepted, each one of the milestone's `ui_states`. |
| `looks` | Each `{task, accept}`: a waived `run_by = "look"` accept entry, by its 0-based index in the task's `accept`. |
| `defects` | Each `{state, class, location, detail, note}`: a reported defect accepted, `state` being one of `states`. |
| `backlog` | The id of the backlog item that follows the waiver up. |

`[[gate_accept]]` is the user's settling of a milestone gate still red after a round, keyed on (`milestone`, `round`), and a `base` record on (`milestone`, `round`, `kind`) beside the others: a second record for the same key replaces the first. A record is refused while the round's latest gate run holds a `timeout` command.

| `[[gate_accept]]` key | Meaning |
|---|---|
| `milestone` | The milestone whose gate failed. Required. |
| `round` | The gate round settled. Required. |
| `at` | When the record was written. Required. |
| `kind` | Required: `accept` commits past the named failures; `extra-round` raises the milestone's round cap by one for each such record; `base` waives only failures that predate the milestone, and in later rounds the drain treats its waived ids as passing when they fail again. An unknown value is refused. |
| `why` | Why the user settled it this way. |
| `backlog` | The follow-up backlog item; required for `accept` and `base`, `""` for `extra-round`. |
| `commands` | Each `{command, failed_ids}`. Each names a command whose outcome is `fail` in the round's latest gate run, with `failed_ids` a subset of that run's, or for an `accept` a held command of the milestone that did not run, or a command that run left unrun behind a failed tier, with no `failed_ids`. An `accept` names every failing and every such unrun command of that run, and the gate stands accepted only as [the standing](plan-run.md#narrow-runs) says. A `base` names only base or partial base failures, with `failed_ids` a subset of the command's `base_failed_ids`, or the command alone when `base_whole_failed` is true, and does not by itself satisfy the commit condition. |

`[[look]]` is what the user said of a milestone's finished surfaces, one row for each time they looked, appended by `plan run look` ([plan-run.md](plan-run.md#plan-run-look)). The newest row of a milestone is the one in force.

| `[[look]]` key | Meaning |
|---|---|
| `milestone` | The milestone looked at. Required. |
| `at` | When the look was recorded. Required. |
| `answer` | `land` when every surface of the row lands, otherwise `change`. An unknown value is refused. |
| `why` | The user's own words, or the picked option's label when they wrote none. |
| `backlog` | The backlog item that follows up a blocker landed standing, `""` when none. |
| `surfaces` | Each `{id, answer, word, blockers, departures, new_patterns}`: `answer` is `land`, `change`, `keep-old` or `other-version`, `word` the critic's word or `""`, `blockers` what still blocked, `departures` what the build changed from the picked direction and `new_patterns` the patterns it added. A surface settled in an earlier row may be missing. |

`[[duplicates]]` is what one duplicate check or survey found and what became of it, written by `plan run duplicates` ([plan-duplicates.md](plan-duplicates.md)) and keyed on (`milestone`, `source`, `folder`): recording the same one again replaces the row. A milestone with no row has no recorded check, which is not a check that found none.

| `[[duplicates]]` key | Meaning |
|---|---|
| `milestone` | The milestone checked, or beside which the survey ran. Required. |
| `source` | `check` or `survey`. An unknown value is refused. |
| `folder` | The folder surveyed, `""` for a check. |
| `note` | The repo-relative note the duplicates were read from. |
| `at` | When the row was recorded. Required. |
| `found` | One `[[duplicates.found]]` per duplicate, in the note's order; empty when none was found. |

| `[[duplicates.found]]` key | Meaning |
|---|---|
| `what`, `copies`, `home`, `class`, `shipped`, `older`, `own` | As the [note's block](plan-duplicates.md#the-block) gives them; `own` is absent when it gave none. |
| `outcome`, `tasks`, `item`, `why` | As the [outcome record](plan-duplicates.md#plan-run-duplicates) gives them; `[]` or `""` when it gave none. |
