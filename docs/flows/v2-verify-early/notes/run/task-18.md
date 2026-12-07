Status: done — the replay criterion is proved on an invented fixture by nine gate_replay tests, all passing

```toml run-note
files_touched = [
  "tomlctl/tests/gate_replay.rs",
  "tomlctl/tests/it.rs",
  "tomlctl/tests/fixtures/gate_replay/tasks.toml",
  "tomlctl/tests/fixtures/gate_replay/gates.toml",
  "tomlctl/tests/fixtures/gate_replay/gates-web-test.toml",
  "tomlctl/tests/fixtures/gate_replay/bin/cargo",
  "tomlctl/tests/fixtures/gate_replay/tools/fmt.sh",
  "tomlctl/tests/fixtures/gate_replay/tools/lint.sh",
  "tomlctl/tests/fixtures/gate_replay/tools/smoke.sh",
]

[[deviations]]
what = "Ran the module's narrow nextest filter (test(/^gate_replay::/)) myself, although both accept entries are marked Run by: gate"
why = "The task detail requires that run and the rustfmt check before returning; it is the same filter the two accept entries split, it builds only the test binary, and the compile was clean of sibling noise"
means = "Checks: never run an accept check marked Run by: gate"

[[deviations]]
what = "The replayed gate rounds (suite, base-skip and base-rerun cases) run on a third fixture milestone R, gated by cargo nextest run and sh tools/smoke.sh, rather than on the fifty-check milestone B"
why = "Recording a round needs every owed command in the blocks; B's seven gates include cargo fmt, clippy and bun commands no shell stand-in should fake, while R holds exactly one suite in its fail-fast form and one environmental command"
means = "design/verify.md#replay-fixture"

[[deviations]]
what = "cargo is a shell stand-in placed first on PATH (fixtures/gate_replay/bin/cargo) reading ./cases.txt; the wrapped web gate entry uses extra_args = \"{args}\" and the file-adding check passes the file without a --"
why = "No real crate can build in a temporary repository; and js.rs parse_args marks a -- untranslatable, so a check of the form `bun run --cwd web test -- <file>` would never become a proof"
means = "design/verify.md#replay-fixture"

[[deviations]]
what = "The base-rerun case calls gate base add and gate base remove with --at under a temporary directory, not the default tree under the user cache"
why = "A test must not create or reuse a tree in the user's cache directory; --at exercises the same add path"
means = "design/verify.md#replay-fixture"

[[tangential]]
kind = "debt"
area = "tomlctl/src/io.rs"
summary = "cargo clippy reports clippy::needless_bool-style warning `this if guard returns a bool literal and is followed by another` at the matches!(err.kind(), PermissionDenied | Interrupted) guard"
why = "The crate-wide clippy gate with -D warnings would fail on it; io.rs is not in this flow's working-tree changes, so it predates this milestone or comes from a newer toolchain lint"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-tests=fail -E 'test(/^gate_replay::/)'"
result = "pass"

[[checks]]
command = "rustfmt --edition 2024 --check tomlctl/tests/gate_replay.rs"
result = "pass"

[[checks]]
command = "cargo clippy --manifest-path tomlctl/Cargo.toml --test it"
result = "pass"
```

## What changed

- `tomlctl/tests/fixtures/gate_replay/tasks.toml`: an invented task store (a ledger workspace and a web cart; no name, path or text from the private project). Milestone B has seven gates (cargo fmt, cargo clippy, `cargo nextest run` in its fail-fast form, `cargo test --doc`, three wrapped `bun run --cwd web` commands) and ten rows with fifty narrow nextest checks rotating through `-E 'binary(x) & test(y)'`, `-p <crate> -E 'test(y)'`, `-E 'package(p) & test(y)'` and an `|` of two `test(=…)`, every third one `covered`. Milestone W's row extends `bun run --cwd web test` with a file and with `-t '<name>' 2>&1 | grep -Eq …`. Milestone R carries the replayed rounds.
- `gates.toml` / `gates-web-test.toml`: the files and fix forms of the format and lint gates (shell tools), the web lint and type check as cheap, and the vitest entry for the wrapped test command that the web case appends.
- `bin/cargo`, `tools/fmt.sh`, `tools/lint.sh`, `tools/smoke.sh`: the shell tools. The cargo stand-in stops at the first failure unless given `--no-fail-fast`, honours `--exact`, and logs each call to `$REPLAY_CALLS`.
- `tomlctl/tests/gate_replay.rs` (new module, `mod gate_replay;` in `tests/it.rs`):
  - `gate_list_the_fifty_check_milestone_…`: with a fresh passed task-check result per row, the list is exactly the seven gates, cheap before suite, with 50 proofs, one per check, every one against the nextest gate, and nothing skipped.
  - `gate_list_a_row_without_a_task_check_result_…`: without row 4's result, its seven checks (format, lint, five tests) lead the list in tier `task`, ahead of the same seven gates.
  - `gate_list_wrapped_web_checks_…`: with no `[[gate]]` entry both web checks stay commands; with one, the file check becomes a proof and the piped check stays a command.
  - `early_…` (three cases): `plan task-check` fixes a format slip in a new file and exits 0, fails on a lint failure naming the file, and fails on the task's own failing test with its id.
  - `suite_…`: the fail-fast gate's script is `cargo nextest run --no-fail-fast` while list.toml keeps the stored command, and one run shows all three failing ids.
  - `base_skip_…`: a failure naming only a file absent at HEAD is recorded `base = "skip"` and written as a skip entry of the base list; a failure naming a modified file is not.
  - `base_rerun_…`: `gate base add --at`, `plan emit gate-list --narrow 0 --base --run-dir`, `gate run-list --cwd <tree>` and `plan run gate --base`: the broken test passes in the base tree (not a base failure), the environmental failure fails there (a base failure), each run once in the base tree.

The private project's checkout was not identified beside this repository from anything the flow records, so the optional replay of `plan emit gate-list` against its reviewed flow was not run; nothing from it is in this note or the fixture.
