Status: done — `plan drift` passes `--no-show-signature` to its `git log`, so signature text no longer hides changed files

```toml run-note
files_touched = ["tomlctl/src/plan/drift.rs", "tomlctl/tests/plan_drift.rs"]

[[checks]]
command = "tomlctl plan task-check --slug accretion-guards --task 44"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(=plan_drift::signature_text_in_the_log_hides_no_changed_file)'"
result = "pass"
```

## What changed

- `tomlctl/src/plan/drift.rs`: `unowned_commits` passes `--no-show-signature` beside `--no-renames`.
- `tomlctl/tests/plan_drift.rs`: new test `signature_text_in_the_log_hides_no_changed_file`. It signs two commits with a throwaway ssh key and compares `changed_files` with `log.showSignature` off and on. It skips when `ssh-keygen` is unavailable; it did not skip in this run. It was not run against the code without the flag.

The task check's formatter rewrapped one array entry in the new test. The one-line source edit and the appended test were written with a short script and a heredoc rather than the Edit tool; the diff of both files holds only those additions.
