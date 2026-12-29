# tomlctl — `.claude/gates.toml` reference

A project's facts about its gate commands, stated once: which test runner a wrapped command drives,
the form of a format or lint gate that checks only named files, the form that applies the tool to
them, and the failure patterns that mean the machine, not the code, failed. The file is optional. A
project without it reads as an empty config, whose only rule is the built-in network transients
under **Transients and retries**.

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
transient = ["socket hang up"]
retry = 1
rerun_max_s = 120
```

| Key | Required | Holds |
|---|---|---|
| `transient` | no | A top-level array of regexes. A failed command that parsed no failed test id and whose output matches one failed for a reason outside the code, such as a file lock, and is retried once rather than counted. |
| `transient_defaults` | no | `true` or `false`, default `true`: whether the built-in network patterns below are applied before `transient`. |
| `close` | no | `"covered"` or `"full"`, default `"covered"`. At `"covered"` a passing narrow fix round that covered every failure of the full run before it stands as the milestone's passed gate, unless the milestone is the flow's last; at `"full"` the closing full run is always owed. See **The closing run** under `plan run gate` in `plan-run.md`. |
| `[[gate]]` | no | One entry per gate command the project describes. Entries are tried in file order. |
| `match` | yes | A regex over the whole command text. The first entry whose `match` finds a match describes the command; anchor it with `^` to claim a command by its start. |
| `runner` | no | The runner id whose output format the command prints. Left out for a command that runs no test, such as a formatter. |
| `tier` | no | `cheap` or `suite`: whether the gate runs the command among the quick commands first or as a suite. |
| `extra_args` | no | How further arguments reach a wrapped command, with `{args}` where they go. |
| `timeout_s` | no | The command's time budget in seconds, a positive integer. |
| `rerun` | no | The narrow rerun form. Without it, an entry whose `runner` has a rerun form and whose `extra_args` holds `{args}` reruns as the command, a space, then `extra_args` with `{args}` filled by that runner's rerun arguments, such as `-- --exact {ids}` for nextest; any other entry has no rerun. |
| `files` | no | The form that checks named files only. Needs `paths`. |
| `fix` | no | The form that applies the tool to named files only. Needs `paths`. |
| `paths` | with `files` or `fix` | A non-empty array of globs over repo-relative paths that the `files` and `fix` forms apply to. `*` does not cross `/`, a leading `./` is ignored and case is folded. A path may be written as it is, so `web/[slug]/a.css` names that file; see [when a bracket needs an escape](owners.md#owners-add). |
| `build_lock` | no | `true` or `false`: whether the forms need the build lock, for a wrapped command whose need the runner module cannot see from its text. |
| `transient` (in `[[gate]]`) | no | Further transient regexes for this command alone, applied after the top-level ones. |
| `retry` | no | `0` or `1`. At `1` a failing run of the command is retried once, alone, whatever its log says, and a pass on the retry is recorded `flaky`. For a timing-sensitive command; it hides a real failure that passes on a second try, so give it to no other. |
| `rerun_max_s` | no | A positive integer, default `300`: the longest the narrow rerun may take, in seconds. See **The rerun budget**. |
| `runners` | no | For a wrapper command that runs several test runners, an array of `{ runner, report, match, format }` tables, in place of `runner`. See **Wrapper gates**. |
| `needs` | no | An array of gate commands, each written as the milestone's `gates` holds it, that build what this command runs. See **Build carry-over**. |

### Build carry-over

A command that runs what an earlier gate built, such as `dotnet test --no-build`, fails at once
when a narrow or base list runs it without that build. Such a command reports `needs_build`, and its
build gates are:

- for `dotnet test` with `--no-build` before any `--`, matched by no entry with `needs`: each of
  the milestone's gates that is a `dotnet build`, `dotnet msbuild` or `msbuild` and comes before it
  in `gates`, or every such gate when the command is not a gate itself, such as an accept check;
- for any other command: the milestone's gates its entry's `needs` names.

A `needs` command the milestone's `gates` does not hold is ignored. A narrow list puts each build
gate its entries need first, as an ordinary entry, in `gates` order; a base list puts them first
in tier `setup`, which writes no block, so its blocks still answer the round's failing commands one
for one. When a `setup` entry does not pass, `gate run-list` records every later entry `not_run`
with reason `tier`, which leaves its command unchecked at base.

### Wrapper gates

A command such as `bun run gates` that runs vitest, pytest and other runners in turn declares each
of them, instead of one `runner`:

```toml
[[gate]]
match = '^bun run gates$'
runners = [
  { runner = "vitest", report = "web/reports/vitest.json", match = 'vitest' },
  { runner = "bun", report = "reports/bun-*.xml", match = '^bun test\b', format = "junit" },
]
```

| Key | Required | Holds |
|---|---|---|
| `runner` | yes | The runner id, named once per entry, in letters, digits, `-` and `_`, since it names the runner's id files. |
| `report` | yes | The path or glob of the report the wrapper makes that runner write, relative to the directory the gate runs in. In a glob `*` does not cross `/` and `**` does. |
| `match` | yes | A regex over an accept check's command: the checks this runner's results can prove. |
| `format` | no | `junit`, `trx` or `vitest-json`; the runner's own report format when left out. |

A wrapper entry with no `tier` is a `suite`. After each run `gate run-list` reads every report the
run wrote. A report file modified before the run started counts as unwritten, and so does a glob
with any such file among its matches, so a wrapper writing a glob's files clears their directory
first. From each written report it writes that runner's ids to `<id>.<runner>.log.passed` and
`<id>.<runner>.log.ids`. It also writes their union to `<id>.log.passed` and `<id>.log.ids`, which
failed-id recording, narrow reruns and base attribution read as for any command. For a runner whose
report is unwritten, the union takes the ids the log gives. An accept check is proved only through
the runner that recognises it, whose `match` finds a match in the check and whose own id is the one
the check runs, and only from that runner's files. A .NET check of one project, where the runner's
whole run covers the solution in the directory the check starts in, the repo root or its `cd`, read
there whatever directory `tomlctl` runs from, is proved only by that project's assemblies, as it is
under a solution gate of its own. A check no runner of the wrapper claims, or
claims under another runner's id, is not proved by the wrapper. A runner whose report is unwritten,
or whose ids no report gives, such as `pytest` or a .NET runner, proves nothing, and its checks run
as commands.

### Transients and retries

A transient pattern judges only a failure whose runner parsed no failed test id: a test that fails
and prints text a pattern matches is a test failure, never retried whole. Unless
`transient_defaults = false`, these network failures are transient in every project, matched
case-insensitively:

- DNS: `could not resolve host`, `temporary failure in name resolution`, `name or service not known`,
  `no such host is known`, `EAI_AGAIN`, `getaddrinfo ENOTFOUND`
- connection: `ETIMEDOUT`, `ECONNRESET`, `ESOCKETTIMEDOUT`, `connection (timed out|reset by peer)`
- gateway: `502 Bad Gateway`, `503 Service Unavailable`, `504 Gateway Time-?out`
- NuGet: `NU1301`, matched as written

A command is retried at most once, by a transient or by `retry`; a transient retry that passes is
`pass`, a `retry` that passes is `flaky`. `plan emit gate-list --run-dir` and `plan task-check` carry
`transient_defaults`, each entry's `transient` and its `retry` into `list.toml`, where `gate
run-list` reads them under the same names, `transient_defaults` at the top and the other two on the
`[[command]]`.

### The rerun budget

A failed command whose failures name few enough tests gets one narrow rerun of them. When the
command writes a report, the durations it gives the failed cases (JUnit `time`, TRX `duration`,
vitest `duration`) are summed first. When that sum exceeds `rerun_max_s` the rerun is skipped, and
`result.json` records `rerun.skipped = "long"` with the sum, rounded up, as `rerun.estimate_s`.
Otherwise the rerun runs with a timeout of `min(timeout_s, rerun_max_s)`, and its time is
`rerun.duration_s`. Each `result.json` row's `total_s` counts every launch of its command: the run,
a retry, the rerun, a fix and the run after it. `plan emit gate-list --run-dir` and
`plan task-check` carry `rerun_max_s` into `list.toml` on the `[[command]]`, written only when the
entry sets it.

### The `files` and `fix` forms

`{files}` stands for the named files, each single-quoted and space-joined; `{file}` for one file so
quoted, and a form holding `{file}` runs once per file. A file whose name holds `'` has it
escaped, so its check runs on that file too.

