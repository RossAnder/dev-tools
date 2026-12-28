Status: done — a compile failure is noise when every located rustc error lies outside the task's files, whatever its notes, help, labels and warnings name

```toml run-note
files_touched = ["tomlctl/src/gate/runner/mod.rs", "tomlctl/src/plan/task_check.rs", "claude/skills/tomlctl/references/plan-task-check.md"]

[[provides]]
symbol = "log_paths"
path = "tomlctl/src/gate/runner/mod.rs"
use = "the repo paths a failed command's log names, surfaced as LogFacts::paths"
changed = "once a rustc error is located at a repo path, the locations of notes, help, ::: labels and warnings are left out, for the task check, the list runner's paths and the gate record's base skip alike"

[[reuse]]
need = "tell a rustc error's own location from those of its notes and of warnings"
found = "tomlctl/src/gate/runner/mod.rs log_paths"
did = "extended"

[[tangential]]
kind = "debt"
area = "claude/skills/tomlctl/references/plan-run.md"
summary = "The `base = \"skip\"` entry says a log's repo paths must all be new, without saying that a log with a located rustc error now names only the errors' own locations among rustc's"
why = "The gate record reads the same LogFacts::paths, so an error in a new file with a note into an old one now skips the base rerun, and the page does not tell its reader so"
proposal = "Link that sentence to Outcomes and exit in plan-task-check.md, which states the rule"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 250"
result = "pass"
```

## What changed

- `tomlctl/src/gate/runner/mod.rs`: `log_paths` follows which part of a rustc diagnostic each line is under. Of the `-->` and `:::` lines inside a diagnostic, only an error's own `-->` counts once an error is located at a repo path. Lines that are no rustc location always count: panics, other tools' output, and an arrow line outside any rustc diagnostic. Three tests cover this.
- `tomlctl/src/plan/task_check.rs`: `is_noise` itself needed no change. A new test runs it over logs in rustc's shape: error in the sibling's file with a note into the task's, error in the task's own file with a note into the sibling's, a warning in the task's file beside a sibling's error, errors in both, and a warning alone.
- `claude/skills/tomlctl/references/plan-task-check.md`: "Outcomes and exit" states the rule.

The task check was run once with the new tests and the old code: the rustc location test and the noise test failed. With the change it passes. The log format was read from a real `rustc 1.101.0` run over small scratch files, not from documentation.

## Choices the spec left open

- An error located only outside the repository, such as in the standard library, does not count as located. The log then keeps every path, so a note into the task's file still makes the failure the task's own.
- Only `error:`, `warning:` and codes of the form `[E0000]` open a diagnostic. Another tool's `error[some-rule]` leaves the paths as they were.
- A blank line ends a diagnostic, as in rustc's output.

## Known limit

An error raised inside a local macro is located in the macro's file, with the call site on a `:::` line. By the spec the call site does not count, so a caller at fault reads `noise` when the macro lives in a sibling's file. The milestone gate still catches it.
