Verdict: Four hand writes, and tomlctl already holds the data for three of them. The audit, handover and ignored-path report rows are typed into a staged TOML by hand (report.md:61-96) from data that `agents audit` (audit.rs:39), `plan view --for digest` (view.rs:439) and `plan emit commit-paths` (commit_paths.rs:52-78) already print. Nothing can clear a handover's `done` (records.rs:613, records.rs:703). `plan run report` always pushes a new report (run_report.rs:39). The fix is a `--include` flag on `plan run report`, a `plan handover reopen` verb and a replace rule on `plan run report`.

## Answer

| Hand write today | What tomlctl already holds | Replacement shape |
|---|---|---|
| `audit:` rows. The orchestrator classifies each `{agent, command}` row of `agents audit` as `allowed` or `breach` by the four rules in drain.md:110-113, then types one `kind = "audit"` record per row, about 60 in the audited sessions. `allowed` rows get `needs_person = false`. | `agents audit` returns only `{agent, command}` (audit.rs:66). The allow rules need data the store already has: each row's `spec.accept[].check` (tasks/schema.rs:301), the gate commands from `plan emit gate-list`, and the fixed dispatch-subset and compile-check commands. | `plan run report --include audit --transcripts <dir>` builds the rows itself. It marks a row `allowed` (with `needs_person = false`) when the command equals an accept check, gate or fixed command after whitespace is collapsed, or extends one of them with extra arguments. Every other row is `breach`. Rows sent with `--ndjson` and the same `kind` and `text` override the computed verdict, which covers the judgement cases. With no transcript directory, the verb writes the `run <run_id> not audited` line. |
| `handovers:` rows. Typed from `open_items.undone_handovers` in the shape `<id> from task <n> (<reason>): <action> — when: …; done when: …` (report.md:23). | The digest already prints `{id, reason, action, when, done_when, source_task}` for each undone handover (view.rs:439-452). That is every field the line needs. | `--include handovers` writes one `kind = "handover"` entry per undone handover, with `task = source_task` and the text in report.md's format. The format string moves from report.md into the verb. |
| Ignored-path `reconcile` rows. One per `{path, rule}` that `plan emit commit-paths` prints under `ignored`, from both the work call and the flow call, with `needs_person = true` (finish.md:65, finish.md:94). | `commit-paths` already works out `ignored` with the matching rule for both scopes (`--for work` and `--for flow`) through `ignore_rules`, `FlowScope` and `Work` (commit_paths.rs:52-78). | `--include ignored` runs the same two computations and writes `kind = "reconcile"`, `path = <path>`, text quoting the rule. finish.md:94's "read `ignored` once before recording" step goes away. |
| Reopening a handover. There is no verb. `set` refuses a `done` key (records.rs:613-618, HANDOVER_SET_KEYS at records.rs:60) and `done` only sets `true` (records.rs:703). The only route is editing `plan.toml` and its sidecar by hand. | `Handover.done` and `Handover.note` (schema.rs:456-463). | `plan handover reopen <id> --slug <slug> --why <text>` sets `done = false` and stores `--why` in `note`. It refuses an id that is already undone. It needs a capabilities feature so the carriers' pre-flight can require it. |
| A second `plan run report` for one invocation adds a second `[[report]]` (run_report.rs:38-45; plan-run.md:147 says it "never replaces"). | Each `Report` has `{at, milestone, why, entries}` (schema.rs:579). Each `Run` has `step`, `started` and `session` (schema.rs:376-385). glimpse reads only `reports.last()` (glimpse/src/model/plan.rs:162). | Replace rule: if the newest report names the same milestone and no `implement:<milestone>` run started after its `at`, overwrite that report instead of appending. A `--replace` flag that always overwrites the newest report also works. The stored schema does not change, so glimpse is unaffected. |

All three `--include` sources go on the existing `plan run report`. They combine with `--ndjson`, which still carries the parked, failed, withheld, gate, out-of-lane, store-change, reconcile and request rows. The `ReportEntry` shape (schema.rs:587) and the `kind` vocabulary stay as they are.

