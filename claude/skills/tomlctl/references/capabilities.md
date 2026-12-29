# tomlctl — capabilities reference

`tomlctl capabilities`: the feature list a carrier gates on at boot, `--require`, the feature table, and the per-subcommand flag schema under `.commands`.

## Contents

- [Feature-gate with `tomlctl capabilities`](#feature-gate-with-tomlctl-capabilities)
- [Agent-context schema](#agent-context-schema-tomlctl-capabilities--commands-field)

## Feature-gate with `tomlctl capabilities`

`tomlctl capabilities` emits a stable JSON document with `version`, `features`, `subcommands`, and `commands` keys so downstream templates can feature-gate at boot without parsing `--help` prose. Features are stable within a minor release; new flags add new feature entries rather than being version-qualified. Example invocation (truncated):

```bash
tomlctl capabilities
# {"version":"…","features":["raw","lines","dry_run","agent_context","output_options",...],"global_flags":{...},"commands":{...}}
```

Check every name a carrier needs in one call with `--require`, a comma-delimited list matched against `features` and `subcommands`. All present prints `{"ok":true}` and exits 0; any missing exits 1 with one error naming every missing entry and `cargo xtask install tomlctl`. A binary older than `capabilities_require` rejects the flag itself with clap's exit 2, which a carrier reads as stale too:

```bash
tomlctl capabilities --require plan_emit,plan_records_new,review  # {"ok":true}
```

Representative entries:

| Feature | What it enables |
|---|---|
| `count_distinct` | `--count-distinct <FIELD>` on `items list` |
| `raw` / `lines` | `--raw` / `--lines` output shapes |
| `error_format_json` | `--error-format json` + `ErrorKind` taxonomy |
| `strict_read` / `dry_run` | `--strict-read` on reads / `--dry-run` on the write verbs whose flag table lists it, and on the verbs [Dry-run](write.md#dry-run) names |
| `sweep` | `tomlctl sweep -e <regex>` — sorted `file:line` hits over `git ls-files` with `skipped` counts and `coverage_complete` |
| `output_options` | the global `--select` / `--limit` / `--lines` / `--get` / `--template` / `-q` on every command ([Output options](output-options.md#output-options)) |
| `auto_last_updated` | CLI writes stamp an existing `last_updated` field |
| `multi_id` | `tasks update`, `tasks show` and `backlog show` take lists of ids |
| `text_view` / `template_escapes` / `relaxed_refusals` | `--text-view`; `\n` `\t` `\\` in templates; the redundant `--rows` / `--header` / `--template --select` refusals lifted |
| `toml_records` / `items_get_multi` / `list_grep` / `backlog_get` | TOML record files on payload flags; `items get <ids>`; `--grep` on the list verbs; `backlog get` |
| `tasks_update_batch` / `backlog_triage_batch` / `backlog_edit` / `owned_store_guard` | `tasks update --ndjson`; `backlog triage --ndjson`; `backlog edit`; `--raw-store` guard |
| `path_wildcard` / `rows_header` / `global_where` / `array_predicates` | `*` path segments; `--rows` / `--header`; `--where*` on every row report; any-element matching on array fields |
| `max_chars` / `omit` / `template_width` / `list_limited` | `--max-chars`; `--omit`; `{path:N}` placeholders; the `limited` header on the list verbs |
| `field_flags` / `multi_set` / `context_updated_stamp` | `--set` / `--set-json` / `--set-file`; several pairs in one `set`; `updated` refreshed on `context.toml` writes |
| `show_absent` / `update_ref` / `backlog_check_batch` | `tasks show --with absent`; `ref` in `tasks update` envelopes; `backlog check --ndjson` |
| `review_store` / `review_add` / `review_survey` / `review_catalogue` | the `review` group over the review store, one feature per verb family ([references/review.md](review.md)) |
| `tasks_finding_links` / `review_schedule` / `review_reconcile` / `review_anchor` / `review_reproduce` / `review_stats_apply` | review findings fixed through a flow: `[[finding_links]]` on task rows; `review schedule`, `reconcile`, `anchor`, `reproduce` / `reproduce-status` and `stats --apply` ([references/review-apply.md](review-apply.md)) |
| `review_blocked_on` / `review_settle` / `review_triage_answer` | findings blocked on what they lack: `blocked_on` replaces the `edits` / `needs-plan` shape field, `review list --blocked-on`, `verdict --unblocks`, `schedule --settle-milestone`, `review settle`, `triage --answer-file` ([references/review.md](review.md#store-shape), [references/review-apply.md](review-apply.md#tomlctl-review-settle)) |
| `review_fix_files` / `review_schedule_tasks` / `review_addressed` / `review_digest_with` / `review_add_dry_run` / `review_reproduce_checker` | `fix_files` widening a scheduled fix task's files; `schedule --max-findings` and the `tasks` rows of its dry run; `triage --addressed` with `--targets` and `review recheck-targets`; `digest --with`; `add --dry-run` and the cut `cover` note; `by = "checker"` on a reproduction ([references/review.md](review.md), [references/review-apply.md](review-apply.md)) |
| `accept_run_by` / `reproduce_status_milestone` / `gate_probes` / `plan_emit` / `agents_audit` / `plan_emit_lane_check` | `run_by` and `covered_by` on accept entries with the `Run by:` view line; `reproduce-status --flow --milestone` and the gate-owned check `schedule` mints; `--gate-probe` with `plan probes --gates`; `plan emit launch-args\|gate-list\|reproduce-units` and `plan run start --tasks`; `agents audit`; `plan emit lane-check` with `launch-args --max-compile-parallel` ([references/tasks-store.md](tasks-store.md), [references/review-apply.md](review-apply.md), [references/plan-probes.md](plan-probes.md), [references/plan-engine.md](plan-engine.md), [references/agents.md](agents.md)) |
| `backlog_next` / `backlog_focus` / `backlog_tier` / `backlog_datetime_stamps` | `backlog next`; `backlog focus`; the `tier` field with `backlog edit --tier`; `Z` datetimes on new captures ([references/backlog-queue.md](backlog-queue.md)) |
| `suggestions` | `did you mean` hints for a mistyped subcommand, flag or path |
| `path_folder_entries` / `lane_check_preflight` / `gate_blocks_strict` | a folder entry in `files` owns every file beneath it across drift, lane-check, commit-paths, request holders and `plan check`; `plan emit lane-check --preflight` and out-of-lane flow docs; `plan run gate --blocks` refusing a line it cannot place or a missing command |
| `plan_records_new` / `handover_reopen` / `run_report_include` | `--new` on `plan contract` and `plan handover set`; `plan handover reopen`; `plan run report --include audit,handovers,ignored`, replacing a re-recorded run's report |
| `backlog_rows` | backlog rows in the `defect`, `debt`, `direction`, `question` and `unsorted` kinds, with `problem`, `proposal` and `value` fields, a `need` of `ready`, `decision`, `investigation` or `waiting`, and the `parked` status |
| `backlog_seen` | `backlog seen <ID>` (or `--ndjson`) — record that a known item was met again: raises `seen_count`, refreshes `last_seen`, adds evidence and tags, and indexes the wording it was met under |
| `backlog_directions` | `backlog triage --take` and `--park`: take an open or parked item, park an open one, `--reopen` returns any other; `backlog check --kind direction` also lists the open, parked and dismissed directions on the same ground |
| `backlog_touching` | `backlog list --touching <PATH>` (repeatable, whole path components), `--need <N>` and `--unsorted` |
| `milestone_serves` | `serves` on a milestone naming the success criteria it meets; `plan check` reports a milestone that serves none and `plan gate` prints each with its goal, support, state and defer reason |
| `milestone_drop` | `plan milestone drop` removes a milestone |
| `review_unreviewed` | `review run start --flow-bounds --unreviewed` — bound a run to the flow's commit stamps no finished run of the same family covers |
| `plan_checkpoint` | `plan checkpoint` prints what a checkpoint between milestones would rest on, computed from the stores and git with no threshold; `plan next` names the oldest open checkpoint run under `checkpoint`, as `{milestone, step, session}`, or `null` |
| `gate_standing` | a milestone's standing of what its gate still owes: held commands and unjudged proofs, which route `plan next` to `gate` and a failed run to `gate-fix` |
| `handover_review_edits` | review may write handover edits, always as the user's call |
| `ui_describe` | a milestone's `ui_describe` map, written by repeatable `--ui-describe 'NAME :: TEXT'` and carried by `plan emit gate-list`'s `visual` object |
| `relative_transcripts` | transcript paths in `agents.toml` are written relative to the session's transcript directory and resolved on read; `cargo xtask migrate-transcripts` rewrites old rows |
| `audit_read_paths` | `agents audit --read-path` reports each read of a barred path by a `Read`, `Grep`, `Glob` or Bash tool use; the default audit also reports a copy of the tree or a build target outside the repository, and reads a heredoc fed to a shell named anywhere in its logical command |
| `agents_guard` | `agents guard` reads a PreToolUse payload and denies a tree copy or a barred read, failing open; `agents audit --read-prefix` reports a recursive search rooted at or above a barred location ([references/agents.md](agents.md)) |
| `owners` | `owners add`, `owners remove` and `owners list --touching <PATH>` over the project's owner record `.claude/owners.toml` ([references/owners.md](owners.md)) |
| `finding_owner` | a finding may carry `owner` and `owner_concern`, and `review reconcile` appends the owner record entry when it resolves one ([references/review-apply.md](review-apply.md)) |
| `plan_spec_no_precedent` | `plan check` warns `plan/spec-no-precedent` on a `lite` or `deep` task that names no precedent, in an unapproved plan, in a milestone an open `elaborate:<id>` run holds, or on a row added after approval that no worker has started ([references/plan-check.md](plan-check.md#check-classes)) |
| `review_flow_at` | the catalogue's `apply_when` key `flow_at` makes a lens owed a cell or a waiver on a flow-bound code run at that depth and above ([references/review.md](review.md)) |
| `review_flow_base` | a finder's assignment on a flow's run carries `flow_base`, the commit the flow's work started from ([references/review-runs.md](review-runs.md)) |
| `survey_test_lines` | a health signal's `test_lines` detect key also raises it on test lines per 1000 production lines |
| `launch_conflicts` | each task `plan emit launch-args` prints carries its `title` and the ids of the dispatched tasks whose files overlap its own, as `conflicts` ([references/plan-engine.md](plan-engine.md)) |
| `tasks_owner_notes` | `tasks update` stamping a done row's commit records an owner for each file noted `(owns: <concern>)` ([references/tasks-write.md](tasks-write.md)) |
| `plan_next_duplicates` | `plan next` names the step `duplicates` once, before the first gate run of a milestone of more than one task, until a `duplicates:<id>` run is finished or skipped ([references/plan-next.md](plan-next.md)) |
| `capture_check` | `capture check --dir <DIR>` judges what a UI capture command wrote, exiting 1 on a fault or a break; `--against <DIR>` adds the states unchanged from an earlier capture ([references/capture.md](capture.md)) |
| `design_home` | `design show --path <PATH>` prints where the project's design lives and the grade that holds for the paths, or `{"declared": false}`; `design passages` prints passages of its documents and `design looks` lists the looks written outside its tokens; `design check` exits 1 when something the declaration names, a passage included, is not there, or the table of parts does not match the part files ([references/design.md](design.md)) |
| `plan_surfaces` | `plan surface set`, `list` and `remove` over a milestone's `[[milestones.surfaces]]`, and the spec key `surface` naming the one a row builds; a binary without it drops both at its next write ([references/plan-surface.md](plan-surface.md)) |
| `plan_run_look` | `plan run look` records what the user said of a milestone's finished surfaces as a `[[look]]`, and a run note's block may list `new_patterns`, which a binary without it reads as malformed ([references/plan-run.md](plan-run.md#plan-run-look)) |
| `plan_critique` | `plan critique open` lays out a surface's round for a critic, `read` joins its notes into what blocks, which build to keep and what to do next, and `score` counts a critic's notes on the test pairs against the stored answers ([references/plan-critique.md](plan-critique.md)) |
| `other_version` | the `surfaces` key of `plan next`, naming the version of a surface that landed and the other one the user may pick, and the answer `other-version` of `plan run look` ([references/plan-next.md](plan-next.md#the-version-that-landed), [references/plan-run.md](plan-run.md#plan-run-look)) |
| `plan_page` | `plan page --kind directions\|finished` writes one local HTML file with the pictures inside it, for the user to look at: the directions beside today's screens, or the finished surfaces beside what they replace ([references/plan-surface.md](plan-surface.md#plan-page)) |
| `tasks_show_auto_with` / `header_fallback` / `tasks_show_ref` | `tasks show` adding the section a requested path lives in; header fields read without `--header`; `tasks show` taking a `ref` or `task:<ref>` |
| `tasks_ready_milestone` | `tasks ready --milestone <ID>`: every list keeps only that milestone's rows, while dependencies in other milestones still gate ([references/tasks.md](tasks.md#tasks-ready)) |
| `tasks_update_echo` / `tasks_update_dry_run` | `tasks update` accepting a spec echoed from `tasks show --with spec`; `tasks update --dry-run` |
| `review_same_as_advisory` / `review_schedule_constraint` | an advisory linked by `same_as` settling with its target; `review schedule --constraint <GLOB>=<RULE>` |
| `capabilities_require` | `capabilities --require <name>[,<name>...]` |
| `gate_metadata` / `gate_narrow` / `gate_reap` / `gate_base` | a gate run's recorded scope, rerun template and owed commands; narrow fix-round runs; `gate run` and `gate reap` ending everything a gate command started; `gate base add\|remove` provisioning and removing the base tree ([references/gate.md](gate.md)) |
| `review_apply_digest_refresh` / `review_converted_from` / `review_apply_picks` | `review apply` refreshing the plan digest; `converted_from` on a finding converted from an advisory; `review triage --picks` recording the user's apply picks on the run as `apply_picks`, which `review run list` and `run show` print |
| `plan_request_writes` / `report_tracked_stores` / `plan_emit_commit_notes` / `plan_next` | the writes a granted `plan request` allowed; whether flow stores are tracked in git, in the run report; the run-note lines a commit body may claim; `plan next` printing the next step |
| `gates_config` / `gate_runner` / `gate_extract` / `gate_run_list` / `gate_base_overlay` | `.claude/gates.toml`; the one runner module that recognises gate commands and reads their logs and reports; `gate extract` and `gate rerun`; `gate run-list` running a whole run directory in tier order; `gate base add --overlay` with the pre-flight and the reused cache-directory tree ([references/gate.md](gate.md)) |
| `plan_gate_proofs` / `plan_task_check` / `plan_view_latest_holder` / `plan_request_declared_configs` | accept checks proved from a suite gate's passed ids in `plan emit gate-list`; `plan task-check` ([references/plan-task-check.md](plan-task-check.md)); the worker view's full spec only for a file's latest earlier holder; `plan request` writes to a declared project config beside its sidecar |
| `plan_duplicates` | `plan run duplicates` records what became of each duplicate a check or a survey named, and `plan duplicates` prints the figures and the folders due a larger cleanup ([references/plan-duplicates.md](plan-duplicates.md)) |
| `run_note_reuse` | a run note's block may list `[[provides]]` and `[[reuse]]`, which a binary without it reads as malformed ([references/plan-run.md](plan-run.md#plan-run-notes)) |
| `precedent_use` | the use word of a `precedent` entry, the classes `plan/precedent-no-use` and `plan/extend-outside-files`, and the entry `review schedule` fills from a finding's owner ([references/plan-check.md](plan-check.md#check-classes), [references/review-apply.md](review-apply.md)) |
| `plan_view_usable` | the worker view's `What you can use` section: what needed and finished tasks provide, the planned neighbours and the recorded owners nearby ([references/plan.md](plan.md#plan-view)) |
| `plan_next_beside` | the `beside` key of `plan next` ([references/plan-next.md](plan-next.md)) |
| `owner_symbol` | the `symbol` and `stale` keys of an owner ([references/owners.md](owners.md)) |
| `run_note_owns` | the `owns` key of a run note's `[[provides]]` ([references/plan-run.md](plan-run.md#plan-run-notes)) |
| `plan_view_planned` | the worker view's `Planned beside this task` list ([references/plan.md](plan.md#plan-view)) |
| `request_accept_check` | the `accept` and `check` keys of a `plan request` change item ([references/plan-request.md](plan-request.md)) |
| `minted_precedent` | the precedent warnings on rows added after approval ([references/plan-check.md](plan-check.md#check-classes)) |
| `duplicates_own` | the `own` key of a duplicate and the own-copies figure of `plan duplicates` ([references/plan-duplicates.md](plan-duplicates.md)) |
| `milestone_size` | the `size` key of each milestone in `plan duplicates` ([references/plan-duplicates.md](plan-duplicates.md)) |
| `checkpoint_direction` | the `direction` key of `plan checkpoint` ([references/plan-next.md](plan-next.md)) |
| `checkpoint_work_left` | the `direction.left` key of `plan checkpoint` ([references/plan-next.md](plan-next.md)) |
| `recheck_milestone` | `review recheck-targets --milestone` and the run field `recheck_milestone` ([references/review.md](review.md#tomlctl-review-recheck-targets), [references/review-runs.md](review-runs.md#tomlctl-review-run-start)) |
| `brief_request` | the brief's Request section and the check on an empty one ([references/plan.md](plan.md), [references/plan-check.md](plan-check.md#check-classes)) |
| `premises_standing` | `plan next` and the launch args reading a premise verdict's `tree` ([references/plan-probes.md](plan-probes.md#when-a-premise-verdict-stands)) |
| `reproduce_defects_only` | the reproduce units and `review reproduce-status --milestone` covering defects alone ([references/review-apply.md](review-apply.md)) |
| `directions_run` | an open run of step `directions:<id>` holding up nothing after approval, in `plan stage` and `plan next` ([references/plan-engine.md](plan-engine.md#plan-stage)) |
| `critique_not_blind` | the `not_blind` key of `plan critique read` and `score`, and the `version` key of `plan critique open` ([references/plan-critique.md](plan-critique.md)) |
| `agent_context` | `tomlctl capabilities` (the `.commands` field of the JSON output) emits a per-subcommand flag schema (type/required/default/values/repeatable + mutex_groups) for runtime introspection without parsing --help prose. |

## Agent-context schema (`tomlctl capabilities` — `.commands` field)

When `features` includes `agent_context`, the capabilities document also carries a `commands` key — a per-subcommand JSON tree that lets agents drive flag assembly programmatically instead of regex-matching `--help` text.

Shape: `commands.<subcommand>` (recursively for nested subcommands like `items.subcommands.list`) carries:

- `flags` — map of flag-name → entry. Each entry has `type` (`string` / `bool` / `enum`), `required` (bool), `repeatable` (bool), and optional `default` and `values` (allowed enum variants). Positional arguments appear with their angle-bracketed display name (e.g. `<file>`).
- `mutex_groups` — list of clap `ArgGroup` mutex sets; an agent can refuse a combination locally without round-tripping through the binary. A mutex declared with `conflicts_with` alone is not listed.
- `subcommands` — present only when the command has nested subcommands (e.g. `items`, `blocks`).

The global flags — `--error-format` and the [output options](output-options.md#output-options) — appear once, under the document's root `global_flags` key, in the same entry shape, and in no command's `flags`. A command accepts its `.commands` flags plus every `global_flags` entry.

Feature-gate on its presence before driving flags from the schema:

```
# pseudocode
caps = tomlctl_capabilities()
if "agent_context" in caps.features:
    schema = caps.commands["tasks"]["subcommands"]["update"]["flags"]
    # build the invocation from schema
else:
    # fallback: parse `tomlctl tasks update --help`
```
