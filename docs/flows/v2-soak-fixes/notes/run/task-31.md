Status: done — task-check now adds one class-filtered dotnet run per test project the task's own .cs/.fs files belong to

```toml run-note
files_touched = ["tomlctl/src/gate/runner/dotnet.rs", "tomlctl/src/plan/task_check.rs"]

[[deviations]]
what = "The dotnet side is exposed as an inherent method, Recognised::dotnet_class_checks, defined in dotnet.rs, rather than a free function re-exported from gate/runner/mod.rs"
why = "The dotnet module is private to gate::runner and mod.rs is not one of this task's files; an inherent impl in the child module is callable crate-wide without touching mod.rs. Alternative weighed: request mod.rs for a one-line pub(crate) use, which costs a request round and a file another task may hold"
means = "Files: task_check.rs and dotnet.rs only"

[[deviations]]
what = "The MTP class run adds --ignore-exit-code 8 after --, unless the gate already ignores an exit code, as the MTP default rerun does"
why = "A test file may declare only fixture or helper classes; MTP exits 8 when a filter selects no test, which would fail the worker on a run VSTest passes (VSTest exits 0 with no tests)"
means = "Detail: the gate's command with target replaced, --filter and --no-build removed, class filter added"

[[deviations]]
what = "The class runs carry task-check kind `narrow`, listed after the files forms, and VSTest terms are written FullyQualifiedName~<class>. with a trailing dot"
why = "`narrow` is the existing kind for a narrowed suite run over a task's files, so no reference table changes; the trailing dot keeps a class from also selecting another whose name it prefixes"
means = ""

[[deviations]]
what = "Classes skipped: C# static, abstract and generic classes and those nested in a generic class; F# counts modules and types with a primary constructor. MTP runs always put options after `--`, as the default rerun does"
why = "None of the skipped kinds can hold a runnable test class, and filtering on them only risks an empty selection"
means = ""

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 31"
result = "pass"
```

## What changed

- `tomlctl/src/gate/runner/dotnet.rs`: `Recognised::dotnet_class_checks(root, files)` gives `None` for anything that is not a readable plain `dotnet test`, and otherwise gives one command per test project. For each `.cs`/`.fs` file it finds the nearest directory above the file that holds a project file (preferring the file's own language when that directory holds several). It keeps the project only when the project file sets `IsTestProject` true or references `Microsoft.NET.Test.Sdk` or `Microsoft.Testing.Platform`. It then reads the classes the file declares: C# through a small tokenizer that skips comments, strings, verbatim and raw strings, char literals and preprocessor lines, handles block and file-scoped namespaces, and names nested classes with `+`; F# line by line by namespace, module and indentation. The command is the gate's words less every path (positional, `--project`, `--solution`, `--test-modules`), less its selection and `--no-build`. The test project is put back in, written relative to the gate's `cd` directory (`--project` under MTP, positional under VSTest), and the class filter is added: `--filter 'FullyQualifiedName~A.|…'` before any RunSettings under VSTest, `-- … --ignore-exit-code 8 --filter-class A B` under MTP. Four unit tests are named `dotnet_task_classes_*`.
- `tomlctl/src/plan/task_check.rs`: `build` adds `class_checks` after the files forms. It looks only at the first gate of the task's milestone that `dotnet_class_checks` answers. Each run is kind `narrow` with tier `task`, and its build lock is set from the runner. The gate list's own `task_check::build` calls pick these up as well, so a class run the worker did not pass is listed for the gate. There is one build-level test, `dotnet_task_classes_a_task_holding_test_files_gets_one_run_per_test_project`.

The task check's formatter fixed both files. The accept filter `test(/dotnet_task_classes/)` ran and passed inside the task check, along with clippy and the dispatch tests.