## Findings

- **File**: tomlctl/src/plan/run_report.rs:38 `run`
- **Source**: tomlctl/src/plan/run_report.rs:38-45; claude/skills/tomlctl/references/plan-run.md:147
- **Evidence-grade**: high
- **Finding**: `plan run report` always pushes a new `Report`. A second call for the same invocation adds a stale duplicate. Add a same-invocation replace rule, or a `--replace` flag.
- **Details**: `plan.reports.push(Report { at, milestone, why, entries })`. No path removes or overwrites a report. glimpse shows only `reports.last()` (glimpse/src/model/plan.rs:162), so an earlier report is never read again, but it stays in the committed store. report.md:61 tries to prevent a double record in prose ("not repeated here"). The audit (v2-usage-audit-2026-12.md:46) observed it happening anyway.
- **Counter**: If the double rows in the audited sessions came from separate invocations rather than a re-record within one, then appending is correct and only the docs need changing. I could not read the mat/apf session transcripts.
- **Impact on plan / report**: A flag or rule in run_report.rs, plus a docs row in plan-run.md and report.md.

- **File**: tomlctl/src/plan/records.rs:696 `handover_done`, records.rs:613 `upsert_handover`
- **Source**: records.rs:58-70, 613-618, 696-708
- **Evidence-grade**: high
- **Finding**: No verb can set a handover back to undone. `set` refuses a `done` key outright and `done` only writes `true`. Add `plan handover reopen <id> --why`.
- **Details**: The refusal comment at records.rs:58-59 is deliberate: a set row must not record a step as performed. That argument does not cover reopening, which goes the other way. Reopening should reset `note`, or prefix it with the reason, because finish.md and SKILL.md rule 7 treat `note` as "what was observed when marked done". It needs a capability feature in tomlctl/src/capabilities.rs and a line in the engine's handover rule (implement-v2-engine/SKILL.md:31).
- **Counter**: If `plan.md` or the engine already reopens a handover through another verb, the case is closed. A search for `reopen|done = false` across implement-v2-engine, apply-v2-engine and plan.md found none.
- **Impact on plan / report**: New leaf verb, with its case in tomlctl/tests/output_options.rs and a row in plan.md.

