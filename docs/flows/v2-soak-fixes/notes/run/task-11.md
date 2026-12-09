Status: done — --max-chars cuts text output, a template extends --select, rows aliases the row set, and text refusals name the JSON form

```toml run-note
files_touched = ["tomlctl/src/output.rs", "tomlctl/src/cli/dispatch.rs", "claude/skills/tomlctl/references/output-options.md", "tomlctl/tests/output_nesting.rs", "tomlctl/tests/plan_view.rs"]

[[deviations]]
what = "--max-chars on text output cuts the whole text as one string, with the trailing newline kept out of the count and restored after the marker, rather than cutting each line"
why = "the flag cuts each string value, and a text output is one string. One cut also bounds the output, which is what the soak's plan view --for worker --max-chars calls wanted. A per-line cut would keep every line of a long view"
means = ""

[[deviations]]
what = "the subcommand path a refusal reads comes from command_words, a walk of argv that skips flags and the values of value-taking globals, stored in a new OutputOpts.command field set in dispatch.rs"
why = "output.rs has no clap matches, and building Cli::command() on every run to walk the tree would cost every invocation. A unit test pins the global value-flag list to the clap tree so it cannot drift"
means = ""

[[deviations]]
what = "the JSON-form hint is added to every flag refused on text output, not only --select, and the table also covers get, json get, items list (without --raw) and tasks edges (without --dot)"
why = "a --lines or --get refusal on the same command needs the same pointer, and the extra rows name forms the code shows exist"
means = ""

[[deviations]]
what = "rows aliases the row set on a single-object report that has no rows field and exactly one top-level array field: --select, --get and --template read a copy under rows, and --rows rows re-roots on the field. On a declared row report, --rows rows is a no-op"
why = "plan emit commit-notes prints one object {tasks:[...]}, so it has no declared row field. A report with two arrays is ambiguous and keeps today's error"
means = ""

[[deviations]]
what = "beside --select, a template path that starts with * is still refused, with a new message. A template path under a * select path extends the select with its *-free prefix"
why = "a path that starts with * has no prefix a select path can carry, so the projection the list verbs apply first would drop what the template reads"
means = ""

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 11"
result = "pass"
```

## What changed

This run continued the earlier attempt's edits. That attempt failed only because task 10's `claude/skills/tomlctl/references/backlog.md` had 601 lines, one over the reference ceiling. The file now has 600 lines, and the task check passes all 9 of its checks.

- `tomlctl/src/output.rs`:
  - `print_text` and `print_raw_value` now apply `--max-chars` through `cap_text` instead of refusing it.
  - Every other flag is still refused on text output. When `JSON_FORMS` has the command, the refusal now ends `; for JSON use <form>`. `plan view` names `plan view --for digest`, or `tasks show <id> --with spec` for one task. `plan check` names nothing.
  - `OutputOpts.command` holds the command words, which `command_words` builds.
  - `validate` no longer refuses a template path outside `--select`. Instead, `configure` runs `imply_template_select`, which adds each such path to the selection.
  - The `rows` alias is handled by `row_set_field`, `alias_rows` and the `--rows rows` arm of `emit`.
  - Unit tests cover each behaviour. JSON output for existing valid flag combinations is unchanged: the new code runs only where the old code refused.
- `tomlctl/src/cli/dispatch.rs`: `output_opts` takes argv and sets `command`.
- `claude/skills/tomlctl/references/output-options.md`: documents the three behaviours and the JSON-form hint.
- `tomlctl/tests/output_nesting.rs`: `template_renders_after_select` now checks that a template path outside `--select` renders.
- `tomlctl/tests/plan_view.rs`: the refusal test now checks the JSON-form hint, and the new `max_chars_text_cuts_the_markdown_projection` checks the cut on `plan view` text.
