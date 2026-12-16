Status: done — agents audit gains --read-path rows and default tree-copy / outside-target-dir checks

```toml run-note
files_touched = [
  "tomlctl/src/agents/audit.rs",
  "tomlctl/src/cli/types/cmd.rs",
  "tomlctl/src/cli/dispatch.rs",
  "tomlctl/src/agents/dispatch.rs",
  "claude/skills/tomlctl/references/agents.md",
]

[[deviations]]
what = "Grep's `glob` argument is matched by --read-path too, beside file_path, path and pattern"
why = "Grep narrows its files by `glob`, so a barred file named there is a read of it; leaving it out would let a Grep reach a plant unreported. Alternative was the literal three keys only."
means = "detail: --read-path matches the file_path, path or pattern argument of Read, Grep and Glob"

[[deviations]]
what = "The tree-copy and outside-target-dir checks run only in `agents audit` (audit::rows), not in audit::matching, which plan run_report's audit entries call"
why = "run_report.rs (not this task's file) judges each matching row through its own Allowed::breach, which knows only the regex defaults and gates; a cp row arriving there would be printed as allowed, changing what its report says. Keeping matching unchanged keeps every existing run-report verdict, per the constraint."
means = "detail: a check in code run when no --pattern is given, beside worker_run"

[[deviations]]
what = "Each `cd <dir>` simple command moves the base relative paths resolve against; a --target-dir value naming a variable other than PWD is reported as unknowable; any rsync counts, recursive or not"
why = "`cd tomlctl && cp -r . /tmp/x` copies a crate, and `$TMPDIR/t` is almost always outside the repo; rsync is named in the detail without a flag. Each is easy to unwind and changes no existing row."
means = "detail: value joined to the repo root"

[[tangential]]
kind = "debt"
area = "tomlctl/src/plan/run_report.rs"
summary = "plan run report's audit entries use audit::matching, so they show neither the new tree-copy / outside-target-dir rows nor --read-path reads"
why = "the run report is the record a drain reads; a worker's tree copy is visible only through `agents audit` by hand"
proposal = "call audit::tree_copy on each Bash command in audit_entries and judge a hit as a breach in Allowed::breach"

[[checks]]
command = "tomlctl plan task-check --slug trustworthy-flow-runs --task 30"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --lib -E 'test(/agents::audit::/) | test(/run_report/)'"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^agents_audit::/)'"
result = "pass"
```

## What changed

- `tomlctl/src/agents/audit.rs`: `rows` takes `read_paths` and delegates to `audit(dir, root, …)`,
  which walks each transcript's tool uses in order. Bash commands keep their `{agent, command}`
  rows exactly as `matching` makes them; with no `--pattern`, a command no regex reports is then
  checked by `tree_copy` (recursive `cp`/`rsync` of the root, a `Cargo.toml` directory or a `src`
  directory, sources under `tests/fixtures` dropped; `--target-dir`/`CARGO_TARGET_DIR=` values
  normalised lexically and reported outside the root). `--read-path` regexes add `{agent, tool, path}`
  rows for Read/Grep/Glob arguments and for each matching word of a Bash command (heredoc file
  bodies left out). A small shell splitter (`simple_commands`) gives words with byte spans.
  `bash_commands` is now a filter over a general `tool_uses`, keeping its (id, command) dedupe.
  `matching` (used by run_report) is unchanged in behaviour. Root comparison folds case and the
  `\\?\` marker on Windows, since `repo_or_cwd_root` canonicalises. Tests
  `a_barred_read_is_reported` and `a_tree_copy_is_reported` added.
- `tomlctl/src/cli/types/cmd.rs`: `--read-path <REGEX>` (repeatable) on `agents audit`; `--pattern`
  help names the new defaults.
- `tomlctl/src/cli/dispatch.rs`, `tomlctl/src/agents/dispatch.rs`: thread `read_path` through.
- `claude/skills/tomlctl/references/agents.md`: the flag row, its row shape, and the two code-checked
  defaults documented in the `agents audit` section.

The existing uncommitted diffs in audit.rs and agents.md (heredoc logical-line reading, runner
names_tests move, transcript-path wording) were earlier tasks' work and were left as found.
