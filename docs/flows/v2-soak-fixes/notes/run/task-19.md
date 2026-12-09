Status: done — transients judge only failures with no parsed test ids, network patterns are on by default, and a per-gate `retry = 1` retries once and records a pass flaky

```toml run-note
files_touched = ["tomlctl/src/gate/run_list.rs", "tomlctl/src/gate/run_dir.rs", "tomlctl/src/gates_config.rs", "tomlctl/src/plan/gate/run_dir.rs", "tomlctl/tests/gate_run_list.rs", "claude/skills/tomlctl/references/gates-config.md"]

[[deviations]]
what = "The network defaults are prepended by gate run-list when it compiles list.toml's patterns, carried as a list.toml `transient_defaults` flag, rather than prepended into GatesConfig.transient_patterns when the gates config is read"
why = "A hand-written list.toml (and the gate_run_list accept tests) gets the defaults too, so 'on by default' holds for every list; and plan/emit.rs and plan/task_check.rs, which pass config.transient_patterns straight to run_dir::write and are outside this task, need no edit because plan/gate/run_dir::write reads the flag from the config it already takes. Prepending in the config would have tied the defaults to the emit path and changed GatesConfig's 'as written' field"
means = "prepend the built-in network patterns unless transient_defaults = false"

[[deviations]]
what = "`retry` accepts 0 or 1 only, in both .claude/gates.toml and list.toml; a retry by the key is not taken when a transient pattern already matched, so one command is retried at most once and a transient retry's pass stays `pass`"
why = "The spec names retry = 1 and a single retry; the two retry routes would otherwise double-run a command"
means = ""

[[tangential]]
kind = "annoyance"
area = "tomlctl/src/gate/run_list.rs"
summary = "blocks.txt prints 'retried: transient' for a retry made by the `retry` key too, since CommandResult.retried is a bool"
why = "A reader of blocks.txt cannot tell a network retry from a timing retry; the outcome (pass vs flaky) is the only distinction. Fixing it means a retry reason in result.json and the blocks parser in plan/gate/blocks.rs"

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 19"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^gates_config::tests::/) | test(/^gate::run_dir::tests::/) | test(/^plan::gate::run_dir::tests::/) | test(/^gate_run_list::transient_a_/)'"
result = "pass"
```

## What changed

- `tomlctl/src/gate/run_dir.rs`: `NETWORK_TRANSIENT` holds the built-in DNS, connection, gateway and NuGet patterns (case-insensitive except `NU1301`). `List` gains `transient_defaults` (default true, written to list.toml only when false) and `transient_regexes` prepends the defaults when it is on. `ListEntry` gains `transient` (per-command patterns, validated on read) and `retry` (0 or 1), both round-tripped through `list.toml`. Unit tests cover the round trip, the refusals and the defaults.
- `tomlctl/src/gate/run_list.rs`: a failing attempt is retried as transient only when it parsed no failed test ids and its log matches a list or entry pattern; otherwise, with `retry = 1`, it is retried once whatever its log says, and a pass on that retry is `flaky`. The first log is kept as `<id>.first.log` either way.
- `tomlctl/src/gates_config.rs`: new top-level `transient_defaults` (bool, default true; `GatesConfig::default()` now carries it on) and `[[gate]]` keys `transient` (regex array) and `retry` (0 or 1), with refusals and tests.
- `tomlctl/src/plan/gate/run_dir.rs`: `write` carries `transient_defaults` from the config and each matched gate entry's `transient` and `retry` into `list.toml`, so `plan emit gate-list --run-dir` and `plan task-check` both pass them on.
- `tomlctl/tests/gate_run_list.rs`: `transient_scoped_*` (a libtest failure whose text matches a pattern is not retried; an entry pattern retries that command), `network_default_*` (a DNS failure retried with no pattern; not retried with `transient_defaults = false`), `retry_once_*` (retry = 1 passes as `flaky`, a sibling without it fails).
- `claude/skills/tomlctl/references/gates-config.md`: the new keys, the scoping rule, the default pattern list and how they reach `list.toml`.

The task check ran the formatter fix on three files, clippy, the dispatch tests and the accept check, all passing.