- **File**: tomlctl/src/agents/audit.rs:39 `rows`; claude/skills/implement-v2-engine/references/drain.md:108-115
- **Source**: audit.rs:66 output shape; drain.md:110-113 allow rules; tomlctl/src/tasks/schema.rs:301 `Accept.check`
- **Evidence-grade**: high
- **Finding**: The audit verb returns unclassified rows. The orchestrator applies four allow rules by hand and types one report record per row. A verb can apply the rules and build the rows.
- **Details**: Rules 2 and 3 are fixed strings: the `cli::dispatch::tests` subset, `cargo clippy` and `bun run type-check`. Rule 1 (equals an accept check, or a narrower form of one) and rule 4 (a narrower gate command naming only test files the milestone's rows hold) need the milestone's `spec.accept[].check`, `detail` and row `files`, all of which the task store holds. "Narrower form" can be implemented as the collapsed accept command plus extra arguments. Anything beyond that stays `breach`, with an override row through `--ndjson`.
- **Counter**: If most of the roughly 60 hand-written rows were `breach` verdicts that needed judgement, a verb saves little. The transcripts would settle this; I could not read them.
- **Impact on plan / report**: Either `plan run report --include audit --transcripts <dir>`, or `agents audit --slug --milestone --classify` printing report-ready rows. The first keeps one call.

- **File**: tomlctl/src/plan/view.rs:439 `open_items`; tomlctl/src/plan/commit_paths.rs:52-78
- **Source**: view.rs:439-452; commit_paths.rs:52-78; report.md:23, finish.md:65, finish.md:94
- **Evidence-grade**: high
- **Finding**: The handover rows and the ignored-path rows are rebuilt by hand from output tomlctl already prints. `--include handovers,ignored` on `plan run report` can produce them directly.
- **Details**: The undone-handover projection has exactly the fields of report.md's handover line. `ignored_json` already pairs each hidden path with its rule for both commit scopes. The verb should reuse `Work::of`, `FlowScope::of` and `ignore_rules` rather than copy them.
- **Counter**: Timing: if the report must list ignored paths only from a scope computed before the work commit, a later recomputation could differ. It cannot, because ignored files are never staged, so the set is the same before and after.
- **Impact on plan / report**: Both live in run_report.rs and reuse helpers that are private today (commit_paths.rs, view.rs). The helpers need `pub(super)`.

Out of lens: B-2ec98cd6 (`--new` on `plan handover set`) touches the same function `upsert_handover` (records.rs:607). A task that changes `handover set` and one that adds `reopen` share records.rs.

Coverage: read in full tomlctl/src/plan/run_report.rs, tomlctl/src/agents/audit.rs, claude/skills/implement-v2-engine/references/report.md and finish.md. Read in part records.rs (58-70, 565-708), view.rs (420-490), commit_paths.rs (40-90), schema.rs (Report, Run, Handover), cli/types/plan.rs (handover and report args), drain.md (100-117 and greps), plan-run.md (145-161), and glimpse/src/model/plan.rs (150-165). Checks: grep for `reopen|done = false` across the engine skills and plan.md (none found); grep for `.reports` consumers (glimpse `latest_report` only). Ruled out: withheld, parked and failed rows, which are not in the question; changing `ReportEntry` or the `kind` vocabulary, which is unneeded and would touch glimpse. No external sources were needed.

```toml sources
read_at = "c09a0935436e42e0ed84c676ba90ab4d31d8b027"
dirty = []

[[source]]
path = "tomlctl/src/plan/run_report.rs"
line = 39
claim = "plan run report always pushes a new Report; nothing replaces"

[[source]]
path = "tomlctl/src/plan/records.rs"
line = 613
claim = "handover set refuses a done key"

[[source]]
path = "tomlctl/src/plan/records.rs"
line = 703
claim = "handover done only sets done = true; no reopen path"

[[source]]
path = "tomlctl/src/plan/view.rs"
line = 439
claim = "digest open_items.undone_handovers carries id, reason, action, when, done_when, source_task"

[[source]]
path = "tomlctl/src/plan/commit_paths.rs"
line = 52
claim = "commit-paths computes ignored {path, rule} for work and flow scopes"

[[source]]
path = "tomlctl/src/agents/audit.rs"
line = 66
claim = "agents audit emits only {agent, command}, unclassified"

[[source]]
path = "tomlctl/src/tasks/schema.rs"
line = 301
claim = "accept checks live on the task spec as Accept.check"

[[source]]
path = "tomlctl/src/plan/schema.rs"
line = 579
claim = "Report shape {at, milestone, why, entries}; Run carries step, started, session"

[[source]]
path = "claude/skills/implement-v2-engine/references/report.md"
line = 61
claim = "report rows are staged by hand in a TOML record file, one per line"

[[source]]
path = "claude/skills/implement-v2-engine/references/drain.md"
line = 110
claim = "the four allow rules the orchestrator applies to each audit row"

[[source]]
path = "claude/skills/implement-v2-engine/references/finish.md"
line = 65
claim = "ignored row files become hand-written reconcile entries quoting the rule"

[[source]]
path = "claude/skills/tomlctl/references/plan-run.md"
line = 147
claim = "plan run report documented as append-only"

[[source]]
path = "glimpse/src/model/plan.rs"
line = 162
claim = "glimpse reads only the last report"

[[source]]
path = "docs/ideas/v2-usage-audit-2026-12.md"
line = 46
claim = "audit: no reopen verb, report appends, ~60 hand-written audit rows"
```