A `files` form with neither placeholder runs whole, once, when any of a task's files matches `paths`.
That is how a project declares its own narrow check for a kind of file, such as a test that every
command file parses, or a lint that cannot be narrowed to files, such as `cargo clippy`.

`fix` is for a tool whose changes cannot alter behaviour, a formatter first of all; a project that
gives a linter one vouches for it. A `fix` form must touch no file it was not given: where a tool
follows a file's children, as `rustfmt <file>` follows `mod` lines, write the form that does not, such
as one reading the file on stdin.

## What the loader enforces

- A missing file is an empty config, with `transient_defaults` on.
- A top-level key other than `transient`, `transient_defaults`, `close` and `gate`, or a `[[gate]]`
  key outside the table above, is refused.
- `match` must be present and non-blank, and it and each `transient` entry, top-level or in a
  `[[gate]]`, must compile as a regex.
- `tier` must be `cheap` or `suite`, `timeout_s` and `rerun_max_s` positive integers, `retry` `0` or `1`, and
  `build_lock` and `transient_defaults` booleans; every other string key, when present, must be
  non-blank. `close` must be `covered` or `full`.
- A `files` or `fix` form given without `paths` is refused, and `paths`, when present, must be a
  non-empty array of valid globs.
- `runner` and `runners` are refused together. `runners` must be a non-empty array of tables, each
  with a non-blank `runner`, `report` and `match`, a `runner` id named once, a `match` that compiles,
  an optional `format` of `junit`, `trx` or `vitest-json`, and no other key.
- `needs`, when present, must be an array of non-blank strings.
- A refusal names the entry as `gate[<index>]` with its `match`, or `transient[<index>]`, and the key.

## Working tree or HEAD

A milestone never sets the rules of its own gate. When a task of a milestone holds
`.claude/gates.toml` among its `files`, or is granted it, as a path or a write, on a request in
`plan.toml`, `plan emit gate-list` and `plan task-check` for that milestone read the file as committed
at `HEAD`, and `plan emit gate-list` prints `gates_config = "head"`. When `HEAD` has no such file or
there is no commit yet, they read the working tree's file if git ignores it, as in a clone whose
tracking mode is `local`, since an ignored file is never committed; otherwise the config is empty.
Every other reader, and every other milestone, reads the working tree. New rules apply from the next
milestone, after its commit has shown the user the diff.

## The readers

The runner module's recognition of a gate command, `plan emit gate-list`, `plan task-check`,
`plan check`, and the run-report and agents audits.
