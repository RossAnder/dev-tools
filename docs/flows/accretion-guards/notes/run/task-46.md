Status: done — the three remaining parsed `git log` calls pass `--no-show-signature`

```toml run-note
files_touched = ["tomlctl/src/plan/drift.rs", "tomlctl/src/review/survey.rs"]

[[checks]]
command = "tomlctl plan task-check --slug accretion-guards --task 46"
result = "pass"
```

## What changed

- `tomlctl/src/plan/drift.rs`: `patch_ids` passes `--no-show-signature` to `git log`.
- `tomlctl/src/review/survey.rs`: the `git log -p` call and the `git log --name-only` call in `commits_per_file` each pass `--no-show-signature`.

Only arguments changed; no test added, as the task's constraints say. Both files already held uncommitted edits from earlier tasks, which were left as they were.
