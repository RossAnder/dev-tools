# tomlctl — `.claude/gates.toml` reference

A project's facts about its gate commands, stated once: which test runner a wrapped command drives,
the form of a format or lint gate that checks only named files, the form that applies the tool to
them, and the failure patterns that mean the machine, not the code, failed. The file is optional. A
project without it reads as an empty config, and no verb's output changes.

## The file

```toml
transient = ["rust-lld: failed to write output.*[Pp]ermission denied"]

[[gate]]
match = '^bun run --cwd web test\b'
runner = "vitest"
tier = "suite"
extra_args = "-- {args}"
timeout_s = 600
rerun = "bun run --cwd web test -- -t {ids}"
files = "bunx oxfmt --check {files}"
fix = "bunx oxfmt {files}"
paths = ["web/**/*.ts"]
build_lock = true
```

| Key | Required | Holds |
|---|---|---|
| `transient` | no | A top-level array of regexes. A failed command whose output matches one failed for a reason outside the code, such as a file lock, and is retried rather than counted. |
| `[[gate]]` | no | One entry per gate command the project describes. Entries are tried in file order. |
| `match` | yes | A regex over the whole command text. The first entry whose `match` finds a match describes the command; anchor it with `^` to claim a command by its start. |
| `runner` | no | The runner id whose output format the command prints. Left out for a command that runs no test, such as a formatter. |
| `tier` | no | `cheap` or `suite`: whether the gate runs the command among the quick commands first or as a suite. |
| `extra_args` | no | How further arguments reach a wrapped command, with `{args}` where they go. |
| `timeout_s` | no | The command's time budget in seconds, a positive integer. |
| `rerun` | no | The narrow rerun form, overriding the runner's default. |
| `files` | no | The form that checks named files only. Needs `paths`. |
| `fix` | no | The form that applies the tool to named files only. Needs `paths`. |
| `paths` | with `files` or `fix` | A non-empty array of globs over repo-relative paths that the `files` and `fix` forms apply to. `*` does not cross `/`, a leading `./` is ignored and case is folded. |
| `build_lock` | no | `true` or `false`: whether the forms need the build lock, for a wrapped command whose need the runner module cannot see from its text. |

### The `files` and `fix` forms

`{files}` stands for the named files, each single-quoted and space-joined; `{file}` for one file so
quoted, and a form holding `{file}` runs once per file. A file whose name holds `'` is never
substituted, and its check is reported unrun.

A `files` form with neither placeholder runs whole, once, when any of a task's files matches `paths`.
That is how a project declares its own narrow check for a kind of file, such as a test that every
command file parses, or a lint that cannot be narrowed to files, such as `cargo clippy`.

`fix` is for a tool whose changes cannot alter behaviour, a formatter first of all; a project that
gives a linter one vouches for it. A `fix` form must touch no file it was not given: where a tool
follows a file's children, as `rustfmt <file>` follows `mod` lines, write the form that does not, such
as one reading the file on stdin.

## What the loader enforces

- A missing file is an empty config.
- A top-level key other than `transient` and `gate`, or a `[[gate]]` key outside the table above, is
  refused.
- `match` must be present and non-blank, and it and each `transient` entry must compile as a regex.
- `tier` must be `cheap` or `suite`, `timeout_s` a positive integer and `build_lock` a boolean; every
  other string key, when present, must be non-blank.
- A `files` or `fix` form given without `paths` is refused, and `paths`, when present, must be a
  non-empty array of valid globs.
- A refusal names the entry as `gate[<index>]` with its `match`, or `transient[<index>]`, and the key.

## Working tree or HEAD

A milestone never sets the rules of its own gate. When a task of a milestone holds
`.claude/gates.toml` among its files or writes, `plan emit gate-list` and `plan task-check` for that
milestone read the file as committed at `HEAD`, an empty config when `HEAD` has none or there is no
commit yet, and print `gates_config = "head"`. Every other reader, and every other milestone, reads
the working tree. New rules apply from the next milestone, after its commit has shown the user the
diff.

## The readers

The runner module's recognition of a gate command, `plan emit gate-list`, `plan task-check`,
`plan check`, and the run-report and agents audits.
