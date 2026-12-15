Status: done — one heredoc reader in agents/audit.rs serves both audits and knows a shell wherever the opening line names it

```toml run-note
files_touched = [
  "tomlctl/src/agents/audit.rs",
  "tomlctl/src/plan/run_report.rs",
  "tomlctl/tests/agents_audit.rs",
  "tomlctl/tests/plan_run_records.rs",
  "claude/skills/tomlctl/references/agents.md",
  "claude/skills/tomlctl/references/plan-run.md",
]

[[deviations]]
what = "A shell is recognised by any word of the opening line except a redirection's target, not by skipping a list of keywords, brackets, exec and sudo options"
why = "A skip list misses launchers it does not name (docker exec, ssh, nohup, xargs) and needs every sudo option that takes a value; the task says to keep the body when it is unclear"
means = ""

[[tangential]]
kind = "defect"
area = "tomlctl/src/agents/audit.rs"
summary = "the heredoc reader looks for a shell only on the physical line that holds the heredoc opener"
why = "a shell on an earlier line, as in `bash -s \\` continued by `<<EOF`, or a multi-line group closed by `} <<EOF`, is read as file content, so a build in it goes unreported"
proposal = "join backslash-continued lines before looking for the shell, and keep the body when the opener's line starts with a closing `}`, `)`, `done` or `fi`"

[[checks]]
command = "tomlctl plan task-check --slug flow-steering --task 74"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --lib -E 'test(/^agents::audit::tests::/) | test(/^plan::run_report::tests::/)'"
result = "pass"
```

## What changed

- `tomlctl/src/agents/audit.rs`: now holds `without_heredoc_bodies`, the delimiter reader and the shell list, moved from the run report. `names_shell` replaces `feeds_shell`. `matching` lost its `read` argument: with no patterns it drops file-content bodies, with given patterns it matches the whole command, so the two callers cannot differ.
- `tomlctl/src/plan/run_report.rs`: uses that reader. An entry's ref is still taken over the whole command.
- `tomlctl/tests/agents_audit.rs`, `tomlctl/tests/plan_run_records.rs`: the two accept tests. A unit test in `audit.rs` covers which lines name a shell.
- `agents.md` says what is left out, when a body is kept, and that `--pattern` turns it off. `plan-run.md` no longer says the two audits differ.

## Trade-off of the any-word rule

The alternative was to step over known prefixes and test the next word. It gives fewer false leads but hides a build behind any launcher not listed. With the rule chosen, a line that only mentions a shell, such as `rg bash a.md; cat > n.md <<EOF`, keeps its body and may print a false lead. A file merely written to a path named `bash`, and a delimiter named `bash`, do not count.

With the default patterns, `--gate` commands are also looked for only in what is left, as the run report already did, and the printed `command` is the command without the dropped body.
