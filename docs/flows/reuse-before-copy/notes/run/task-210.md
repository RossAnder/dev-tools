Status: done — the guard and audit read shifts, kept heredoc bodies, subshell `cd`s, wrapper option values, nested quotes and shell keywords as the shell does

```toml run-note
files_touched = [
  "tomlctl/src/gate/runner/mod.rs",
  "tomlctl/src/agents/audit.rs",
  "tomlctl/src/agents/guard.rs",
  "claude/skills/tomlctl/references/agents.md",
]

[[deviations]]
what = "A kept heredoc body is dropped when a quote is open at any depth (`Nesting::in_quote`), not only when `line_goes_on()` says so."
why = "`line_goes_on` looks at the innermost bracket only, so a body ending in `say \"$(` would still have hidden every later command. It also counts a trailing backslash, which ends no quote."
means = "If line_goes_on() says the body ends inside a quote"

[[deviations]]
what = "The table of valued options also covers `exec -a`, the word-valued options of `xargs`, and `sudo`'s long forms, `-D` and `-R`."
why = "`xargs` and `exec` are leads read by the same function, so their word values would hide the command in the same way. The alternative, only the listed options, left `xargs -I {} cp -r . x` allowed."
means = "Keep one table of valued options per wrapper, as listed"

[[deviations]]
what = "One table, `LEADS`, replaces both `COPY_WRAPPERS` and `RUNS_NEXT`, and `command_at` replaces `is_lead`."
why = "Two findings asked for the same scan to change; one table holds the lead words and their valued options together."
means = "Have is_lead take the RUNS_NEXT words too"

[[provides]]
symbol = "command_at"
path = "tomlctl/src/agents/audit.rs"
use = "the place of the word a simple command runs, past wrappers, shell keywords, their options and the values of those"
changed = "replaces is_lead: a copy, search or `-c` script after a word-valued option, a shell keyword or xargs is now found"

[[provides]]
symbol = "without_heredoc_bodies"
path = "tomlctl/src/agents/audit.rs"
use = "a command less its file-content heredoc bodies"
changed = "a kept body loses the content of its own heredocs, and one that ends inside a quote is removed; a long quoted argument takes linear time"

[[provides]]
symbol = "commands_run"
path = "tomlctl/src/agents/audit.rs"
use = "every simple command a Bash command runs, with its directory"
changed = "a `cd` inside `( )`, `$( )` or `<( )` ends at the `)`"

[[provides]]
symbol = "lex"
path = "tomlctl/src/gate/runner/mod.rs"
use = "splitting shell text into words and operators"
changed = "a double-quoted string ends where the shell ends it, and what a `$( )`, `${ }` or backquotes inside it hold is kept as written, quotes and backslashes included"

[[provides]]
symbol = "Nesting::in_quote"
path = "tomlctl/src/gate/runner/mod.rs"
use = "whether text read next would be taken into an open quote"
changed = ""

[[provides]]
symbol = "Nesting::read"
path = "tomlctl/src/gate/runner/mod.rs"
use = "the quotes, brackets, comments, heredocs and substitutions of shell text"
changed = "a `<<` directly inside `(( ))` or `$(( ))` is no heredoc"

[[reuse]]
need = "the command a wrapped shell command runs"
found = "tomlctl/src/agents/audit.rs is_lead, COPY_WRAPPERS, RUNS_NEXT and the option lists of without_wrappers"
did = "extended"

[[reuse]]
need = "where a double-quoted shell string ends"
found = "tomlctl/src/gate/runner/mod.rs Nesting::read"
did = "extended"

[[tangential]]
kind = "defect"
area = "tomlctl/src/agents/audit.rs"
summary = "A `cd` in unquoted backquotes, in a pipeline or in the background still moves the directory of the commands after it: the guard allows ``x=`ls; cd docs`; cp -r . /tmp/x`` and `cd docs | cat; cp -r . /tmp/x`"
why = "The shell runs each of those in a subshell, so the copy is of the root and passes unseen"
proposal = "Scope `base` in read_script to backquotes and to each side of a pipe, as it is now scoped to brackets"

[[tangential]]
kind = "defect"
area = "tomlctl/src/agents/audit.rs"
summary = "A valued option at the end of a cluster is not read as one, so the guard allows `sudo -nu ci cp -r . /tmp/x`"
why = "`ci` is taken for the command, and the copy passes unseen"
proposal = "In command_at and skip_options, let a single-dash cluster take the next word when its first valued letter is its last"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 210"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- agents:: gate::runner:: plan::run_report"
result = "pass"
```

## What changed

- `tomlctl/src/gate/runner/mod.rs`: `Nesting::read` starts no heredoc at a shift in arithmetic. It also
  marks what each outermost double-quoted string holds, and `lex` runs its double-quote arm to that end.
  `parse_command`, `after_first_word` and the run report's segment split read through `lex`, so they
  gain the same.
- `tomlctl/src/agents/audit.rs`: `command_at` and the `LEADS` table serve `bash_searches`,
  `copies_tree`, `shell_script`, `from_name` and `without_wrappers`. `simple_commands` gives the
  brackets passed before each command, and `read_script` keeps a stack of directories by them.
  `without_heredoc_bodies` gathers each body before judging it, and looks for a shell once per logical
  command that opened a heredoc.
- `tomlctl/src/agents/guard.rs`: tests only, one per failure scenario and per lead word.
- `claude/skills/tomlctl/references/agents.md`: the words a copy may follow, `eval` as not read, the
  scope of a `cd`, and what becomes of a kept body.

## Worth knowing

- Security effect: the guard now refuses more. What was checked for a bypass is each scenario of the
  findings, run through `decide`. One form it now lets through by design: a real script fed to a shell
  by heredoc that ends inside an open quote is removed whole, though the shell may run its first lines
  before it meets the error.
- A search after `xargs` that names no root, such as `git ls-files | xargs rg foo`, is judged as a
  search of `.`, so it is refused where a barred location lies below. The paths come from stdin and
  cannot be known.
- The 305 unit tests selected by hand pass. The integration suite was not run; the gate runs it.
- The option names came from the installed tools' own `--help` output and bash's `help exec`; the
  `doas -u` entry comes from the finding.
