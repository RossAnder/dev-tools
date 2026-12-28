Status: done — the guard and the audit read a continued heredoc line and an escaped `$'…'` quote as the shell does, and the redirection pattern is gone

```toml run-note
files_touched = ["tomlctl/src/agents/audit.rs", "tomlctl/src/gate/runner/mod.rs"]

[[deviations]]
what = "`Nesting::quoted` became `line_goes_on`, which is also true after an escaped line break"
why = "its one caller asks whether the next line belongs to this one, and a test for a trailing backslash in audit.rs would misread an escaped backslash or one in a comment"
means = "hold it in the same way while the line is continued"

[[deviations]]
what = "`Nesting` pairs the two `$` of `$$`"
why = "it took the quote in `$$'a\\'` for an escaping one; now that `lex` asks `Nesting` which quotes those are, that would have hidden a copy the guard sees today"
means = "call Nesting: it already knows the `$'…'` quote"

[[provides]]
symbol = "gate::runner::lex"
path = "tomlctl/src/gate/runner/mod.rs"
use = "read a shell command into words and operators"
changed = "a `$'…'` word goes on past an escaped quote; in its text `\\'`, `\\\"` and `\\\\` lose their backslash, other escapes and the leading `$` stay, and it still counts as expanding"

[[provides]]
symbol = "gate::runner::Nesting::line_goes_on"
path = "tomlctl/src/gate/runner/mod.rs"
use = "whether the line read last goes on with the next: an escaped break, or a break inside a quote"
changed = "was `quoted`, which left out the escaped break"

[[provides]]
symbol = "gate::runner::Nesting::read"
path = "tomlctl/src/gate/runner/mod.rs"
use = "find comments, `$'…'` quotes, heredocs and quoted substitutions in shell text"
changed = "the second `$` of `$$` opens no quote and no substitution, so `\"$$(a)\"` lists none"

[[provides]]
symbol = "agents::audit::without_heredoc_bodies"
path = "tomlctl/src/agents/audit.rs"
use = "a command less the heredoc bodies that are file content"
changed = "a body starts below the whole joined line, so a shell named after a trailing backslash keeps it, and a delimiter split over a continued line is read"

[[reuse]]
need = "which words of a line are redirection targets"
found = "tomlctl/src/agents/audit.rs simple_commands, over runner::lex"
did = "called"

[[reuse]]
need = "which apostrophes open a `$'…'` quote"
found = "tomlctl/src/gate/runner/mod.rs Nesting"
did = "extended"

[[reuse]]
need = "whether a line goes on after a backslash"
found = "tomlctl/src/gate/runner/mod.rs Nesting::quoted"
did = "extended"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 187"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --lib --no-fail-fast -E 'test(/^(agents|gate::runner|plan::run_report)::/)'"
result = "pass"
```

## What changed

**`tomlctl/src/gate/runner/mod.rs`**: `Nesting` marks each `$'…'` quote, and `lex` asks it which quotes those are, so a backslash there escapes the next character. `Nesting` also knows when a line ends in an escaped break. The other users of `lex` (`parse_command`, `after_first_word`, and the segments of the run report) see only the change to `$'…'` words. Tests cover both.

**`tomlctl/src/agents/audit.rs`**: `without_heredoc_bodies` holds each heredoc until the line it stands on really ends. `names_shell` takes its words from `simple_commands` and leaves out those a redirection names. What a substitution holds is read by itself, also inside a target, and a quoted word is read again without its quotes, since it can be a script. The `REDIRECTION` pattern is deleted.

## Request

Q17, one change to the constraints: granted. One existing case of `a_command_is_read_into_words_with_their_spans_and_redirections`, `a $'b\'c # d'`, expected the misreading this task removes. It now expects one word, `a@0-1 $b'c # d@2-13`; the end offset is the ruling's correction of the 14 I had asked for. Every other existing test is unchanged.

## What it means for the guard

- More is seen: a copy after an escaped quote, a heredoc fed to a shell on a continued line, and a shell named in a backquoted target or right before an escaped line break.
- Less is kept: a body whose only mention of a shell is in a quoted or escaped target, such as `> 'my sh'`, or after `>|`. Those name a file, so nothing runs.
- A shell on the line below a `>` that ends its line now counts as named. That is no valid shell.
- To look for a bypass I compared the old pattern and the new reading over 300,000 generated lines with a throwaway test, since removed, and read the 70 shortest differences each way. They showed one loss: a shell below a comment ending in a backslash, inside a quoted script. That is fixed and has a case. I did not repeat the comparison after the fix.

The rarer forms kept in B-af672f24 are untouched.
