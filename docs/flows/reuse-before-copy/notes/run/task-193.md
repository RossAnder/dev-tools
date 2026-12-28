Status: done — no accept check licenses an index change, a kill by name or a `scripts/` import any more, `line_goes_on` alone joins the lines of a heredoc's command, and the pages say so

```toml run-note
files_touched = ["tomlctl/src/agents/audit.rs", "tomlctl/src/plan/run_report.rs", "tomlctl/README.md", "claude/skills/tomlctl/references/agents.md", "claude/skills/tomlctl/references/plan-run.md", "claude/skills/implement-engine/references/drain.md"]

[[deviations]]
what = "each entry of `DEFAULT_PATTERNS` now carries whether an accept check may license it, and the report reads the compiled lists from audit.rs"
why = "a mark on the entry keeps one list; picking entries by position would break when the list is reordered, and by text would write them out twice"
means = "none suggested"

[[deviations]]
what = "`shell_script` reads PowerShell's `-Command`, cut short or in any case, with every word after it as the script"
why = "`Stop-Process -Name` reaches a Bash call through `powershell -Command`, which the reader took for no script, so an accept check would still have licensed it"
means = "none suggested"

[[provides]]
symbol = "agents::audit::runs_unlicensed"
path = "tomlctl/src/agents/audit.rs"
use = "whether a command runs an index change, a kill by name or a `scripts/` import, which no accept check licenses"
changed = ""

[[provides]]
symbol = "agents::audit::DEFAULT_REGEXES"
path = "tomlctl/src/agents/audit.rs"
use = "the audit's default patterns, compiled"
changed = "now visible to the crate; `DEFAULT_PATTERNS` is private and each entry has its licence"

[[provides]]
symbol = "agents::audit::commands_run"
path = "tomlctl/src/agents/audit.rs"
use = "every simple command a Bash command runs, scripts included"
changed = "each command knows which one is piped into it, and a PowerShell `-Command` script is read, so the guard and the audit also see a tree copy or a barred read inside one"

[[provides]]
symbol = "agents::audit::without_heredoc_bodies"
path = "tomlctl/src/agents/audit.rs"
use = "a command less the heredoc bodies that are file content"
changed = "a shell on a line ending in an escaped backslash, or in a comment ending in one, no longer keeps a body below it; one named inside a quote that runs over several lines keeps the body of a heredoc opened on the line that closes the quote"

[[provides]]
symbol = "plan run report --include audit"
path = "tomlctl/src/plan/run_report.rs"
use = "judge each audited command allowed or a breach"
changed = "an index change, a kill by name or a `scripts/` import is a breach even when an accept check or worker check holds it"

[[reuse]]
need = "whether a line goes on with the next"
found = "tomlctl/src/gate/runner/mod.rs Nesting::line_goes_on"
did = "called"

[[reuse]]
need = "the commands a segment runs, scripts and substitutions included"
found = "tomlctl/src/agents/audit.rs commands_run"
did = "extended"

[[reuse]]
need = "the default patterns, compiled"
found = "tomlctl/src/agents/audit.rs DEFAULT_REGEXES"
did = "called"

[[reuse]]
need = "the list of the audit's defaults, for the README"
found = "claude/skills/tomlctl/references/agents.md the --pattern row"
did = "called"

[[tangential]]
kind = "defect"
area = "tomlctl/src/agents/audit.rs"
summary = "`is_lead` does not know the shell keywords or `xargs`, so `tree_copy` and `bash_searches` miss a copy or search after `then`, `do` or `{`, as in `{ cp -r . /tmp/x; }`"
why = "the guard lets such a tree copy through and the audit does not report it"
proposal = "let `is_lead` take the words of `RUNS_NEXT`, which `runs_unlicensed` already skips, and drop that list"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 193"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-fail-fast -E 'test(/^(agents|gate::runner|plan::run_report)::/) | test(/^agents_(audit|guard)::/) | test(report_include_audit)'"
result = "pass"
```

## What changed

**`tomlctl/src/agents/audit.rs`**: `runs_unlicensed` matches the marked patterns against each simple command from its name on, with blanks and separators inside a quoted word masked. A `git grep` for the text `git commit` runs none and stays allowed when a check holds it. `Get-Process … | Stop-Process` is judged over its pipe. `without_heredoc_bodies` has no backslash test of its own.

**`tomlctl/src/plan/run_report.rs`**: `Allowed::breach` asks `runs_unlicensed` before any licence. A command that matches a pattern only in quoted text and that no check holds is still a breach, as before.

**Pages**: plan-run.md states the new breach rule, and says for every kind of acceptance that a command may be named either way. The `done` row in drain.md points to questions.md, "At the drain". The README's two lines point to agents.md. agents.md needed three words, since an open quote now joins lines too. record.rs, questions.md and the runner needed no edit from this task; the uncommitted changes in the last two are earlier tasks'.

## Joining an open quote

No existing test changed or failed when `line_goes_on` took over. The new reading keeps a body in one more case: a quote over several lines that mentions a shell, closed on the line that opens the heredoc. That catches `ssh host 'bash -s` closed on the next line, and it can cost a false lead, or a guard denial when the kept body holds a tree copy, when the quote only mentions a shell.

## What a present user will see

- A plan whose accept check stages, commits, stashes or kills by name now gets a breach in its report. That includes forms that only read, such as `git stash list` or `git add --dry-run`, since the pattern list does not tell them apart.
- The guard change only adds denials, for PowerShell scripts given with `-Command`. The one denial it drops is the false lead the outcome names. I judged this by reading and by the tests, not by comparing generated commands.

## Limits

The command must stand where the reader can tell it runs. After a wrapper option with a word for its value (`sudo -u x git add`), in `find -exec`, or in `cmd /c`, an accept check that holds the same command still licenses it; without such a check it is a breach as before.
