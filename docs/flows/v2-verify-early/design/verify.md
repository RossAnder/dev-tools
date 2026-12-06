# Verify early: shapes and rules

Every section is cited by the tasks that build or consume it. Where two tasks meet, the shape written
here is the contract; a task that needs a different shape posts a request, it does not improvise one.
Runner facts (flags, id formats, exit codes) come from `notes/runner-adapters.md` and its sources.

## Runner module

`tomlctl/src/gate/runner/`, slug-free, runs nothing. `mod.rs` holds the types and the dispatch over
adapters; one file per family holds the facts: `cargo.rs` (nextest, libtest), `js.rs` (vitest, jest, bun
test), `python.rs` (pytest), `dotnet.rs` (VSTest, Microsoft.Testing.Platform), `cheap.rs` (format, lint
and type-check tools), `rerun.rs` (templates), `report.rs` (report readers). The module is
`pub(crate)`, since the plan group calls it.

- `recognise(command, &GatesConfig) -> Option<Recognised>`. A `[[gate]]` entry of the project config
  whose `match` fits wins; otherwise the adapters look at the command's words after any `cd <dir> &&`
  prefix. `Recognised` carries: `runner` (an id such as `nextest`, or none for a cheap tool), `tier`
  (`cheap` for a command that runs no test, else `suite`), `scope` (the `cd` prefix, `--manifest-path`,
  `-p`, `--cwd`, path arguments), `selection` (how the run is narrowed, none for a whole run),
  `stops_early`, `run_all` (the arguments that make the run continue past a failure, such as
  `--no-fail-fast`, inserted before any ` -- `; none where stopping early comes from an argument the
  command itself carries that the run-everything argument would conflict with; a named nextest `--profile` is not one, since a
  profile's `fail-fast` defaults to true and `--no-fail-fast` overrides it, so a nextest run naming a profile has
  `stops_early` true and gets `--no-fail-fast`), `parallel_safe` (false when the command shares a build lock, as cargo's test
  runners, `cargo clippy` and `cargo check` do), and
  `report` (the arguments that make the runner list passed ids, and their format, when its console log
  does not).
- `narrows(check, gate) -> Option<Pattern>`: when `check` is a narrowed run of `gate` (same runner and
  scope, or `check` is `gate` followed by a space and more words), the pattern over test ids its
  selection means. Only the forms `notes/runner-adapters.md` documents are translated; any other form
  returns none and the caller keeps the command. A check that holds a shell operator outside quotes
  after a leading `cd <dir> &&` (`&&`, `||`, `;`, `|`, or a redirect other than `2>&1`) is never
  narrowed, since a proof would drop whatever the operator adds.
- `parse_log(bytes, runner) -> LogFacts {summary, failed, passed, flaky_markers, passed_any, paths}`:
  the port of the `extract.sh` heredoc in `claude/agents/verification.md`, plus passed ids, plus the
  repo-relative paths a failing log names. With no runner it tries every format, as the shell does.
- `read_report(path, format)` in `report.rs`, for JUnit, TRX and vitest JSON: each case's file, suite
  names, test name and outcome, as separate fields an adapter turns into its runner's id. The crate
  gains no XML dependency; a small reader handles the elements and attributes the two XML formats need
  and refuses a report it cannot follow.
- With no runner, `parse_log` also reads the Playwright and Go lines the shell extractor reads.
- `default_rerun(&Recognised) -> Option<String>`, and `fill_rerun` and `escape_regex` moved here from
  `tomlctl/src/plan/gate/list.rs`; `without_passes` moved here from `tomlctl/src/plan/gate/record.rs`
  and made runner-wide: it asks the command's adapter whether a line reports a passing test, through
  one method of the adapter trait. After the move each exists once.

Fixture logs and reports for every runner sit under `tomlctl/tests/fixtures/gate_runner/`; the summary,
failed-id and flaky lines `parse_log` yields for them equal what today's `extract.sh` prints.

## Project gates config

