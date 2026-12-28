Status: done — the guard and the audit read quotes and tool names with the runner's own functions, and a rerun keeps parentheses inside a .NET test name

```toml run-note
files_touched = ["tomlctl/src/agents/audit.rs", "tomlctl/src/agents/transcript.rs", "tomlctl/src/flow/active.rs", "tomlctl/src/flow/tracking.rs", "tomlctl/src/gate/base.rs", "tomlctl/src/gate/run_list.rs", "tomlctl/src/gate/runner/cargo.rs", "tomlctl/src/gate/runner/cheap.rs", "tomlctl/src/gate/runner/dotnet.rs", "tomlctl/src/gate/runner/js.rs", "tomlctl/src/gate/runner/mod.rs", "tomlctl/src/gate/runner/python.rs", "tomlctl/src/gate/runner/rerun.rs"]

[[provides]]
symbol = "gate::runner::tool_name"
path = "tomlctl/src/gate/runner/mod.rs"
use = "the tool a command word names: its file name less .exe or .cmd"
changed = "the cargo, dotnet and pytest adapters and the audit now also drop .cmd, and the tree-copy check and its wrappers drop .exe"

[[provides]]
symbol = "gate::runner::quoted_backslash"
path = "tomlctl/src/gate/runner/mod.rs"
use = "read what follows a backslash inside double quotes, over a peekable char_indices iterator"
changed = "a backslash before a line break inside double quotes now joins the lines in a gate command; the guard and the audit keep a backslash that escapes nothing"

[[provides]]
symbol = "gate::runner::rerun::without_arguments"
path = "tomlctl/src/gate/runner/rerun.rs"
use = "a .NET test name less the argument list it ends in"
changed = "moved from dotnet.rs; space before the argument list is trimmed, and a rerun no longer cuts a name that does not end in a closing parenthesis"

[[reuse]]
need = "the tool name of a command word"
found = "tomlctl/src/gate/runner/js.rs and cheap.rs tool_name"
did = "extended"

[[reuse]]
need = "read a backslash inside double quotes"
found = "the arm of lex in tomlctl/src/gate/runner/mod.rs"
did = "extended"

[[reuse]]
need = "a test name less its arguments"
found = "tomlctl/src/gate/runner/dotnet.rs without_arguments"
did = "extended"

[[reuse]]
need = "start and run git clear of a hook's variables"
found = "tomlctl/src/git_stdin.rs git_at, git_stdout, git_quiet, git_failed, git_not_started"
did = "called"

[[reuse]]
need = "a path as text with forward slashes"
found = "tomlctl/src/io.rs slashed_display"
did = "called"

[[reuse]]
need = "whether a stored path is absolute on any platform"
found = "tomlctl/src/io.rs absolute_anywhere"
did = "called"

[[reuse]]
need = "strip a leading byte-order mark"
found = "tomlctl/src/io.rs strip_bom"
did = "called"

[[reuse]]
need = "a validation refusal that is its message alone"
found = "tomlctl/src/errors.rs refusal"
did = "called"

[[tangential]]
kind = "defect"
area = "tomlctl/src/gate/runner/mod.rs"
summary = "lex reads an unquoted backslash before a line break as a literal line break in the word, where the shell joins the lines"
why = "a command continued over two lines gains a word holding a line break, which an adapter may take for a test name or a path"
proposal = "drop both characters in lex's unquoted backslash arm, as simple_commands in tomlctl/src/agents/audit.rs does"

[[tangential]]
kind = "debt"
area = "tomlctl/src/agents/audit.rs"
summary = "without_wrappers still works out a wrapper's name by hand, splitting at / only and keeping .exe"
why = "timeout.exe before a worker's own check is not dropped, so the check would be reported; it hides nothing"
proposal = "call runner::tool_name there"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 68"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --lib -E 'test(/^(agents::audit|agents::transcript|flow::active|flow::tracking|gate::runner)::/)'"
result = "pass"
```

## What changed

- `gate/runner/mod.rs`: `tool_name` and `quoted_backslash` are new and shared; `lex` calls the second. Tests cover the continuation and the tool name.
- `gate/runner/{js,cheap,python,dotnet,cargo}.rs`: their own tool-name code is gone. `dotnet.rs` also strips a byte-order mark with `io::strip_bom`, and `python.rs` shows a path with `io::slashed_display`.
- `gate/runner/rerun.rs`: `without_arguments` lives here and `methods` calls it.
- `agents/audit.rs`: `simple_commands` reads a backslash in double quotes with the runner's function. `copies_tree`, `is_lead`, `bash_searches`, `single_project_build`, `is_task_check` and `names_shell` call `runner::tool_name`, and `copies_tree` calls `is_lead` in place of its copy.
- `agents/transcript.rs`, `flow/active.rs`: `io::absolute_anywhere` decides whether a stored path is absolute. A worktree whose second character is `:` after something other than a letter no longer counts as machine-local, as the finding asks.
- `flow/active.rs`, `flow/tracking.rs`: git runs through `git_stdin`; the private starter and its variable lists are gone, and the error texts are the same.
- `gate/base.rs`, `gate/run_list.rs`: `shown` is replaced by `io::slashed_display`, and `run_list.rs` imports `errors::refusal`.

## Security

The guard's bars are matched against words read more nearly as Bash reads them. A backslash before `"`, `\`, `$` or a backquote inside double quotes is dropped as before; before a line break both characters go, where the line break used to stay; before anything else it now stays. Both quoted forms of a backslashed path are tested against the bar `ui-inspector` carries. Dropping `.exe` and `.cmd` only adds names the tree-copy and search checks recognise. For the two worker exemptions, `is_task_check` and `single_project_build`, it adds `tomlctl.cmd` and `dotnet.cmd`; an agent able to put such a file in place could already have used the `.exe` name.

## Limits

A name that ends in `)` is still cut at its first `(`, as the finding's fix keeps, so an F# name that itself ends in parentheses, or a theory whose name also holds them, is still cut too early.

The first task check met a compile failure in files other tasks held; the second passed whole.
