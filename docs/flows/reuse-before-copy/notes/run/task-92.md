Status: done — every id list comes from one definition, and every payload flag's help ends in one of two shared sentences

```toml run-note
files_touched = [
  "tomlctl/src/cli/dispatch.rs",
  "tomlctl/src/cli/types/backlog.rs",
  "tomlctl/src/cli/types/cmd.rs",
  "tomlctl/src/cli/types/inputs.rs",
  "tomlctl/src/cli/types/owners.rs",
  "tomlctl/src/cli/types/plan.rs",
  "tomlctl/src/cli/types/shared.rs",
  "tomlctl/src/cli/types/tasks.rs",
  "tomlctl/src/plan/request.rs",
  "tomlctl/src/plan/surface.rs",
  "tomlctl/src/review/add.rs",
  "tomlctl/src/review/apply.rs",
  "tomlctl/src/review/cells/args.rs",
  "tomlctl/src/review/cover.rs",
  "tomlctl/src/review/escalation.rs",
  "tomlctl/src/review/query.rs",
  "tomlctl/src/review/reproduce.rs",
  "tomlctl/src/review/schedule.rs",
  "tomlctl/src/review/triage.rs",
  "tomlctl/src/review/verdict.rs",
]

[[deviations]]
what = "the PAYLOAD argument of `agents record` takes its help from `json_payload!` too"
why = "it is read by the same reader and named only stdin; the alternative was to leave the one positional payload with its own wording"
means = "F476: use the macros for every payload flag"

[[deviations]]
what = "remarks that followed the source sentence in the help of `plan run report --ndjson` and `plan run duplicates --ndjson` now come before it"
why = "the shared sentence ends the text"
means = "F476: a macro ending in the reader's sentence"

[[provides]]
symbol = "cli::types::ItemIds, TaskIds"
path = "tomlctl/src/cli/types/shared.rs"
use = "a list of text or numeric ids on the command line, positional or `--id`, split on commas; read with `into_ids`"
changed = "`owners remove`, `plan request applied`, `plan surface remove` and `review show`, `triage`, `apply`, `schedule` and `reproduce-status` now take `--id` as well"

[[provides]]
symbol = "ids_help, ids_optional_under"
path = "tomlctl/src/cli/types/shared.rs"
use = "set the help of a flattened id list, or lift its requirement under a flag that stands in for the ids"
changed = "visible to the review modules"

[[provides]]
symbol = "ndjson_source!"
path = "tomlctl/src/cli/types/shared.rs"
use = "the help of a flag read by `read_ndjson_source`: what the rows are, then the sources it takes"
changed = ""

[[provides]]
symbol = "json_payload!"
path = "tomlctl/src/cli/types/shared.rs"
use = "the help of an argument read by `read_json_value_from_arg`: what the value is, then the sources it takes"
changed = ""

[[reuse]]
need = "a list of ids on the command line"
found = "tomlctl/src/cli/types/shared.rs ItemIds, tomlctl/src/cli/types/tasks.rs TaskIds"
did = "extended"

[[reuse]]
need = "the help text of a payload source flag"
found = ""
did = "new"

[[reuse]]
need = "parse the command line in a unit test"
found = "tomlctl/src/test_support.rs on_cli_stack"
did = "called"

[[tangential]]
kind = "debt"
area = "claude/skills/tomlctl/references"
summary = "the payload sources line of review.md does not say that `--ndjson` takes a `.toml` record file, and the PAYLOAD row of agents.md does not say that it takes `@<path>`"
why = "the pages now say less than `--help` does"
proposal = "add the missing source to each line"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 92"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-fail-fast -E 'test(/^cli::types::shared::/) + test(/^capabilities::/) + test(/^id_aliases::/) + test(/^owners::/) + test(/^review_(schedule|apply|reproduce|triage)::/) + test(/^plan_surface::/)'"
result = "pass"
```

## What changed

- `cli/types/shared.rs`: one `id_list!` macro produces `ItemIds` and `TaskIds`. The two help macros sit beside it. New tests cover the id lists of the eight verbs, the flags that stand in for ids, the help of `json set --json`, and the closing sentence of every value-taking `--json` and `--ndjson` in the command tree.
- `cli/types/tasks.rs`: `TaskIds` moved out. The help of `tasks update --ndjson` now names the leading `@`. `TaskKeys` was already gone when this task started, removed by an earlier task.
- The eight verbs flatten `ItemIds`. `review schedule --all` and `review reproduce-status --flow` conflict with both `ids` and `id`, and lift the ids' requirement through `ids_optional_under`.
- `cli/types/cmd.rs`: `json set --json` has help.
- `review reproduce`, `review escalation record` and `review escalation fix` now say that `--ndjson` takes a `.toml` record file.
- `tasks add-many --ndjson` and `backlog add-many --ndjson` say what their rows are, where they said "NDJSON source".

`plan request applied` and `plan surface remove` had no help for their ids and now have one, and their usage shows `ID,...`. `review escalation record --index` keeps its own text because it reads JSON only, and so does `plan run gate --blocks`, which reads free text.

`cli/types/items.rs` and `tasks/dispatch.rs` needed no edit. The narrow run passed all 201 tests it selected.
