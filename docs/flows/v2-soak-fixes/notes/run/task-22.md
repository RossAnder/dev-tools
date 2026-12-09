Status: done — dotnet accept checks are proved from the gate's TRX fully qualified names, never display names

```toml run-note
files_touched = [
  "tomlctl/src/gate/runner/dotnet.rs",
  "tomlctl/src/gate/runner/mod.rs",
  "tomlctl/src/gate/runner/report.rs",
  "tomlctl/src/gate/run_list.rs",
  "tomlctl/src/plan/gate/record.rs",
  "tomlctl/tests/fixtures/gate_runner/dotnet/vstest.trx",
]

[[deviations]]
what = "The fully qualified name file paths (`<log>.passed.fqn`, `<log>.ids.fqn`) and the new `<log>.assemblies` file are built by `qualified_path` and `assemblies_path` in runner/dotnet.rs, re-exported from runner/mod.rs, not as IdFile variants in gate::run_dir"
why = "gate/run_dir.rs, which D7 says owns the id files, is outside this task's files and held by a sibling; adding IdFile variants would also make the existing `[IdFile::Failed, IdFile::Passed]` loops copy or write them in places this task does not own"
means = "D7: gate::run_dir owns the id files"

[[deviations]]
what = "Gate-level assembly facts are stored in a new `<log>.assemblies` file (lowercase assembly names of the TRX storages), and the storage-count rule is enforced in run-list by not writing the `.fqn` files when the count of distinct TRX storages differs from the log's per-assembly lines"
why = "after a rerun the report directory holds only the rerun's reports, so record.rs cannot count the first run's storages from it; withholding the `.fqn` files makes every proof of that gate `not_run`, which is the run-the-check fallback"
means = "detail: count storages in the gate's reports directory"

[[deviations]]
what = "Every filter form matches case-insensitively, MTP `--filter-class` and `--filter-method` included; MTP filter flags of two kinds in one check, and a VSTest `--filter` under MTP, yield no pattern"
why = "the design table fixes case only for the VSTest forms; matching more names can only surface more failures, while matching fewer could hide one. How xUnit.net combines a class and a method filter was not settled, so such a check keeps running"
means = "design/gate-rules.md Dotnet proofs table"

[[deviations]]
what = "The qualified name is stored with any trailing `(...)` dropped from the TRX method name, so every form, `FullyQualifiedName=` included, compares against the argument-less name"
why = "a TRX whose TestMethod name carried a theory's arguments would otherwise let `FullyQualifiedName=Ns.C.M` miss a failed `Ns.C.M(1)`, so a proof could pass a check that runs a failing test"
means = "design/gate-rules.md: theory arguments dropped for --filter-method"

[[tangential]]
kind = "question"
area = "tomlctl/src/gate/runner/dotnet.rs"
summary = "The MTP per-module summary line regex and whether xUnit.net v3's MTP TRX carries TestDefinitions with storage were taken from the one mtp.log fixture and not confirmed against a live MTP run"
why = "if an MTP TRX gives no definitions, MTP proofs stay not_run (safe, but no time saved); a live MTP solution log would confirm the module-line count"

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 22"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --lib -E 'test(/^gate::runner::(report|dotnet)::tests::/) | test(/^gate::runner::tests::each_js_and_dotnet/)'"
result = "pass"
```

## What changed

- `tomlctl/src/gate/runner/report.rs`: `ReportCase` gains `qualified` and `storage`. The TRX reader first reads `TestDefinitions` (`UnitTest@id`, `@storage`, then `TestMethod@className` and `@name`, with `@codeBase` standing in for a missing storage) and joins each `UnitTestResult@testId` to them. JUnit and vitest cases leave both fields empty. New test `a_trx_result_is_joined_to_its_definition_by_test_id`.
- `tomlctl/src/gate/runner/mod.rs`: `Field::Qualified` (rendered `fqn(...)`). `Pattern::matches` answers it with none, so a display name never matches it, and the new `Pattern::matches_qualified` evaluates a pattern over one fully qualified name. Both share one `eval`. New `project_assemblies(check, gate, config)`, plus re-exports of the dotnet helpers.
- `tomlctl/src/gate/runner/dotnet.rs`: `Dotnet::narrows` now returns a qualified-name pattern under these conditions: same runner, same `cd`, same `other`, and either the same paths or a project check under a solution gate. Neither command may be doubtful, the gate must have no selection, and the check's selection must be exactly one of the supported forms: VSTest `--filter` of `FullyQualifiedName=` / `FullyQualifiedName~` / bare terms joined by `|` (after unescaping `\x` and `%2C`), or MTP `--filter-class` / `--filter-method` values, OR-ed. A leading or trailing `*` acts as a wildcard. Anything else yields none: `!`, `&`, parentheses, other properties, a `*` in the middle of a value, the `--filter-not-*`, trait and namespace flags, and mixed kinds. Also added:
  - `Qualified` and `read_qualified`: display id to fully qualified names, and the TRX storages.
  - `reports_cover_log`: distinct VSTest per-assembly result lines or MTP module lines must equal the distinct storages.
  - `project_under_solution`: the project file's name, or the names of the project files in a directory, else the directory's own name.
  - `assembly_name`, `qualified_path`, `assemblies_path`.

  `narrows_no_dotnet_selection` is replaced by the `dotnet_fqn_proof_*` tests.
- `tomlctl/src/gate/run_list.rs`: each attempt reads the qualified names of its TRX report, and a rerun's names are merged in. The fix path's new attempt replaces them. After the id files are written, `write_qualified` runs only when the reports cover every assembly the log names. It writes `<log>.passed.fqn` and `<log>.assemblies`, plus `<log>.ids.fqn` when every failed id has a name. A resumed credit copies all three files. New test `dotnet_fqn_proof_files_are_written_only_when_the_reports_cover_the_run`.
- `tomlctl/src/plan/gate/record.rs`: `RunDir::ids` reads the `.fqn` and `.assemblies` files for a vstest or mtp gate. `judge` decides a proof as follows:
  - It judges on the qualified names alone and checks failed names before passed ones.
  - It returns `not_run` when the run left no names, when a failed id has no name, or when a project-under-solution check's assembly is not among the gate's reported assemblies.
  - `evaluate_proofs` passes in the `project_assemblies` requirement.

  New tests are `dotnet_fqn_proof_is_judged_on_qualified_names_alone` and `dotnet_fqn_proof_of_a_project_under_a_solution_needs_its_assembly_reported`.
- `tomlctl/tests/fixtures/gate_runner/dotnet/vstest.trx`: a full `TestDefinitions` block for all six tests, with a storage, `Execution` and `TestMethod` each, in the file's existing CRLF endings.

The proof list (`plan/gate/list.rs`, sibling-held) picks up dotnet proofs on its own, since it already calls `runner::narrows`.

The task check passed, all eight checks, the accept filter among them: 10 tests. The formatter fixed four of my files.