`.claude/gates.toml`, optional, loaded the way `tomlctl/src/generated.rs` loads its file, refused with
the offending key named. An absent file is an empty config.

```toml
transient = ["rust-lld: failed to write output.*[Pp]ermission denied"]

[[gate]]
match = '^bun run --cwd web test\b'   # regex over the whole command
runner = "vitest"                     # a runner id; left out for a command that runs no test
tier = "suite"                        # optional: cheap | suite
extra_args = "-- {args}"              # how further arguments reach a wrapped command
timeout_s = 600                       # optional
rerun = "..."                         # optional, overrides the runner's default
files = "bunx oxfmt --check {files}"  # optional: the form that checks named files only
fix = "bunx oxfmt {files}"            # optional: the form that applies the tool to named files only
paths = ["web/**/*.ts"]               # the files those forms apply to
build_lock = true                     # optional: a form whose need for the build lock cannot be seen
```

`{files}` is the named files, each single-quoted as `fill_rerun` quotes an id, space-joined, and `{file}` is one file so quoted; a template holding `{file}` runs once per file, and a file holding `'` is never substituted: its check is reported unrun. A `files` form with neither placeholder
runs once when any of the task's files matches `paths`, which is how a project declares its own narrow
check for a kind of file, such as a test that every command file parses. `fix` is for
a tool whose changes cannot alter behaviour, a formatter first of all; a project that gives a linter one
vouches for it. A `fix` form must touch no file it was not given: where a tool follows a file's
children, as `rustfmt <file>` follows `mod` lines, the project writes the form that does not, such as
one reading the file on stdin.

Readers: `gate::runner::recognise`, `plan emit gate-list`, `plan task-check`, `plan check`, the audits.

A milestone never sets the rules of its own gate. When a task of a milestone holds `.claude/gates.toml`
among its files or writes, `plan emit gate-list` and `plan task-check` for that milestone read the file
as committed at `HEAD`, an empty config when `HEAD` has none, and print `gates_config = "head"`; every
other reader, and every other milestone, reads the working tree. The new rules apply from the next
milestone, after its commit has shown the user the diff.

## Extract and rerun verbs

`tomlctl gate extract --log <L> [--runner <id>]` prints exactly the lines `extract.sh` prints today
(`SUMMARY`, `PASSED_ANY`, `FAILED_COUNT`, `FAILED_IDS`, `FLAKY_MARKERS`, the tail) and writes `<L>.ids`
and `<L>.passed`. `tomlctl gate rerun --template <t> --ids-file <f>` prints the filled command, or exits
1 when the ids cannot fill the template. They exist so the `verification` agent calls the module.

## Gate list

`plan emit gate-list` keeps every key it prints today and adds, each optional:

- per command: `tier` (`task`, `cheap` or `suite`), `rerun` (the stored template, else the runner's
  default), `report`, `timeout_s`, `build_lock`.
- `proofs: [{task, accept, gate, pattern}]`: one per gate-owned or `covered` accept check for which
  `narrows(check, gate)` returns a pattern against a suite gate of the milestone. Such a check is not a
  command. A check with no pattern keeps today's handling: a gate-owned one stays a command, a `covered`
  one stays skipped, trusted unproved as it is today, and `plan check` names it.
- commands ordered `task`, then `cheap`, then `suite`, stored order kept inside a tier.
- tier `task` entries: for each row of the milestone, each check of its task-check result (see Task
  check) that is missing, not `pass`, or whose `digest` no longer matches the row's files, with
  `source = "task:<id>:<check id>"`. An entry of kind `test` here runs a test the suite also runs; it
  is the backstop for a row with no fresh passed result, and exists for no other row.

`--run-dir <D>` also writes `<D>/list.toml` and one `<D>/<id>.sh` per command, the script being the
command with its report arguments applied and, for a recognised suite that stops early as written, its runner's run-everything argument added (for a command a `[[gate]]` entry matches, that argument and a default rerun reach the command only through the entry's `extra_args`, and neither is added when the entry has none), and `<D>/<id>.fix.sh` for an entry that carries a `fix`.
`<D>` must resolve inside the repository. `--timeout-s <n>` sets the default budget (900). The writer
is one function over a list of entries, which `plan task-check` reuses.

