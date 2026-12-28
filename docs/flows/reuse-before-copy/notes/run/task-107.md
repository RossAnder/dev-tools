Status: done — the gate runner and the audit read a line continued with a backslash by one helper, and the audit names a wrapper with the runner's `tool_name`

```toml run-note
files_touched = ["tomlctl/src/gate/runner/mod.rs", "tomlctl/src/agents/audit.rs"]

[[provides]]
symbol = "gate::runner::unquoted_continuation"
path = "tomlctl/src/gate/runner/mod.rs"
use = "whether a backslash outside quotes joins its line to the next, taking the line break when it does"
changed = ""

[[provides]]
symbol = "gate::runner::parse_command"
path = "tomlctl/src/gate/runner/mod.rs"
use = "split a command into its cd prefix, assignments and words"
changed = "a command continued over lines with a backslash has the words of the same command on one line, where each continuation used to leave a line break in a word or as a word of its own"

[[provides]]
symbol = "agents::audit::without_wrappers"
path = "tomlctl/src/agents/audit.rs"
use = "a command less its leading time, timeout, nice, env and VAR=value words"
changed = "a wrapper written with .exe or .cmd, or with a backslashed path, is dropped too"

[[reuse]]
need = "read a backslash before a line break outside quotes"
found = "tomlctl/src/gate/runner/mod.rs quoted_backslash, which covers double quotes only"
did = "new"

[[reuse]]
need = "the tool a wrapper word names"
found = "tomlctl/src/gate/runner/mod.rs tool_name"
did = "called"

[[tangential]]
kind = "defect"
area = "tomlctl/src/agents/audit.rs"
summary = "without_wrappers tests a word for a wrapper's name before it tests for an assignment, so `T=/usr/bin/timeout cargo build` is read as a timeout and loses the word cargo as its duration"
why = "the run report then judges `build` instead of `cargo build` and can miss a breach; it did so before for a path with forward slashes, and now does for a backslashed one too"
proposal = "test is_assignment before the wrapper names"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 107"
result = "pass"
```

## What changed

`tomlctl/src/gate/runner/mod.rs`: `unquoted_continuation` sits beside `quoted_backslash`, and `lex` calls it before it opens a word, so a continuation standing alone leaves no empty word. A backslash at the end of the text still opens a word there. The new test covers a continuation between words, inside a word, at the start and at the end.

`tomlctl/src/agents/audit.rs`: `simple_commands` calls the same helper and reads as it did, including dropping a backslash at the end of the text. `without_wrappers` calls `runner::tool_name`, with a test over paths and suffixes.

## What a user sees changed

- Gate runner: a gate command written over several lines is recognised, scoped and rerun as it would be on one line. A stray line break no longer counts as an argument, so it can no longer pass for a path or a test filter.
- `agents audit` and the run report: a continued command is judged on its real words, and `timeout.exe 60 <command>` or `C:\bin\timeout 60 <command>` is judged as `<command>`. A narrowed test behind such a wrapper is now exempt, as it is behind `timeout 60`.
- The guard: nothing. It reads commands through `simple_commands`, whose result is unchanged, and calls neither `without_wrappers` nor `parse_command`. This was established by reading; the existing guard tests are left to the gate.

A wrapper path inside quotes is still not dropped, as before, because `without_wrappers` reads words with their quotes on.
