Status: done — .claude/gates.toml now has an entry whose files form compiles and runs xtask's tests

```toml run-note
files_touched = [".claude/gates.toml"]

[[provides]]
symbol = "[[gate]] for cargo nextest run --manifest-path xtask/Cargo.toml"
path = ".claude/gates.toml"
use = "a task check over an xtask Rust file or xtask/Cargo.toml compiles and runs xtask's tests"
changed = "new entry; the gate's rerun is stated in it and reads as the runner module built it before"

[[reuse]]
need = "a narrow rerun for a gate a config entry describes"
found = ".claude/gates.toml the dispatch-tests entry's rerun key"
did = "followed"

[[tangential]]
kind = "debt"
area = "tomlctl/src/gate/runner/mod.rs"
summary = "A [[gate]] entry for a cargo nextest command stops a narrowed accept check from being proved by that gate: recognise_at keeps no selection or manifest path for a configured command, so cargo's narrows gives no pattern"
why = "a narrowed xtask accept check is now run as its own command beside the xtask suite, which repeats tests; read from the code, not run"
proposal = "have recognise_at keep the selection and scope the runner module reads from a command an entry matches, when the entry's runner is the same"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 249"
result = "pass"

[[checks]]
command = "tomlctl plan emit gate-list --slug reuse-before-copy --milestone D"
result = "pass"
```

## What changed

- `.claude/gates.toml`: one `[[gate]]` entry added after `dispatch-tests`, with a two-line comment. No other entry changed. It was written by request Q20, item w1, ruled `granted`, from the staged copy at `.implement-runs/reuse-before-copy/task-249/gates.toml`.

The entry states `rerun`, because an entry without it (and without an `extra_args` holding `{args}`) has none. The stated form is the one the runner module built before. The gate list of milestone D, which reads the working tree, shows the xtask gate with tier `suite`, that rerun and `build_lock`. No report arguments are lost, since the cargo adapter writes no report.

The files form itself was not run: this milestone's task check reads the config as committed, so the new rule applies from the next milestone.
