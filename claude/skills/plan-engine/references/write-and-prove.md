# Design, write, prove

The four steps between Surface and Review: Design records the decisions, contracts and milestones; Surface again puts to the user anything Design raised; Write lays down every task with its spec in one pass; Prove checks the store, cold-reads the milestones and probes the checks, by [prove.md](prove.md) and [cold-read.md](cold-read.md). `<slug>` is the flow and `<scratch>` the session scratchpad, which lies outside the repo, so a Write there never prompts. Payloads for `tomlctl` are staged with the Write tool as `.toml` record files, one `[[record]]` per row; no heredocs and no pipes.

Every record below lives in `.claude/flows/<slug>/` and is written only through its verb. `docs/flows/<slug>/design/*.md` is the one thing these steps author with Write, and a write there needs the `Edit(/docs/flows/**)` allow rule or a prompt, as for the brief.

## 1. Design

Design turns the brief, the notes and the source you read into records. The orchestrator owns every one of them; nothing here is delegated.

**Owner record.** Before the directions are drafted, read what the project already has and where it lives:

```bash
tomlctl owners list --template '{concern}: {owner} {symbol} (stale: {stale})'
```

An entry marked `stale: true` names a file or symbol that is gone, so find where it went before a precedent names it.

**Directions.** Design opens by setting the flow's direction with the user. First make [the listing](rest-of-flow.md#the-listing) of what the project already has near this ground. From it, the brief, the notes and the structure challenge, draft two or three distinct directions the work could take, each with its trade-offs: what it costs, what it risks, what it makes easy or hard later, and every new page, service or table it needs beside the existing one it would sit next to. One direction extends what is there or makes it more general; when nothing there can carry the work, say why in the chat text before the question instead. Directions differ in approach, not in wording; two that would produce the same tasks are one. Scale the account with the work's complexity and ambiguity: a narrow fix may need a line per direction, a new surface or a cross-cutting change a paragraph each. Ask the user to choose one by the `dialogue` skill's question rule: one option per direction, the one you would take first leading as recommended with one line of why, each option's description holding its trade-offs and its new pages, services and tables, and steering left to Other. This question is Design's own and is not counted against Surface's budget; a question the answer opens is asked in a further round, never assumed. Record the choice as a decision of class `architecture`, `surfaced = true`, the other directions in `rejected`, and apply the answer as the table in [open-and-challenge.md, section 5](open-and-challenge.md#5-surface) says.

Then write `docs/flows/<slug>/design/direction.md` with the Write tool: an `## Overarching` section stating the chosen direction, what it optimises for and what it gives up, and the expectations every task must stay consistent with; and, once Milestones below are cut, one `## Milestone <id>` section per milestone saying what that milestone contributes to the direction and how its tasks should read it. These sections are what every task cites in `spec.design` (section 3), so a worker receives the flow's vision rather than building a generic standalone implementation of its outcome.

**Read-back.** Before any other record, compare the account the user confirmed at Open ([open-and-challenge.md, section 1](open-and-challenge.md#1-open)) with what the investigation and the chosen direction now make of it. Give a second read-back only when a point of it changed, was added or fell away, and give those points alone, each with what it was and what it is now, naming the actual screens, commands, outputs and values they will meet. Ask whether they still match what the user means by the `dialogue` skill's question rule, the points in the chat text before the question, the matching option first and corrections left to Other, and fold every correction into the brief, and into `direction.md` when it touches the direction, before recording anything else. When no point changed, say so in one line and go on.

**Decisions.** Each choice the tasks will rest on is a `plan decide` row: the structure challenge's choose-or-veto, each Unknown a note settled, each option weighed and dropped. Phrase `decision` as an instruction, give `rejected` the fact that sank each alternative, and set `door` to `one-way` when undoing it later would cost more than the plan. `provenance` is `agent-assumed` unless the user said or confirmed it. Every decision carries a `class`, one of the vocabulary [open-and-challenge.md, section 5](open-and-challenge.md#5-surface) names, so veto rates are counted per class.

```toml
[[record]]
decision = "Put the retry guard beside the delay helpers in src/backoff.rs and call it from fetch."
why = "fetch is called from four places and only one of them wants retries."
provenance = "agent-assumed"
door = "two-way"
class = "architecture"
binds = ["src/a.rs"]
rejected = [{ option = "Retry inside fetch", because = "the three batch callers already retry and would double their attempts" }]
evidence = "read src/a.rs and every caller the sweep found"
if_false = "the retry moves into fetch and the batch callers drop their own"
revisit_if = "a second caller wants retries"
```

```bash
tomlctl plan decide --slug <slug> --ndjson <scratch>/decide.toml --new
```

`--new` refuses the batch if any row carries an `id`, so a new decision can never overwrite an existing one; leave it off only to update a decision by its `id`. `binds` may name only paths that exist yet, or paths a row's `files` will claim once Write lands; `plan check` reports `plan/decision-bind-unknown` for anything else. Task ids are added after Write (section 3).

**Contracts.** A claim that spans two tasks, such as one producing a shape the other consumes, is a `[[contract]]`, checked at the join rather than inside either task. Give it a `check` that exits non-zero when the claim fails, and its `tasks` once they exist. `kind` is `interface` (one task provides, another consumes) or `invariant` (true across the tasks); no other value is accepted.

```toml
[[record]]
kind = "interface"
claim = "backoff::guard takes the request and returns the final response or the last error."
check = "grep -q 'pub fn guard' src/backoff.rs"
provides = "backoff::guard"
consumes = "fetch"
```

```bash
tomlctl plan contract --slug <slug> --ndjson <scratch>/contract.toml --new
```

`--new` refuses a row that carries an id, as for `plan decide`, so a contract is never overwritten.

**Milestones.** Every task belongs to a milestone, and Write cannot name one that does not exist yet, so add them here. A gate is a command that must pass at the milestone's drain, such as the touched crate's test suite.

```bash
tomlctl plan milestone add --slug <slug> --id A --goal '<what the milestone delivers>' --serves S1,S3 --gate '<command>'
tomlctl plan milestone add --slug <slug> --id B --goal '<what the milestone delivers>' --support '<what kind of work it is>' --gate '<command>'
```

Every `milestone add` carries one of the two: `--serves` with the brief's criteria the milestone works towards, or `--support` with one line saying what kind of work it is when it serves none directly.

**What belongs.** Before adding a milestone, deferred ones included, test its work against the brief's Intent first, then its Success criteria. Work that serves one belongs, however many milestones that makes and however late it runs; name the criteria in `--serves`. Work that is worthwhile but serves neither goes to the user through `AskUserQuestion`, one question per piece of work and up to four a call, outside Surface's budget. Say what the work is and why it serves nothing in the brief, then offer three answers, the one you would give first:

| Answer | What you do on the pick |
|---|---|
| Widen the goal | Add the criterion it serves to the brief under the next unused number, with the Intent where that changes too, and name it in `--serves` |
| Keep as support work | Add the milestone with `--support` |
| Move to the backlog | Add no milestone. Record the work as a direction by [in-a-flow.md, section 4](../../backlog-capture/references/in-a-flow.md#4-pose-a-direction), which reads what was decided on that ground first and reuses an item that already holds it. Leave it open with `need` at `decision`: the pick says only that the work is not this flow's |

Never drop such work without asking, and never keep it without saying so. Record the answers as one decision of class `structure`, `surfaced = true`. The same test and answers hold for a part of a milestone that serves something its milestone does not.

**How many.** `/implement` launches one milestone at a time and stops at each boundary for a drain, a gate and two commits, so a row waits for its milestone even when everything it needs is done. Default to one milestone. Cut another only where the plan wants a gate that must pass before later work starts, a point to replan from what earlier rows produce, or a deferred milestone. Do not cut by theme: rows about different subjects that need nothing from each other belong in one milestone, where the pool runs them together. A row goes in the earliest milestone its `needs` allow. With `--milestones few` the plan has one milestone, and a second only where one must be deferred; say at the gate when a wanted gate or replan point was given up for it.

**Milestone order.** Milestones run in any order their dependencies allow, store order only breaking ties. When one milestone must run after another that none of its rows needs, such as a risk-first order, a handover or install that must land first, or a change to the build environment, add `--after <id>` to the later milestone's `milestone add`. A deferred milestone is stored after every milestone whose output its elaboration may read, and gets `--after <id>` on each such milestone none of its rows already needs: after approval its new rows may need only milestones stored before it, no verb reorders milestones, and the schedule reports it ready to elaborate only from its recorded edges.

**Self-edits.** A plan that edits the harness which will run it, such as an engine's references under `claude/skills/`, an agent body under `claude/agents/` or a saved Workflow script under `claude/workflows/`, puts every such row in a milestone after the one whose external gate installs the binary those files name, such as `cargo xtask install tomlctl`, with `--after <id>` on the later milestone. The edited text then never names a verb or flag the installed binary lacks while it runs. How a milestone that edits an engine runs, its reference snapshot and which edits wait for a fresh session, is the implement engine's one rule ([implement-engine SKILL.md, Rules, Self-edits](../../implement-engine/SKILL.md#rules)); plan for it rather than restating it.

A gate that can fail for reasons of this environment, such as a link or install script, gets a probe: add `--gate-probe '<gate> :: <probe>'`, the probe being a cheap command such as the gate's own dry run. Prove runs it ([gate probes](../../tomlctl/references/plan-probes.md#gate-probes)).

A check that guards a project limit, such as a test budget or a bundle size, is its own `--gate` command, never chained after another with `&&`: the gate runs every command whatever the others return, so the limit is reported in the same round as a failing suite and not one round later.

**CI parity.** Read the repo's CI definitions, such as `.github/workflows/*.yml`, `.gitlab-ci.yml`, `azure-pipelines.yml` or `.circleci/config.yml`; a repo with none skips this. List each step whose path filters or commands reach a path a row of the plan touches and that no milestone gate runs, whether as the same command or one that covers it, such as a format check, a lint or a build for another target. Propose each as a gate on the milestone that touches its paths, by the `dialogue` skill's question rule: adding it as a gate first, leaving it to CI as the leave-it option, the step's CI command and the gate command it would become in the option description. Add each confirmed step with `--gate`, or `--external-gate` when it changes something outside the build: fold it into the `plan milestone add` call, or for a milestone already added restate every stored gate plus the new one on one `plan milestone update` call, since the gate flags replace the whole list. Record the answers as one decision of class `cost`, `surfaced = true`, the steps left to CI in `rejected`.

In the same question round, propose the project's `.claude/gates.toml` entries ([gates config](../../tomlctl/references/gates-config.md)), the facts the gate and each worker's task check cannot read from a command's text: a `[[gate]]` entry naming the `runner` of each gate that wraps a test runner, such as `bun run --cwd web test`, which `plan check` reports as `plan/gate-unrecognised`; and, for each format or lint gate whose tool has no form over named files the runner module knows, its `files` form and `paths`, with a `fix` form that applies a formatter to those files alone. Cover each gate as follows, with one example entry per key:

- `runner`, or `runners` for a wrapper command that runs several test runners: `runner = "vitest"`, or `runners = [{ runner = "bun", report = "reports/bun-*.xml", match = '^bun test\b', format = "junit" }]`.
- `files`, `fix` and `paths` for each format, lint and type-check gate: `files = "prettier --check {file}"`, `fix = "prettier --write {file}"`, `paths = ["web/**/*.ts"]`.
- `needs` for a `--no-build` test, naming the milestone gate that builds it: `needs = ["dotnet build"]`.
- `transient` for a network command: `transient = ["socket hang up"]`.
- `retry = 1` for a timing-sensitive command only.
- `rerun_max_s` for a long suite, the longest the narrow rerun may take: `rerun_max_s = 120`.
- `expected_s` on a long accept check, set on the task's accept entry, in whole seconds: `expected_s = 240`.

Put the entries in the chat text before the question and the differing choices in each option's description, with leaving the gate as it is as the leave-it option. Write each confirmed entry to `.claude/gates.toml` before approval and record the answers in the same `cost` decision. Approval's first commit stages the file ([approve.md, step 4](approve.md#4-commit-the-plan)). An entry a milestone's own task adds to the file takes effect from the next milestone, since a milestone that holds the file is gated against the committed one.

**Gate metadata.** Write a suite gate in its runner's run-everything form, such as `cargo nextest run --no-fail-fast`, so one failing test never hides the next; the gate adds that argument itself for a runner it recognises, and for a wrapped command only through its `.claude/gates.toml` entry's `extra_args`. Set on each gate the facts the drain needs to rerun it cheaply and clean up after it, on `plan milestone add` or `update` ([flag table](../../tomlctl/references/plan.md#plan-milestone-add)): `--gate-rerun '<gate> :: <template>'` only to override the rerun form a recognised runner, or its `.claude/gates.toml` entry, already gives, the template taking the placeholders [`gate rerun`](../../tomlctl/references/gate.md#gate-rerun) lists, so a fix round reruns only the failed tests; `--gate-lock '<gate> :: <path>'` for a lock file the project's gate takes, which a stopped gate's cleanup may remove; `--base-link <path>` for each dependency directory, such as `node_modules`, that a base tree links from the main tree rather than installs; `--base-overlay <path>` for a folder the checkout holds whose ignored files, such as build output beside tracked sources, the gate reads; `--base-copy <path>` for each untracked file the gate reads, such as `.env`; and `--base-cleanup '<command>'` for what a base rerun leaves behind that must go. Leave each out when the gate has nothing for it. Prove dry-runs the base declarations ([prove.md, section 4d](prove.md#4d-probes)).

A gate that changes something outside the build, such as an install, a link or a deploy, is added with `--external-gate '<command>'` instead of `--gate`, so the drain holds it until the other gate commands pass.

A gate that compares the tree against a reference, such as a snapshot, golden-file, parity or identity diff, can fail on noise the base tree already carries, such as a hash of the build's location or a line ending, and the drain would find it only after spending a round. Mark each one with `--baseline-gate '<command>'` beside its `--gate`, the exact same command, on `plan milestone add` or `update`. Prove proves it ([prove.md, section 4d](prove.md#4d-probes)): by one run on the unchanged tree when its tool exists now, or, when a task of the milestone creates the tool, by a null-control accept entry on that task, which runs the tool on the base against itself and fails on any difference:

```toml
[[record.spec.accept]]
behaviour = "the comparison of the base tree against itself reports no difference"
check = "<the tool's command, comparing the base with itself>"
kind = "forward"
```

`plan check` reports `plan/baseline-gate-unproved` on a baseline gate with no standing proof.

Upfront elaboration is the norm. Defer a later milestone only when its detail depends on what earlier ones will produce, never because its place in the flow is in doubt, which "What belongs" settles now, and say why with `--defer --reason '<why>'`; its tasks then carry outcome, behaviour, constraints and estimated files, and gain `check`, premises and precedent when it is elaborated.

**UI milestones.** Once the milestones are cut and in the store, and before any row is written, a milestone that builds or reshapes a screen goes through [ui-directions.md](ui-directions.md). You judge which milestones are UI and tell the user; each surface gets a job, its states, its parts and at most five must-haves; two or three directions of it are built in the project's own app and read by a critic; and the user is stopped once, to pick where the build starts and to confirm the must-haves. A milestone whose store row already holds `ui_states` stays with [ui-layout.md](ui-layout.md) and finishes as it was planned.

Record the UI or not-UI call of every milestone, not only the UI ones, as one decision of class `structure`, `surfaced = false` unless the user moved a milestone, and set it on each milestone with `--ui yes` or `--ui no` on `plan milestone add` or `update`, so a skipped call shows in the store; `plan check` reports `plan/ui-capture-missing` on a `--ui yes` milestone that is not deferred and holds no surface. Class `look` is for the user's pick on a surface. A deferred UI milestone runs the step when it is elaborated. The files a design session wrote on the way, `.claude/design.toml` among them, are this plan's own: approval's first commit stages them by name beside the flow's.

**Design files.** Write `docs/flows/<slug>/design/<name>.md` only where a task needs prose no record holds: a data shape, a lock order, a migration sequence. `direction.md` is a design file of this kind, and so is each `ui-<milestone>.md` of a milestone that holds `ui_states`. A surface gets no such file: its record and its look decision reach the builder, and a layout in prose would turn a starting point into an order. A task cites a section as `design/<name>.md#<anchor>`, the anchor being the heading slugged by the task store's ref rule, so `## Lock order` is `#lock-order`. `plan check` reports a citation that resolves to no section as `plan/design-anchor-dead`.

**Handovers.** A handover is recorded only for a step no agent can perform, one of the six `reason` values in [`plan handover set`](../../tomlctl/references/plan.md#plan-handover-set). Record one step per row, with `reason`, `action`, `when`, `done_when` and `source_task`. Stage the rows with Write once the tasks exist, since `source_task` names a row, then load them:

```toml
[[record]]
reason = "restart"
action = "Restart the glimpse pane so it loads the rebuilt binary."
when = "After the milestone commit."
done_when = "The pane shows the new version string."
source_task = 3
```

```bash
tomlctl plan handover set --slug <slug> --ndjson <scratch>/handover.toml --new
```

`--new` refuses a row that carries an id, so a handover is never overwritten.

Landing work an agent can perform goes to its home, never to a handover: an edit is a task, an install, link or deploy is an external gate on the last milestone, and a success criterion is a task's `accept` check. No handover is the expected case.

**Blocking handovers.** An input only the user can supply that a task needs before it starts, such as a token in `.env` or an account set up on a console, is a handover that holds the task back, not a step after landing. Give it `blocks`, naming each task that needs the input, and a `ready_check`: a read-only command that exits 0 once the input is in place and never makes a network call or builds. While it is not done, `plan emit launch-args` withholds those tasks, and the implement engine runs the `ready_check` at the milestone's pick and asks the user to perform the handover when it fails ([run-milestone.md, section 2, Blocking handovers](../../implement-engine/references/run-milestone.md#2-pick-the-milestone)). Its `when` says before the blocked task's milestone.

```toml
[[record]]
reason = "credentials"
action = "Put the deploy token in .env as DEPLOY_TOKEN."
when = "Before milestone A starts."
done_when = "The ready check exits 0."
source_task = 6
blocks = [6]
ready_check = "grep -q '^DEPLOY_TOKEN=' .env"
```

`plan.toml` is committed, so neither `ready_check` nor `note` ever holds a secret's value: the `note` names where an input lives and its kind, and the `ready_check` tests presence, as `grep -q '^NAME=' .env` or `test -n "$NAME"` do, without printing it. `plan check` reports `plan/handover-blocks-unknown` on a `blocks` id no row carries.

**Outside facts.** A fact about something outside the repo that you write yourself, such as a CLI's capability, a console label, an API field, a version or an image tag, into a row's `action`, `detail` or `spec`, a handover's `action` or a fix you apply by hand, cites a fetched source that covers that same object, not an analogous one: a note's `[[source]]` or a page you fetched under the `research-methods` source hierarchy. Without one, fetch it now under that hierarchy, or send it to an investigator lens, before writing it. A pin to a version or an image tag also gets an existence check Prove runs, usually a `--gate-probe` on the gate that consumes it, such as `docker manifest inspect <image>:<tag>` on the gate that builds the image. Make it a premise only when its check reads locally, such as a lockfile entry: the implement engine refuses a premise line that makes a network call.

For a UI milestone, record no handover asking the user to review the look or to reproduce a visual defect. In a milestone with surfaces the critic judges the look while it is built, and the user sees it at the finished look; what they would have checked is a must-have, or nothing. In a milestone that holds `ui_states` the captures and the inspector settle it, and what the user would have checked is a look entry on the row that builds it (section 3).

## 2. Surface again

Design often decides things the first Surface never saw: a dependency it settled on, a scope it widened, a one-way door, a behaviour or a look the user will meet. Put each candidate through Surface's rule in [open-and-challenge.md, section 5](open-and-challenge.md#5-surface): its three tests, its budget, which is per planning session and so counts the questions Surface already asked, and its follow-up rule, under which a question an answer opens is asked in a further round and never assumed. A survivor takes the item shape and `class` that section gives, is asked through `AskUserQuestion` before Write, and has its answer applied by that section's table. How a surface looks is no candidate here: the one stop of [ui-directions.md](ui-directions.md#11-the-one-stop) settles it. A candidate that did not reach the user and still shapes the plan is recorded as that section says for one, `surfaced = false` with its `class`.

## 3. Write

Write every task in one continuous pass, into one record file, landed with one call. The rows are the plan a worker receives, so write them for a reader with none of this session's context.

**Before writing**, confirm the store has no rows:

```bash
tomlctl tasks list --slug <slug> --select id --lines
```

An empty result means the batch's rows are numbered 1, 2, 3 in file order, so `needs`, `coupling` and a premise's `after:<id>` can name a row later in the same file. When rows already exist, this is a revision, not a first Write: change existing rows with `tasks update --ndjson`, add new ones with `needs` only on ids that already exist, and add edges between new rows afterwards with a `set.needs` update naming the `rows[].id` the add printed. An id once issued is never reused, even after its row is removed, so never predict one on a store that has had rows.

**A row** carries the fields a worker and the scheduler read (`title`, `effort`, `files`, `needs`, `milestone`, `action`, `detail`) and the `spec` that `plan view --for worker` inlines. `file_notes` annotates a path as `(new)`, `(delete)` or `(owns: <concern>)`, and `closes` and `refs` link backlog ids. The spec's keys and their accepted values are in the `tomlctl` skill's `references/tasks-write.md`, under `tasks add-many`; an `accept` entry's `positive`, `writes_build` and `probe` keys are in its `references/tasks-store.md`.

```toml
[[record]]
title = "Add the retry guard"
effort = "S"
files = ["src/backoff.rs", "tests/backoff.rs"]
milestone = "A"
action = "Wait for the Retry-After delay before retrying a 429."
[record.spec]
outcome = "backoff::guard retries a 429 once, after the delay its Retry-After header names."
constraints = ["The public signature of fetch stays as it is.", "Touch no file outside this task's files."]
design = ["design/direction.md#milestone-a"]
precedent = ["extend src/backoff.rs", "extend tests/backoff.rs"]
executor = "lite"
[[record.spec.accept]]
behaviour = "the retry guard is defined in src/backoff.rs"
check = "grep -q 'pub fn guard' src/backoff.rs"
kind = "forward"
writes_build = false
[[record.spec.accept]]
behaviour = "the guard waits for the header's delay, then retries a 429 once"
check = "cargo nextest run -E 'test(guard_waits)'"
kind = "forward"
[[record.spec.premises]]
claim = "fn parse exists in src/a.rs"
check = "grep -q 'fn parse' src/a.rs"
at = "base"
[record.file_notes]
"src/backoff.rs" = "(owns: retry delays)"

[[record]]
title = "Call the retry guard from fetch"
effort = "S"
files = ["src/a.rs", "tests/fetch.rs"]
needs = [1]
milestone = "A"
[record.spec]
outcome = "fetch goes through the retry guard."
design = ["design/direction.md#milestone-a"]
precedent = ["extend src/a.rs::fetch", "call src/backoff.rs::guard", "extend tests/fetch.rs"]
executor = "lite"
[[record.spec.accept]]
behaviour = "fetch calls the guard"
check = "grep -q 'backoff::guard(' src/a.rs"
kind = "forward"
writes_build = false
[[record.spec.accept]]
behaviour = "a caller that gets a 429 receives the response retried after the header's delay"
check = "cargo nextest run -E 'test(retry_after)'"
kind = "forward"
[[record.spec.means]]
text = "Call backoff::guard, not a local loop."
binding = "required"
detail = "A local loop would bypass the backoff cap the guard enforces."
```

```bash
tomlctl tasks add-many --slug <slug> --ndjson <scratch>/tasks.toml
```

In this example the first task extends the module that already holds the delay helpers, and each task adds its test to an existing test file, by the rule on a behaviour's test under "The spec rules" below. The two `grep` entries prove internal facts, where the code sits and what calls what. The one behaviour a user of `fetch` meets, the retry after a 429, is accepted by the test that drives `fetch`, never by a read of the source. That test belongs to the second task, which makes `fetch` call the guard; the first task's test drives the guard alone, since a task's checks must be able to pass before any task that needs it has run. Both test entries are right as written, the narrow command and nothing more: they build, so the gate owns them; when the milestone's suite gate is a nextest run, the gate list proves them from the suite's own results rather than running them again, and the worker's task check runs each before its row is done.

The batch is all-or-nothing: an unknown key, a dangling edge or a cycle lands nothing, and the refusal names the record.

**The spec rules.**

- `outcome` is what must be true afterwards, in the brief's terms.
- `design` cites, on every task, the section of `design/direction.md` that applies to it: its milestone's section, or `#overarching` where the milestone has none of its own. In a milestone that holds `ui_states`, a UI row also cites its surface's section of `design/ui-<milestone>.md`. The worker view inlines each cited section, which is how the flow's direction reaches the worker.
- `precedent` names, on every `lite` or `deep` task, the code the task builds on, each entry opening with how: `call <path>[::<symbol>]`, `extend <path>[::<symbol>]` or `follow <path>[::<symbol>]`, each with any words after it. A task that found nothing holds one entry, `none found: ` and the search that was run, such as `none found: rg -n retry src`.
  - `call` is for code that can be used as it stands from the task's files.
  - `extend` changes the code and uses it: its file goes in the task's `files`, with licence to improve it by [shared-code.md](../../implement-engine/references/shared-code.md).
  - `follow` copies the shape only, never logic: where task text would say `as X does` about logic, make it `call` or `extend`.

  From the owner record read in [section 1](#1-design), name an owner in the precedent of every task whose work touches its concern. For a row that builds a surface, `follow` the sibling screens it has to belong with, and `call` or `extend` the shared parts its record reuses or extends: the screens show how this app is made, and are not a page to copy.
- A row that builds a surface follows [ui-directions.md, section 13](ui-directions.md#13-the-rows): one `deep` row a surface, named in the spec key `surface`, with the shared parts, the tokens and any new capture state in rows it needs, and the look decision bound to it.
- A shared capability has one owner. Before the rows are landed, list what two or more of them will need, and give each such thing its one building row. When two or more tasks of a milestone need the same capability, one earlier task builds it in a named file and the others name that task in `needs`; none writes its own. The building task gives the file that will hold the capability a file note of the form `(owns: <concern>)`, after `(new)` when the file is new, as in `(new) (owns: ISO date parsing)`; tomlctl records that owner when the task's commit is stamped. When several tasks will need the same answer, such as which records count, each names the one function that gives it.
  - A row that makes or widens a shared version comes with a search for every other place that holds the same thing. Each place found is in the `files` of that row, or of a row that needs it.
  - Never write a constraint that tells a worker to leave a copy and not ask for its file. Where two rows would touch one place, give the place to one of them and order them with `needs`.
- A task that replaces existing behaviour proves what it retires: an accept entry that fails while the retired symbol or file is still there, read-only, with `run_by = "gate"` and `writes_build = false`. Scope it to named paths, such as `! git grep --untracked -qw old_retry -- src tests` for a symbol or `test ! -e src/old_retry.rs` for a file. Keep `--untracked`: a file the milestone creates is not tracked until its commit, and a plain `git grep` would skip it. A check that searches more than its own task's files goes on the last task that clears it, and that task needs the others; an earlier task checks its own files only, since it could not pass while a later one still holds a match. The task needs the tasks that move the callers, and a removed file is also in its `files` with a `(delete)` file note.
- `behaviour` is yours. It states what must be observably true, and nobody else may change what it asserts: a cold reader may turn it into a `check`, never rewrite it, because a model left to write an oracle captures the code's actual behaviour rather than the intended one.
- `check` must exit non-zero when the behaviour does not hold, the contract a `success:` key has. `kind` is `forward` (fails now, passes after the work), `falsifier` (passes now, naming a check that binds what the task changes) or `guard` (passes now and after, beside a row that discriminates). `positive` is an optional positive-control command, left out when there is none.
- A behaviour the user sees or meets is never accepted on a read-only check alone, since a `grep` or `test -f` proves where code is, not what it does. Give it a check that drives it, such as a test that runs the command or the view. Read-only checks are for internal facts, such as a symbol's location or a registration line.
- How a surface looks is no accept entry: its critic and the user judge that, and `plan check` refuses a look entry there. Only a row of a milestone that holds `ui_states` may take one: `run_by = "look"`, `states` naming states from the milestone's `ui_states` and never a control, the `behaviour` written as the criterion the inspector judges, and an empty `check`. [ui-layout.md, section 5](ui-layout.md#5-declare-the-states-the-controls-and-the-look-entries), "Look entries", shows one.
- `writes_build = false` is what gets probed. Mark it on every check that only reads, such as `grep`, `test -f`, `git diff` or a `tomlctl` read verb. Leave it out on a check that builds, tests or writes anything, which the gate then owns; absent counts as true.
- A test accept check is written as its narrow command and nothing more, such as `cargo nextest run -E 'test(retry_after)'`: the gate list derives a proof for it from the milestone's suite gate, and the worker's task check runs it ([accept owner](../../tomlctl/references/tasks-store.md#accept-owner)). A check `plan check` reports as `plan/proof-unreadable` gets a `.claude/gates.toml` entry for its runner, or is left gate-owned so that it runs as its own command.
- A behaviour is checked by a case in the test that already covers its subject, where there is one. Look for that test or table, name it in `precedent` as `extend <path>::<test>`, and put its file in the task's `files`. The existing test passes before the work, so its narrow command alone proves nothing: beside it, give the entry a read-only `forward` check, `writes_build = false`, that finds the new case by its name or input in the test's file, and mark the test's own entry `falsifier`. A new test file is for a subject no test covers, and a regression the existing test cannot hold still gets its own test.
- `run_by` is set only where the default is wrong. `gate` marks a read-only check that only the gate can pass. `covered`, with `covered_by` naming the exact gate command, is kept for a check whose command is that milestone gate itself. A gate-run accept check that deploys or installs carries `effect = "external"`; the mark is refused on any entry the gate does not run.
- A row never tells a worker to run a build, a suite or a formatter, in its `action`, `detail` or `means`: the worker's task check runs the task's format, lint and test checks, and the gate runs the rest.
- `means` is empty by default. Name a means only when a worker left free would go wrong, and give every `required` entry its reason in `detail`, since wrong or over-specified instructions do more harm than missing ones. A `tool` or `clerk` task gets its targets enumerated, because it will not generalise an instruction from one item to the next; a `deep` task gets a scope clause in `constraints`, because it can expand scope.
- `premises` are the code facts the task stands on, each with a `check` that exits 0 while the fact holds. `at` is `base` for a fact true now, or `after:<id>` for one an earlier task makes true.
- A row whose `files` match an `input` in `.claude/generated.toml` holds each output that generator writes, and its `detail` names the regenerate command, unless a dependent row holds the output and regenerates.
- `executor` is `tool`, `clerk`, `lite` or `deep`. Choose `lite` when the spec states the edit itself and it stays inside one or two files: a doc section, a table row, a flag threaded through, a test for behaviour already written. Choose `deep` when the worker must decide something the spec leaves open, reason across files, or touch security-sensitive code. `deep` is not the safe default: it costs several times the time and context of `lite` on the same task, and a spec too loose for `lite` is usually a spec to tighten.
- A file where every new verb, type or test case is registered, such as a dispatch table or a `mod.rs` of re-exports, is claimed by every task that adds one. Say so in `files` rather than leaving it out to keep tasks disjoint: a task that cannot reach its registration point fails or bends its design to avoid it. Order those tasks with `needs` and keep the per-task work in files only that task holds. A new `tomlctl review` verb puts its clap arguments and its `Verb` impl in its own `tomlctl/src/review/<verb>.rs` and registers in `tomlctl/src/review/mod.rs` alone: the `mod` line, the `ReviewOp` variant whose doc comment is the verb's help, and a one-line `dispatch` arm. A `review run` leaf registers in `tomlctl/src/review/runs.rs` instead. Outside the group, the `FEATURES` list in `tomlctl/src/cli/types/mod.rs` is claimed by a task that adds a capability, together with the two places a test pins to it or that read it: the sample block and feature table in `tomlctl/README.md`, and, when an engine depends on the feature, that engine's row in the table of the `flow-preflight` skill (`claude/skills/flow-preflight/SKILL.md`); and `tomlctl/tests/output_options.rs` by every task that adds a leaf verb.
- A step that edits no file, such as a git tag, a push or an external action, is not a task. It is a handover (`plan handover set`) when only a person can do it, or a gate command on the milestone when an agent can; `plan check` refuses a task with no `files` as `plan/task-no-files`.

**Retitling a row.** A row's `ref` derives from its title, so `tasks update` refuses a new `title` alone. Give the new ref as a row key beside `id`, never inside `set`, and update every design anchor and finding target that names the old ref:

```toml
[[record]]
id = 7
ref = "call-the-retry-guard-from-fetch"
reason = "the task now covers fetch only"
[record.set]
title = "Call the retry guard from fetch"
```

`file_notes`, `closes`, `refs` and `reason` are row keys in the same way.

**Then bind.** Add the new task ids to each decision's `binds` and each contract's `tasks`, with rows naming the printed ids:

```toml
[[record]]
id = "D1"
binds = ["src/a.rs", "2"]
```

```bash
tomlctl plan decide --slug <slug> --ndjson <scratch>/bind.toml
```

A `binds` entry that is all digits names a task, so a decision bound to a task is injected into that task's worker view.

## 4. Prove

Prove, with its store check, premises and probes, is in [prove.md](prove.md), and its cold read in [cold-read.md](cold-read.md).
