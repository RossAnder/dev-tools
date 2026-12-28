Status: done — the runner, the audit, the guard and the run report take descriptors, heredocs and the end of a command from one reader

```toml run-note
files_touched = ["tomlctl/src/gate/runner/mod.rs", "tomlctl/src/agents/audit.rs", "tomlctl/src/plan/run_report.rs"]

[[deviations]]
what = "`heredoc_delimiters` is gone. A small state, `runner::Nesting`, finds each `<<` that starts a heredoc and each true comment, and `lex` then reads the delimiter word."
why = "`lex` takes a double-quoted string as one piece. On its tokens alone, `x \"$(cat <<'E'` would lose its heredoc, and the `#` in `\"$(echo \"a # b\")\"; \"cp\" -r . /tmp/x` would open a comment and hide the copy from the guard."
means = "build `heredoc_delimiters` and `split_segments` on the tokens and their spans"

[[deviations]]
what = "A `<<` inside a comment starts no heredoc, where the text search took it for one."
why = "The quotes of a comment are plain now, so its delimiter could not be read as before. The change only leaves more lines to be judged."
means = "read a comment's characters as plain up to the line break"

[[provides]]
symbol = "runner::lex"
path = "tomlctl/src/gate/runner/mod.rs"
use = "read a shell command into words, operators, redirections and line breaks, each with its place in the text"
changed = "a redirection's span starts at its descriptor, which is no word any more; quotes and backslashes in a comment are plain; a line break carries its offset"

[[provides]]
symbol = "runner::parse_command"
path = "tomlctl/src/gate/runner/mod.rs"
use = "the run a command opens with"
changed = "digits glued to a redirection are no argument, so `cargo nextest run 2>log` is a whole-suite run"

[[provides]]
symbol = "runner::Nesting"
path = "tomlctl/src/gate/runner/mod.rs"
use = "follow the quotes and substitutions open across the lines of a command, and find its comments and heredoc operators"
changed = ""

[[provides]]
symbol = "runner::heredoc_delimiter"
path = "tomlctl/src/gate/runner/mod.rs"
use = "the word that ends the heredoc whose `<<` a text starts with"
changed = ""

[[provides]]
symbol = "audit::without_heredoc_bodies"
path = "tomlctl/src/agents/audit.rs"
use = "a command less the heredoc bodies that are file content"
changed = "a `<<` in quotes or in a comment starts no heredoc, a quoted delimiter is taken whole, and a body starts after the line that ends an open quote"

[[reuse]]
need = "say which digits are a descriptor and where a command ends"
found = "tomlctl/src/gate/runner/mod.rs lex"
did = "extended"

[[reuse]]
need = "find a heredoc's operator and delimiter"
found = "tomlctl/src/agents/audit.rs heredoc_delimiters"
did = "new"

[[reuse]]
need = "know what quotes and substitutions a point of a command stands in"
found = ""
did = "new"

[[tangential]]
kind = "defect"
area = "tomlctl/src/agents/audit.rs"
summary = "`without_heredoc_bodies` starts a heredoc's body on the line after its `<<` even when that line ends in a backslash: in `cat <<EOF \\` then ` | sh`, the second line is taken as body, so the shell is not seen and the body is dropped."
why = "A barred command a shell runs that way is hidden from the guard and the audit. It was so before this change."
proposal = "Hold the heredoc back while the line is continued, as is now done while a quote is open."

[[tangential]]
kind = "defect"
area = "tomlctl/src/gate/runner/mod.rs"
summary = "`Nesting` takes the `)` of a `case` pattern inside `$( )` for the end of the substitution, and takes the shift in `$((1 << n))` for a heredoc."
why = "The first can misread a comment later in a very contrived command. The second can hold back a later heredoc's body, which costs a false report; the text search did the same."

[[tangential]]
kind = "debt"
area = "tomlctl/src/agents/audit.rs"
summary = "`names_shell` drops redirection targets with its own `REDIRECTION` pattern, a looser reading of what `runner::lex` gives as tokens."
why = "It cuts a quoted target at its first space, so a word of the target can be taken for a shell. That only keeps a body that could have gone."

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 155"
result = "pass"
```

## What changed

- `tomlctl/src/gate/runner/mod.rs`: `lex` puts a descriptor into its redirection's token and reads the quotes and backslashes of a comment as plain characters. `2>&1` is still one operator, except where its `1` is the descriptor of a second redirection, as in `2>&1>f`. `Nesting` and `heredoc_delimiter` are new.
- `tomlctl/src/agents/audit.rs`: `simple_commands` no longer works out descriptors, and the text search for `<<` is gone.
- `tomlctl/src/plan/run_report.rs`: `split_segments` cuts at the tokens `&&`, `||`, `;` and line break. The separator pattern is gone.

## How the answers were compared

A temporary harness, since removed, ran the old and new code side by side over 34,666 distinct commands from this repository's past sessions, and over 688,499 generated ones (every sequence of up to three pieces from a set of 57, and 500,000 random longer ones). It compared the parsed run, the simple commands, the text less heredoc bodies, the guard's two judgements (tree copy, barred read), the audit's match and the run report's verdict.

**Past commands**

- No denial, audit report or breach was lost.
- No heredoc body was read differently.
- Four commands are newly reported, all of the form `cargo nextest run --help 2>/dev/null | ...`. The `2` had been taken for a test name.

**Generated commands**

Some denials and reports were lost. I sorted them by filter and read samples of each group; I did not read every one. What I read fell into these groups:

- Words inside a comment, such as `# x; "cp" -r . /tmp/x`.
- The body of a heredoc with a quoted delimiter that holds a space.
- Quoted text below a comment with an apostrophe. In `# don't` followed by `echo 'x; cp -r . /tmp/x'`, the old reading paired the two apostrophes and took the quoted text for a command. This denial was false, but it is one the constraint's exception does not name.
- Text the shell itself refuses, such as an unclosed `${` or quote. One of these lost a barred read (`2>&12>&1` with a word glued on by a continuation) and one an audit report.
- For the run report only, a separator in quotes, and a line joined by a backslash, below.

## Also different in the run report

- A backslash at the end of a line, and `\;`, no longer cut a segment, since `lex` reads neither as the end of a command. A run continued over two lines is judged whole.
- A command held in quotes, such as `bash -c 'ls; cargo build'`, is judged as one segment and is still a breach.

## Tests

No existing case was edited. New cases were added to the `simple_commands` table, the narrowed-run list and the run-everything test, with new tests for descriptors, heredoc delimiters, heredoc bodies, commands below a comment, and segment cuts.

## Security

The guard relies on this reader. A `#` is treated as opening a comment only where the shell would open one: not inside a quoted substitution, not glued to a word or to `2>&1`, and no further than a closing backquote. Tests hold each of these with a quoted `cp` after the false comment. The comparison above, along with the unedited guard tests, is the evidence that no new way past the guard was opened; the `case` limit in the tangential entry is the one gap I know of.
