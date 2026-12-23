Status: done — `tomlctl capture check` reports faults, breaks and evidence over a capture directory, and exits 1 on a fault or a break.

```toml run-note
files_touched = [
  "tomlctl/src/capture/mod.rs",
  "tomlctl/src/cli/types/capture.rs",
  "tomlctl/src/cli/types/cmd.rs",
  "tomlctl/src/cli/types/mod.rs",
  "tomlctl/src/cli/dispatch.rs",
  "tomlctl/src/lib.rs",
  "tomlctl/README.md",
  "tomlctl/tests/capture_check.rs",
  "tomlctl/tests/it.rs",
  "tomlctl/tests/capabilities.rs",
  "tomlctl/tests/output_options.rs",
  "claude/skills/tomlctl/SKILL.md",
  "claude/skills/tomlctl/references/capture.md",
  "claude/skills/tomlctl/references/capabilities.md",
]

[[deviations]]
what = "A state named only by --must-fit is judged too, and is the fault `missing` when it was not captured."
why = "The spec leaves this case open. Ignoring the name would let a typo or an uncaptured state pass; refusing the call would lose the rest of the report."
means = "none suggested; a choice the spec leaves open"

[[deviations]]
what = "A state that must fit but has no `content` measurement is a `not-read` evidence line, not a fault."
why = "The design says a missing capture.json never faults, so an unmeasured fit cannot either; saying nothing would read as a pass."
means = "none suggested; a choice the spec leaves open"

[[deviations]]
what = "A directory with no picture and no grid, and no state named, is one `missing` fault."
why = "Reporting ok over nothing captured would be a false pass."
means = "none suggested; a choice the spec leaves open"

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 5"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^output_options::(every_leaf|every_case_belongs|every_case_honours_the_output_options::core)/) | test(/^capabilities::(readme|.*feature|.*vocab|require)/) | test(/^it::every|^every_test_file/)'"
result = "pass"
```

## What changed

- `tomlctl/src/capture/mod.rs`: the check. It lists the states from the directory (or takes `--state`), reads
  `geometry.json` and `capture.json`, reads each PNG's size from its first 24 bytes, and builds the report. State names
  are looked up in the directory listing and never joined to a path.
- `tomlctl/src/cli/types/capture.rs`, `cmd.rs`, `types/mod.rs`, `dispatch.rs`, `lib.rs`: the `capture` group, its entry
  in `SUBCOMMANDS` and the `capture_check` feature.
- `tomlctl/tests/capture_check.rs`: one test per kind, the exit codes, the `must_fit_` cases, and a check in every run
  that the verb wrote nothing.
- `tomlctl/tests/output_options.rs`, `capabilities.rs`, `it.rs`: the new leaf's case, the `--require` names and the
  module line.
- `tomlctl/README.md`, the tomlctl skill, `references/capabilities.md` and the new `references/capture.md`: the docs.

## For the work that builds on this

- A relative `--dir` is taken from the repo root, as `gate run --run-dir` does.
- Content counts as not fitting from one whole pixel over, so a fraction of a pixel in a measured layout is no fault.
- `size` is compared for pictures only. A grid is only checked to be readable text; its size, borders and columns are
  not judged yet, nor are `old-probe`, `unchanged` and `shape`.
- `capture.json` is read strictly: a state entry without a two-number `size`, or a value of the wrong type, is the fault
  `unreadable` naming the file. A state with no entry at all is only `not-read`.
- The PNG header offsets were checked against a real PNG on this machine: `file` and the bytes at offsets 16 and 20
  gave the same size.
- The check has not been run over a real capture made by `claude/skills/ui-capture/fixtures/capture.sh`: that script does
  not write `capture.json` yet. The interface contract's own check covers it once it does.
