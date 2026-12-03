# Run-record verbs

## Review digest refresh

`tomlctl review apply`, when it writes a record of a plan-family run in flow mode, sets that run's `plan_digest` entry for the record it wrote to the hash of the record as written. A record changed by a verified apply then matches the digest of the run that applied it, so `review_delta` no longer lists it; a record changed any other way after the run started still differs and stays in the delta. An apply that changes nothing changes no digest. Tests that pin the old semantics in `tomlctl/tests/plan_approve.rs` are updated to the new rule, and one test shows a hand edit after an apply still listed.

## Converted findings

`tomlctl review triage --convert` sets `converted_from = "<advisory id>"` on the replacement finding it mints, beside the `converted_to` it already sets on the advisory. The verifier's projection (the `verifier` column of the field matrix in `tomlctl/src/review/fields.rs`) shows `converted_from`, so a verifier knows the row is a fix the user picked.

## Apply picks

`tomlctl review triage <id>[,<id>...] --picks [--run <run-id>]` is a new mode in `review triage`'s disposition group: the positional ids are the user's apply picks, recorded on a run as `apply_picks = [...]`, replacing any earlier value, and no finding's status changes. The run is `--run` when given; otherwise the one run every picked finding belongs to, refused naming the runs when the picks span several. `review run show` and `review run list` print the field. A pick must name a finding of that run; an unknown id is refused. The flag is documented with the other triage modes in `references/review-dispositions.md`. The apply engine, given no ids and no `--all`, reads the newest finished code- or perf-family run; when that run has no `apply_picks` it stops as it does today, saying triage names the selection, and otherwise names those ids before it schedules.

## Protected writes through a request

A `plan request` payload may carry `writes = [{ path, from }]`: `path` a repo-relative target under `.claude/`, `from` the path of the staged content the worker wrote with the Write tool. `plan request add` refuses a `writes` item when:

- `path` has a `..` segment, is absolute, or is not under `.claude/`;
- `path` is a store only tomlctl writes (anything under `.claude/flows/`, `.claude/backlog.toml`, `.claude/inputs.toml`, `.claude/active-flow.toml`, or any file with a `.sha256` sidecar) or a Claude Code settings file (`.claude/settings.json`, `.claude/settings.local.json`);
- `path` is named neither by the requesting task's `files` nor by its spec;
- `from` is not under the flow's run directory, `.implement-v2-runs/<slug>/`, or does not exist.

`plan request rule` grants or refuses each `writes` item as it does a files item, and a grant copies `from` to `path` itself, under tomlctl's own write path, so the orchestrator makes no protected-path write. Items are numbered `w<n>` beside `p<n>` and `c<n>`.

## Flow-store tracking, once per project

The answer is stored in the project's `.claude/settings.json` as `tomlctl.flowStoresTracked`, `true` or `false`, written with `tomlctl json set`. `tomlctl plan run report --include ignored` builds no ignored-path lines when the key is `true`. The engines read the key at plan Open, Approve and the milestone close, and ask only when it is absent.

## Not-run checks for the commit

`tomlctl plan emit commit-notes --slug <s> --milestone <id>` prints `{"tasks": [{"id", "title", "summary", "not_run": ["<command>"]}]}` from each row's newest attempt in `plan.toml` (an attempt's check stores only `command` and `result`, so why a check did not run stays in the run note), for every row of the milestone, so the commit message is drafted from what the attempts record. A row with no attempt prints an empty `summary` and `not_run`.

## Where a run stands

`tomlctl plan next --slug <s>` prints, for an approved or running plan, one object:

- `settle`: what to settle before picking, in order: open runs (with kind and session), rows missing a commit stamp, parked rows, unapplied requests, failed rows. Each entry names its ids.
- `milestone`: the milestone `plan emit schedule` would pick; when it picks none because a milestone is `unstamped` (every row `done`, some without a `commit` stamp), the first such milestone in store order, whose step the rules below name; `null` when neither exists. `settle` lists unstamped rows only of milestones other than this one.
- `step`: the step inside that milestone, read from its runs, rows, gate rounds and visual records: one of `premises`, `launch`, `drain`, `reproduce`, `settle`, `gate`, `gate-fix`, `visual`, `commit`, `reconcile`, with `round` where a round applies.

**Step rules.** For the picked milestone, the first rule that holds names the step:

| Step | Holds when |
|---|---|
| `premises` | a `pending` row of the milestone has a `base` premise with no recorded verdict |
| `launch` | a row of the milestone is `pending` (never launched, or set back to `pending` by a replan or a fix round) |
| `drain` | no row is `pending` and a row is neither `done` nor `running` (a `running` row means an open run, which `settle` lists) |
| `reproduce` | every row is `done`, the milestone has `[[finding_links]]`, and the review store holds no reproduction for this flow and milestone |
| `settle` | a reproduction for this milestone has a verdict other than `gone` that no row addresses |
| `gate` | no full gate run exists, the latest run is a narrow run that passed, or a row of the milestone was added after the latest gate run (a visual fix round's or a capture failure's rows, once all are `done`) |
| `gate-fix` | the latest gate run failed or timed out, no `accept` `[[gate_accept]]` settles its round, its failures are not all routed base failures, and no row's add entry carries the next round's `gate <milestone> round <r+1>: ` reason (once such rows exist and are all `done`, the step is `gate`), with `round` its round |
| `visual` | the latest full gate passed, the milestone declares `ui_states`, and it has no visual pass that passed and no `[[visual_accept]]` |
| `commit` | a row of the milestone has no `commit` stamp |
| `reconcile` | the milestone has `[[finding_links]]` whose findings are not yet resolved |

`gate` and `gate-fix` hold only when the milestone's gate list is not empty, and an `accept` `[[gate_accept]]` for the latest round counts as a passed full gate for `visual` and `commit`.

A milestone past every rule is done, and `plan emit schedule` picks the next. The reproduce and reconcile rules read the flow's review store when it exists and hold false when it does not.

On a plan not yet approved it prints `plan stage`'s `stage` and `next` under the same keys, with `milestone` null. Which reference each `step` needs is the implement engine's own index in its `SKILL.md`, keyed by these step names, so a reference split in milestone C changes only that index, never the binary.
