Status: done — the audit asks the gate runner's reader where an assignment ends, and its own scan is gone

```toml run-note
files_touched = ["tomlctl/src/agents/audit.rs", "tomlctl/src/gate/runner/mod.rs"]

[[deviations]]
what = "The word token's `end` is an `Option`, empty when the word holds a quote that is never closed, instead of a plain offset beside a separate flag."
why = "The existing `expands` mark also covers `$` and globs, so it cannot tell an unclosed quote apart. A second flag would allow a word that is both unclosed and ended."
means = "Give the runner's word token its end offset beside its start"

[[deviations]]
what = "The `(` of a `$(` ends the assignment, so `X=$(cargo build) true` leaves `(cargo build) true`."
why = "It is where the runner's reader already ends the word. Reading on to the closing `)` would be nearer to the shell's value, but would drop a build run inside the substitution from the text the report judges. The cost is a few false reports, described in the prose."
means = "a small function in the runner's module that returns the text after the first word of a command"

[[provides]]
symbol = "runner::after_first_word"
path = "tomlctl/src/gate/runner/mod.rs"
use = "the text after a command's first shell word, or `None` when that word holds an unclosed quote or the text opens with no word"
changed = ""

[[provides]]
symbol = "audit::without_wrappers"
path = "tomlctl/src/agents/audit.rs"
use = "strip the wrappers and assignments before a command"
changed = "an operator right after an assignment now ends it and is kept, a `$(` included: `X=1;cargo build` leaves `;cargo build`, where it left `build`"

[[reuse]]
need = "find where a shell word ends"
found = "tomlctl/src/gate/runner/mod.rs lex"
did = "extended"

[[tangential]]
kind = "debt"
area = "tomlctl/src/agents/audit.rs"
summary = "`simple_commands` in the audit still splits a command into words with its own loop over quotes, backslashes and operators, beside the runner's `lex`."
why = "The two share only the two backslash helpers, so another change to how a word is read has to be made in both."
proposal = "Give `lex` what `simple_commands` needs, which is the redirections told apart and line breaks as separators, and build `simple_commands` on its tokens; `parse_command` must keep its present answers."

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 141"
result = "pass"
```

## What changed

`tomlctl/src/gate/runner/mod.rs`: a word token carries its end offset. The new `after_first_word` reads it, with a test of its own. `parse_command` ignores the new field, and the text, start and expansion mark of every token are set as before, so its words, `plain` and `run_end` are the same for every command. No present user of the reader sees a change.

`tomlctl/src/agents/audit.rs`: `after_shell_word` is deleted and `without_wrappers` calls `runner::after_first_word`. Four cases are added to its test: the two operator cases, an unclosed quote later in the command, and a substitution.

## What a user will see changed

This shows only where an operator touches the assignment, mostly in the audit rows of `plan run report`:

- `X=1&cargo build`, `X=1|cargo build` and `X=$(cargo build) true` are now judged as builds. The first word after the operator used to be dropped with the assignment.
- `X=$(pwd) cargo test -- name` and `X=1>out cargo test -- name` now keep the text from the operator on, so a narrow test written this way can be reported as a breach where it was allowed before. A space before the `>` already had that effect.
- A Unicode space, such as a no-break space, no longer ends an assignment's value, as in the shell.

These follow from reading the code; the tests cover what `without_wrappers` returns, not the report's rows for them.
