Status: done — the run-dir report path test now compares the script's report argument as a path, so it passes on Windows

```toml run-note
files_touched = ["tomlctl/tests/plan_emit.rs"]

[[deviations]]
what = "Fixed the test's expectation rather than the report argument; js.rs left untouched"
why = "The report argument is already correct: fill_report_args writes the absolute run-dir path single-quoted, in the platform's separators (backslashes on Windows, literal inside bash single quotes). Only list.toml's copy is written with forward slashes (gate::run_dir write_list), so the test's byte comparison of the two spellings failed. Normalising the script would mean editing plan/gate/run_dir.rs or gate/runner/mod.rs, outside this task's files, for no behavioural gain."
means = "the outcome left the side to fix open"

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 54"
result = "pass"
```

## What changed

- `tomlctl/tests/plan_emit.rs`, `run_dir_report_path_is_absolute_under_the_directory`: the script assertion now extracts the single-quoted `--outputFile.json='...'` argument and compares it to the list's report path with `Path` equality, which compares components, so `C:/a/b` and `C:\a\b` match on Windows and the check is unchanged on Unix. It still requires the argument to be quoted and to name the same absolute path under the run directory.

The reproducer was confirmed failing before the edit (script held `'C:\Users\...\gate-1\c1.report'` while list.toml held the forward-slash form) and passes after it. The pre-existing diffs in `plan_emit.rs` and `js.rs` belong to other tasks and were left in place.
