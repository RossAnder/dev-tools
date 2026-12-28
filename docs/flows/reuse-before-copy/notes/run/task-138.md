Status: done — `plan emit gate-list --run-dir` shapes its report before it writes, so a refused output path leaves the directory as it was

```toml run-note
files_touched = ["tomlctl/src/output.rs", "tomlctl/src/plan/emit.rs", "tomlctl/src/plan/gate/run_dir.rs", "tomlctl/tests/plan_emit.rs"]

[[provides]]
symbol = "output::print_json_line_after"
path = "tomlctl/src/output.rs"
use = "print a compact report from a verb that also writes files: the report is shaped first, then the write runs, then it is printed"
changed = ""

[[provides]]
symbol = "run_dir::check, run_dir::create"
path = "tomlctl/src/plan/gate/run_dir.rs"
use = "resolve and refuse a `--run-dir` without writing, and create it afterwards; `prepare` is the two together"
changed = ""

[[provides]]
symbol = "run_dir::entry_id"
path = "tomlctl/src/plan/gate/run_dir.rs"
use = "the id a written list gives the entry at an index, before the list is written"
changed = ""

[[reuse]]
need = "check the output paths of a report before a write"
found = "tomlctl/src/output.rs print_json_line, over emit_one"
did = "extended"

[[reuse]]
need = "resolve a run directory without creating it"
found = "tomlctl/src/plan/gate/run_dir.rs prepare"
did = "extended"

[[reuse]]
need = "the ids of a list's entries before it is written"
found = "tomlctl/src/plan/gate/run_dir.rs write_headed"
did = "extended"

[[tangential]]
kind = "defect"
area = "tomlctl/src/review/digest.rs"
summary = "`review report --out` writes the markdown file and then refuses an unknown output path through print_json_line"
why = "A non-zero exit follows a landed write. A comment there accepts this because a retry rewrites the same bytes, so the harm is small"
proposal = "Pass the atomic_write to output::print_json_line_after and drop the comment"

[[tangential]]
kind = "defect"
area = "tomlctl/src/plan/task_check.rs"
summary = "`plan task-check` clears its directory, runs every check and records the result, and only then refuses an unknown output path"
why = "The checks ran and may all have passed, yet the exit is 1 and the outcome is not printed, so the caller runs them again"
proposal = "The report depends on the results, so it cannot be shaped first; print it with print_json_compact, which warns instead of failing"

[[tangential]]
kind = "defect"
area = "tomlctl/src/plan/progress.rs"
summary = "`plan progress` writes progress.json and then refuses an unknown output path through print_json_line"
why = "A non-zero exit follows a landed write; a retry rewrites the feed, so the harm is small"
proposal = "Pass write_feed to output::print_json_line_after"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 138"
result = "pass"
```

## What changed

- `tomlctl/src/output.rs`: `print_json_line_after` shapes the report, runs the caller's write, then prints the
  bytes already shaped. `print_json_line` is now that call with nothing to write, so there is one version of the
  output check. Every shaping refusal, such as `--limit`, `--rows` or `--omit` misuse, is caught before the
  write, not only an unknown path.
- `tomlctl/src/plan/gate/run_dir.rs`: `prepare` is split into `check`, which writes nothing, and `create`. The
  `c1` onward numbering moved into `entry_id`, which both the writer and the printed report call.
- `tomlctl/src/plan/emit.rs`: `RunDirCall::check` returns a `PendingRunDir`, whose `write` runs inside
  `print_json_line_after`. The full, narrow and base lists all go this way. A directory outside the repository
  or already holding files is still refused before an output path is.
- `tomlctl/tests/plan_emit.rs`: three tests, one per kind of list, refuse an unknown `--select`, `--get` and
  `--template` path over an absent and then an empty directory, then make a correct call into it. All three
  failed before the change, on the directory having been written, and pass now.

The existing `run_dir_*` tests in `plan_emit` and the unit tests in `run_dir.rs` cover the unchanged output and
files; the accept check does not select them, so they were not run here and are left to the milestone's gate.

## Other verbs

No other `plan emit` leaf writes anything. The `plan run` and `review` verbs that write their stores print through
`print_json_compact` or `print_rows_compact`, which warn and exit 0 when an option cannot be applied. `review report`
is the exception, recorded above; `plan progress` and `plan task-check` were found in the same search.