`--run-dir` combines with `--narrow <n>` and `--after-round <n>` and writes that list's commands. It
writes no held row: `--hold <command>`, repeatable, must equal a listed command byte for byte and moves
it into `held`, and `--held` with `--run-dir` writes the held rows as the directory's commands instead.
`--base`, given with `--narrow <n>` and `--run-dir`, writes the base rerun's list so that its blocks
answer the round's failing commands one for one, as `plan run gate --base` reads them: every failing
command of the round's latest run keeps its place in order; one the record marks `base = "skip"`, one
that timed out, a held one and a forward accept check is written as an entry with `skip = true`; and
the milestone's cleanup command, when it stores one, is appended as a last entry of tier `cleanup` with
`source = "base-cleanup"`.

```toml
keep_going = true
transient = ["..."]
[[command]]
id = "c1"
command = "cargo nextest run --no-fail-fast"
source = "gate"
runner = "nextest"         # optional; the adapter that reads this entry's ids
tier = "suite"
timeout_s = 900
rerun = "cargo nextest run -- --exact {ids}"
locks = []
build_lock = true
fix = "..."                # optional; written as <id>.fix.sh
skip = true                # optional; a base list's placeholder, never run
[command.report]
path = "c1.report"
format = "console"
```

## List runner

`tomlctl gate run-list --run-dir <D> [--shell <path>] [--cwd <dir>]` executes `<D>/<id>.sh` for each
`[[command]]` of `<D>/list.toml`, in order, through the launcher `gate run` uses, and nothing else. The
verb is a thin wrapper over `gate::run_list(dir, &RunListOpts) -> Result<RunListResult>`, which the
plan group calls; the options are `shell`, `cwd`, `lock_wait_s` and `budget_s`, each optional.
`--cwd <dir>` runs every script with `<dir>` as its working directory, which is how a base rerun runs
in the base tree.

- Tiers run in list order. Inside a tier every command runs. When a tier ends with a failure, every
  command of a later tier is `not_run` with reason `tier`. Entries of tier `cleanup` run last whatever
  happened before them, and their outcome changes no other command's.
- With `lock_wait_s` set, a command that has waited that long for the build lock is `not_run` with
  reason `lock`; with `budget_s` set, no command runs past that many seconds from the call's
  start: one not yet started is `not_run` with reason `budget`, and one still running is stopped,
  reaped and recorded the same way. A gate run sets neither.
- `build_lock = true` takes one repo-scoped lock for the command's duration; its timeout starts when
  the lock is held.
- A failed command is retried once when a `transient` pattern matches its log. A failed command with a
  `rerun` and 1 to 10 failed ids is rerun narrowly once, from `<id>.rerun.sh`, which the runner writes
  from the template and the ids and logs to `<id>.rerun.log`; a pass there makes the outcome `flaky`.
- An entry with `skip = true` runs nothing and is written to `blocks.txt` as `skip: <command>`; an
  entry of tier `cleanup` writes no block.
- A failed command that carries a `fix` runs its fix script `<id>.fix.sh` once and then the command
  again; a pass there makes the outcome `fixed`, with the files the fix changed in `paths`.
- A timed-out command is reaped with its locks before the next starts.
- It writes, per command, the files `gate run` writes plus `<id>.log.ids` and `<id>.log.passed`, taking ids from `parse_log` over the log and, for an entry with a `[command.report]`, from `read_report` over that report, mapped to ids by the adapter the entry's `runner` key names (list.toml carries `runner`); the script writes the report to an absolute path under `<D>`, so a `cd` prefix, a wrapper's `--cwd` or the runner's `--cwd` cannot move it; then
  `blocks.txt`, readable by `plan run gate --blocks` as it stands, and `result.json`.
