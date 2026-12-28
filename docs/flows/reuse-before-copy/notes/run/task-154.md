Status: done — the audit and the guard take their words from the gate runner's reader, and the audit's own scan is gone

```toml run-note
files_touched = ["tomlctl/src/agents/audit.rs", "tomlctl/src/gate/runner/mod.rs"]

[[provides]]
symbol = "runner::lex"
path = "tomlctl/src/gate/runner/mod.rs"
use = "read a shell command into words, operators, redirections and line breaks, each word and operator with its byte span"
changed = "each redirection form is one operator, a line break is a token, an operator carries its end, and a comment is read on as words after its `#` mark; `parse_command` and `after_first_word` answer as before"

[[reuse]]
need = "read a command into words, operators and redirections"
found = "tomlctl/src/gate/runner/mod.rs lex"
did = "extended"

[[tangential]]
kind = "defect"
area = "tomlctl/src/gate/runner/mod.rs"
summary = "An apostrophe in a comment opens a quote for the guard and the audit: in `# don't` followed by a line `cp -r . /tmp/x`, the copy is read as part of the comment's word and is not seen."
why = "A barred command below such a comment gets past the guard. It did so before this change too."
proposal = "Read quotes and backslashes inside a comment as plain characters in `lex`, up to the line break. The runner stops at the comment's mark, so its answers stay. An option quoted inside a comment, such as `# \"--target-dir\" /tmp/x`, would stop being denied, which no one needs."

[[tangential]]
kind = "debt"
area = "tomlctl/src/plan/run_report.rs"
summary = "`split_segments` splits a command at `&&`, `||`, `;` and line breaks with the `SEPARATOR` regex, which does not know quotes, beside `runner::lex`, which does."
why = "A separator inside quotes or a comment splits a segment in the run report, where the guard and the runner read one word."

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 154"
result = "pass"
```

## What changed

`tomlctl/src/gate/runner/mod.rs`: `lex` and its `Token` are visible to the crate. The two backslash helpers are private again, since only `lex` uses them. `lex` now gives what the audit needs as facts in the tokens, with no switch. `parse_command` and `after_first_word` skip the line-break token. A new test pins a run over several lines and a run ended by a comment.

`tomlctl/src/agents/audit.rs`: `simple_commands` is built from those tokens. A descriptor is the word of digits that ends where its redirection starts.

## How the answers were compared

The table test over `simple_commands` was written first and passed on the old code, then passed unedited on the new code.

A temporary test, since removed, ran the old and new readers over 645,411 generated commands: every sequence of up to four pieces from a set of 22 (quotes, backslash, operators, line break, `#`, `2>&1` and others), and 400,000 random ones of twelve pieces. `parse_command` and `after_first_word` gave the same answer for all of them.

## The one answer that changed

`simple_commands` differed on 198 of those commands, all with a backslash and line break straight after `2>&1`:

- Usually only the span of the `1` is shorter, by the continuation. Nothing uses the span of a redirection's target.
- When more text is glued on after the continuation, as in `2>&1\` and then `foo` at the start of the next line, that text is now an ordinary word, where it was part of the redirection's target `1foo`. Nobody is worse off: a command written that way names a descriptor that does not exist and is a mistake in the shell, and an ordinary word is looked at by the guard where a target was passed over.

The usual form, with a space before the backslash or before the next word, reads as it did.

## Security

The command guard relies on this reader. The comparison above is what rules out a new way past it, along with the unedited tests of the guard, the audit and the runner. The gap described under the first tangential entry was there before and is unchanged.
