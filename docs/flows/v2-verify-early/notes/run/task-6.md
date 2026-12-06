Status: done — gate extract and gate rerun added over the runner module, byte parity with extract.sh proved by golden files

```toml run-note
files_touched = [
  "tomlctl/src/gate/extract.rs",
  "tomlctl/src/gate/mod.rs",
  "tomlctl/src/cli/types/cmd.rs",
  "tomlctl/tests/gate_runner.rs",
  "tomlctl/tests/it.rs",
  "tomlctl/tests/output_options.rs",
  "tomlctl/tests/fixtures/gate_runner/extract/",
  "claude/skills/tomlctl/references/gate.md",
  "claude/skills/tomlctl/SKILL.md",
]

[[deviations]]
what = "gate rerun takes its template as --form <template>, not --template <t>"
why = "--template is a global output option (tomlctl/src/cli/types/mod.rs, global = true); a subcommand arg with that flag or with a field named template shares the global's clap id, so the template set OutputOpts.template and print_text refused the run with '`--template` does not apply to this command's text output'. --form matches the plan's own word for it, the 'narrow rerun form' (D10). Alternatives: --rerun-template (redundant under gate rerun), a positional argument (easy to misplace with a template that holds spaces). Task 21 reads the flag from references/gate.md, which names --form."
means = "design/verify.md#extract-and-rerun-verbs: tomlctl gate rerun --template <t> --ids-file <f>"

[[deviations]]
what = "gate extract takes a relative --log from the current directory, not the repo root as gate run and gate reap do, and creates a missing log empty"
why = "extract.sh read its log path relative to the shell's directory and ran ': > $L' on a missing log; the verb mirrors both so it can replace the heredoc call for call. It needs no git tree."
means = "precedent tomlctl/src/gate/reap.rs (resolve_at from the repo root)"

[[deviations]]
what = "added two extra golden logs, extract/generic.log (Playwright and Go lines, no final newline) and extract/many.log (25 failed libtest ids, past the 20-id and 20-line cuts)"
why = "the adapter fixtures never reach the no-runner Playwright/Go branch, the FAILED_IDS cut or a log without a final newline, all of which extract.sh prints differently; their goldens were made by the same heredoc run"
means = "goldens from the adapter tasks' fixture logs only"

[[tangential]]
kind = "bug"
area = "tomlctl/src/gate/runner/report.rs"
summary = "parse_report matches ReportFormat without the Console variant that python.rs now returns, so the tomlctl lib does not compile (E0004 at report.rs parse_report)"
why = "the crate is uncompilable in the shared tree, so every gate and worker check that builds tomlctl fails until an arm for ReportFormat::Console is added"

[[tangential]]
kind = "debt"
area = "tomlctl/tests/fixtures/gate_runner"
summary = "the gate_runner fixture logs and the extract goldens have no eol pin in .gitattributes, unlike tests/fixtures/render and tests/fixtures/tasks"
why = "a core.autocrlf checkout on Windows would write CRLF; gate_runner tests drop CRs before comparing, but the adapter tests that read the fixtures directly may not"

[[checks]]
command = "cargo clippy --manifest-path tomlctl/Cargo.toml --all-targets"
result = "fail"

[[checks]]
command = "cargo clippy --all-targets (scratch copy of tomlctl with report.rs given a Console arm)"
result = "pass"

[[checks]]
command = "cargo nextest run --no-tests=fail -E 'test(/^gate_runner::/) | test(/gate::extract::/) | test(/^output_options::every_leaf_command_has_a_case$/)' (scratch copy)"
result = "pass"

[[checks]]
command = "cargo nextest run -E 'test(=output_options::every_case_honours_the_output_options::core)' (scratch copy)"
result = "fail"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests (scratch copy, repo claude/ linked in)"
result = "fail"

[[checks]]
command = "grep -q 'gate extract' claude/skills/tomlctl/references/gate.md && grep -q 'gate rerun' claude/skills/tomlctl/references/gate.md"
result = "pass"

[[checks]]
command = "rustfmt --edition 2024 --check on each edited .rs file (stdin form for gate/mod.rs and cli/types/cmd.rs)"
result = "pass"
```

## What changed

- `tomlctl/src/gate/extract.rs` (new): `gate extract` reads the log with `runner::parse_log`, writes
  `<log>.ids` and `<log>.passed`, and prints `SUMMARY`, `PASSED_ANY`, `FAILED_COUNT`, `FAILED_IDS`
  (first 20, each followed by a space), `FLAKY_MARKERS`, `--- tail ---` and the log's last 20 lines
  as `tail -n 20` gives them. `gate rerun` reads an ids file (blank lines skipped, a trailing CR
  dropped), fills the template with `runner::fill_rerun` and prints it, or errors with exit 1 and a
  stderr message when there is no id or an id holds `'`. Both print through `print_text`, so `-q`
  silences them and every shaping option is refused. Neither runs a command or reads a flow store.
- `tomlctl/src/gate/mod.rs`: `mod extract` and the two dispatch arms; the header now says these two
  print text.
- `tomlctl/src/cli/types/cmd.rs`: `GateOp::Extract(GateExtractArgs)` and `GateOp::Rerun(GateRerunArgs)`.
- `tomlctl/tests/fixtures/gate_runner/extract/`: for each adapter fixture log, plus `generic.log` and
  `many.log`, the `.out` and `.ids` that the extract.sh heredoc (verification.md Step 0, copied
  verbatim to a scratch script) printed and wrote under `LC_ALL=C`.
- `tomlctl/tests/gate_runner.rs` (new, `mod gate_runner` in `tests/it.rs`): golden byte parity of
  stdout and the `.ids` file for all 11 logs, the `.passed` file in byte order, a missing log, `--runner`
  narrowing, the rerun fill and its exit-1 cases.
- `tomlctl/tests/output_options.rs`: a text case for each verb (`extract` isolated, since it writes
  beside its log), with `gate.log` and `gate.ids` in the fixture and in `PATH_ARGS`.
- `claude/skills/tomlctl/references/gate.md`: sections for both verbs, with flag tables, the printed
  lines, the byte order of the ids, and the placeholders; the intro notes the two text-output leaves.
- `claude/skills/tomlctl/SKILL.md`: the gate row of the routing table and the gate reference line.

## Checks, and why some ran on a copy

The shared tree's tomlctl library does not compile: `gate/runner/report.rs` `parse_report` has no arm
for `ReportFormat::Console`, which `gate/runner/python.rs` returns. Neither file is this task's, and
no in-progress row holds them, so it is not an in-flight sibling edit but a gap between two finished
adapter tasks. To check this task's own code I copied `tomlctl/` to the session scratchpad, gave
`parse_report` a `Console => Ok(Vec::new())` arm there only, and built with a separate target dir,
so the shared build lock was never taken. There, clippy over all targets was clean of anything in
this task's files, every `gate_runner::*` test and `gate::extract::tests` passed, and
`output_options::every_leaf_command_has_a_case` passed. The `core` group of output_options failed on
one case only, `gate run ... git check-ref-format` ("a failed --get on a write left different files
than the plain write"), a verb this task did not touch; the extract and rerun cases in that group
raised nothing. The dispatch tests failed on two that name no file of this task:
`skill_references_under_line_ceiling` (`references/plan.md`, 603 lines, the in-flight sibling task's
file) and `blocks_verify_agrees_with_shell_gate`, which ran the shell verifier through symlinks in
the scratch copy. The accept check `cargo nextest ... gate_runner::` is the gate's, and will fail
there until report.rs is fixed, whatever this task's code does.
