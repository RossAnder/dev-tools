Status: done — plan/spec-git-index now scans prose only where a git write reads as an instruction

```toml run-note
files_touched = ["tomlctl/src/plan/check/git_index.rs"]

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 72"
result = "pass"
```

## What changed
`git_index.rs`: added `find_prose`, which reports a hit in action, detail, means and accept behaviour only when it opens a clause or follows run, then or use (optionally inside a backtick). Accept `check` and `positive` stay scanned verbatim. Added a unit test with the false-positive phrasings (task 7, 13 and 4 wording) as non-hits. The formatter was applied by the task check.