- It prints one compact object: counts by outcome, `stopped_after_tier`, and for each command not
  passed its `id`, `source`, `outcome`, `summary`, at most 10 `failed_ids`, `paths` and a tail of at
  most 20 lines. It never prints a passing command's log.

Outcomes: `pass`, `fixed`, `fail`, `timeout`, `flaky`, `not_run`. `fixed` and `flaky` count as passes.

## Gate record

`plan run gate` evaluates each proof of the milestone's gate list against the `<id>.log.passed` and
`<id>.log.ids` of its covering gate in the run directory, as the list runner leaves them after its last attempt (an id that failed and then passed on the narrow rerun or the transient retry is in `<id>.log.passed` and not in `<id>.log.ids`): at least one passed id matches the pattern and
no failed id does, or the accept entry is recorded failed with the summary `no passed test matches
<pattern>`. A proof whose covering gate did not run is `not_run`. The round row gains `pre_gate = true`
when at least one command failed and every failed command has tier `task` or `cheap` (a round whose only failures are proofs is never `pre_gate`), and each failed command gains `base = "skip"` when
its failure names at least one repo path and every path it names, resolved against the command's recognised scope as `plan task-check` resolves it, exists in the working tree and is absent at `HEAD`; a failure that names no path keeps its base rerun.

## Task check

`tomlctl plan task-check --slug <s> --task <n>` builds the task's own list, runs it through the list
runner and records the result, in `.implement-v2-runs/<slug>/checks/task-<n>/`:

1. the `files` form of each gate of the task's milestone that has one, over the task's files its
   `paths` match (kind `format`, `lint` or `narrow`; the build lock when the entry sets `build_lock` or
   `recognise` gives the form's own command `parallel_safe = false`), carrying the gate's `fix` form over those same
   files when it has one, so a formatting slip is applied by the tool and never edited by hand;
2. each accept check the task owns as `worker` (kind `accept`);
3. each accept check of the task that the gate list would turn into a proof, in its stored narrow form,
   and each gate-owned accept check of the task it keeps as a command, in its stored form (kind `test`),
   with `build_lock` when its runner is unknown or not `parallel_safe`.

A failed check whose log names repo paths, each resolved against the check's recognised scope (its `cd` or `--cwd` directory, or the workspace root of its `--manifest-path`) before it is compared, none of them among the task's files, and shows no failed test
id is `noise`. The verb writes `result.json` and prints the same compact object the list runner prints,
with `noise` beside the other outcomes. It exits 0 when every check is `pass`, `fixed`, `flaky`,
`noise`, or `not_run` with reason `lock` or `budget`. Every entry of a task check's list carries tier `task`, so no check's failure leaves another `not_run`. A `fix` form is given only files the task holds.

The call runs the list with `lock_wait_s = 240` and `budget_s = 570`, changed by `--lock-wait-s` and
`--budget-s`, so it returns inside a 600 second tool timeout; a check left `not_run` for either reason
is picked up by the tier before the gate. The gates config comes from the function the gate list uses,
so a task of a milestone that holds `.claude/gates.toml` is checked against the committed file.
`digest` is `files_digest(root, files)`, taken after the list has run, over the files as any `fix` form left them: a sha256 over, for each file in sorted order, its
repo-relative path, a NUL, its bytes and a NUL, where a directory entry stands for every file under it
that git does not ignore and a missing file contributes its path alone. The pending tier of the gate
list calls the same function.

```json
{"task": 7, "digest": "<sha256 over the task's files>", "checks": [
  {"id": "c1", "kind": "format", "accept": null, "command": "...", "outcome": "pass",
   "summary": "", "failed_ids": [], "paths": [], "tail": ""}]}
```

`--list` prints the checks the call would run and runs none. `plan run notes` takes an attempt's check
outcomes from this file when it exists, and from the note otherwise: `pass`, `fixed` and `flaky` read
as pass, `fail` and `timeout` as fail, `noise` and `not_run` as not-run. The worker view ends its checks with the line naming this command.

## Base tree

`gate base add` gains `--overlay <dir>` (repeatable): the files under `<dir>` that git ignores in the
main tree, listed by `git ls-files --others --ignored --exclude-standard --directory -- <dir>`; a wholly
ignored directory is linked, a file is copied; a file that is untracked and not ignored is never taken.
Every `--link`, `--copy` and `--overlay` is checked against the revision before the worktree is created:
a link whose path the revision holds is refused naming `--overlay`, an overlay whose path it lacks is
refused naming `--link`. `--dry-run` runs only that check and prints `{linked, overlaid, copied,
missing, refused}`. With no `--at`, the tree goes under the user cache directory
(`$XDG_CACHE_HOME` or `~/.cache`, `%LOCALAPPDATA%` on Windows) at `tomlctl/base/<h>/<name>`, where `<h>`
is the first 16 hex digits of the sha256 of the main root's canonical path and `<name>` is `--name`
(default `base`), and the printed object names it; `gate base remove` with no `--at` resolves the same
path. A tree that already exists at the default path is reused: its tracked
changes are discarded, its untracked files that git does not ignore are removed, it is moved to the
revision detached, and its links, copies and overlays are refreshed, while what git ignores, build
output above all, stays, so a later base rerun builds incrementally; `--fresh` removes and recreates
it. One implement run uses a repository's default tree at a time. A milestone stores `base_overlays` and one `base_cleanup` command, set by
`--base-overlay` and `--base-cleanup` on `plan milestone add|update`, a store holding either being
stamped with a new schema version so an older binary refuses it and never drops the keys; `--base-link` refuses a path
`git ls-files` shows tracked files under; `plan emit gate-list` prints both under `base`.

## Protected writes

`unwritable` in `tomlctl/src/plan/holders.rs` lets a `writes` item target a declared project config
though a `.sha256` sidecar sits beside it: `.claude/ui-capture.toml`, `.claude/generated.toml` and
`.claude/gates.toml`, and no other file. Every other target with a sidecar stays refused. The step that
copies a granted item refreshes that target's sidecar.

## View binding

In the worker view a decision bound to task X reaches row R through a shared file only when X is the
latest row before R that holds that file, by milestone order and then id. A decision today's rule would
print and this one does not is listed under `## Decisions reaching this task through earlier work`, one
line each: its id, class, and the task and file it came through. Binds by the row's own id and by path
are unchanged. Measured on the private project's plan in `notes/view-binding.md`: 2,628 printed decisions become
1,097, and gate-fix rows keep theirs. A test holds the size: on a fixture plan with a hub file, a late
row's view is under half the bytes it has when every fan-out decision is printed in full.

## Plan checks

Warnings, each a string literal on its `class:` field with its row in the check classes table:
`plan/gate-stops-early` (a suite gate whose runner stops at the first failure as written),
`plan/gate-unrecognised` (a gate the runner module does not recognise and no `[[gate]]` entry names),
`plan/proof-unreadable` (a `covered` accept check, not its gate's own command, that `narrows` cannot
translate against its suite gate, and so stays unproved), `plan/base-link-tracked` (a stored
`base_links` path with tracked files under it). `plan gate` prints
the command count and proof count of each milestone's gate list.

## Audit

`narrow_test` in `tomlctl/src/plan/run_report.rs` and the default patterns of
`tomlctl/src/agents/audit.rs` ask the runner module whether a command is a narrowed test run, on every
stack, and a `tomlctl plan task-check` call is never a breach. `agents audit` reports a command once,
however many transcript copies hold it.

## Replay fixture

`tomlctl/tests/fixtures/gate_replay/`: an invented task store with the shapes of a milestone that has
seven milestone gates (format, lint, a whole nextest run, doc tests, three wrapped web commands) and
about fifty narrow nextest accept checks in the filter forms the private project's plan used (`-E 'binary(x) &
test(y)'`, `-p <crate> -E 'test(y)'`, `-E 'package(p) & test(y)'`, an `|` of two `test()`), plus a web
milestone whose accept checks extend a wrapped `bun run --cwd web test` gate with a file and with
`-t '<name>' 2>&1 | grep -Eq ...`, with and without a `[[gate]]` entry for the wrapped command: with one, the check that adds a file becomes
a proof and the check that ends in a pipe stays a command. The nextest gate is stored in its fail-fast
form, and its script carries the run-everything argument. Every row of the fifty-check milestone carries a passed `plan task-check` result whose digest matches its files, so its task tier is empty; one further case drops a row's result and shows that row's checks in tier `task`. No name
or text from the private project is used. A last case runs the base rerun end to end on the fixture's temporary repository: an existing test the milestone broke and an environmental failure that also fails at `HEAD`, `gate base add`, `plan emit gate-list --narrow <n> --base --run-dir` and `gate run-list --cwd <tree>`, showing the first passes in the base tree and the second fails there, one base run each.

## Harness text

What each file says once milestone C lands, stated once in the file that owns it:

- **Workers** (`plan-worker-procedure` block in both worker agents): after the last edit run
  `tomlctl plan task-check`; it applies formatting to your files itself, so never edit formatting by
  hand; fix every other failure in your own files and run it again; a `noise` outcome is recorded in
  the note and left; never run by hand a format check, a lint or a test the call runs, the narrow check a project names
  for a kind of file included, since the project declares it in `.claude/gates.toml` and the call runs
  it; a test you wrote or changed that none of your accept checks selects is still yours to run,
  narrowly, and to list in the note; never run a formatter in write mode over a file you do not hold; return `done` only when the call exits 0,
  else `failed` with its output; the call is made with a 600 second tool timeout, and a check it
  reports not run for the lock or the budget is noted and left; a view whose output was cut is read
  whole from the file the harness saved it to, before any edit. The fix-row reproducer rule goes, since the call
  covers it; the compile check goes only where a `files` form of the milestone's gates builds and lints
  the files the task touched, and stays otherwise.
- **Gate procedure** (`implement-v2-engine` `gate.md`, `gate-fix.md`): the orchestrator writes the run
  directory with `plan emit gate-list --run-dir`, launches `tomlctl gate run-list` in the background,
  and records with `plan run gate`; it dispatches no agent for a v2 gate and reads only the compact
  result. A round marked `pre_gate` mints its fix rows and is not counted against the two-round cap; a
  third `pre_gate` round in one milestone is counted. A command marked `base = "skip"` gets no base
  rerun. A base rerun is four calls: `gate base add` with no `--at`, which creates the repository's
  one base tree or moves it to the revision with the milestone's links, copies and overlays;
  `plan emit gate-list --narrow <n> --base --run-dir <D>`; `gate run-list --run-dir <D> --cwd <tree>`
  in the background; and `plan run gate --base --blocks <D>/blocks.txt`. The tree stays for the next rerun and `finish.md` removes it, with `gate base remove` and no `--at`, when the flow's last
  milestone is committed. A command that must wait is named with `--hold` and run later from a second
  directory written with `--held`.
- **Planner** (`plan-v2-engine` `write-and-prove.md`, `prove.md`, `approve.md`): a test accept check is
  written as the narrow command and nothing more, since the gate list derives its proof; a test check
  the plan check reports as unreadable gets a `.claude/gates.toml` entry or is left gate-owned, and
  `covered` is kept for a check whose command is a milestone gate itself; a suite gate
  is written in its run-everything form, though the gate adds the argument for a runner it recognises; the CI parity step proposes `.claude/gates.toml` entries for a
  wrapped command and for a format or lint gate with no per-file form, with the `fix` form of each
  formatter; Prove dry-runs each milestone's
  base declaration and the approval screen shows each gate list's size.
- **Review checks** (`review-v2-lenses` `falsifiability`, `two-control-probe`): a fix for a check that
  can pass with no test run is a narrower selection, never a pipe into `grep`.
- **`verification` agent**: its Step 0 calls `tomlctl gate extract` and `tomlctl gate rerun`; VSTest
  gains its rerun form; its output is unchanged.
