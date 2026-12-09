Status: done — commit-paths --for work now prints a stage list, a commit-pathspec paths list and the dropped paths under gone

```toml run-note
files_touched = ["tomlctl/src/plan/commit_paths.rs", "tomlctl/src/plan/worktree.rs", "tomlctl/tests/plan_commit_paths.rs", "claude/skills/tomlctl/references/plan-engine.md"]

[[deviations]]
what = "Presence is derived from the porcelain status codes (X against HEAD, Y against the index), merging every entry of a path, rather than from a filesystem existence check"
why = "the status codes are git's own view and need no second read; a staged deletion back on disk is listed twice (`D ` then `??`), so entries are merged. The alternative, stat-ing each path, would disagree with git for paths git treats specially and adds I/O per path"
means = ""

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 6"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- plan::worktree::tests"
result = "pass"
```

## What changed

- `tomlctl/src/plan/worktree.rs`: a `Presence { worktree, index, head }` read from each status code, and `presence(status)` merging the entries of each path.
- `tomlctl/src/plan/commit_paths.rs`: `--for work` splits the owned changed paths with `Split::of`. `stage` holds a path on disk or held by the index (an `AD` path stays, so `git add` drops its index entry; a staged deletion `D ` is left out). `paths` holds a path on disk or in `HEAD`. A path on neither goes under `gone` and stays out of `paths`. `--for flow`, `ignored`, `unmatched` and `untracked_by_folder` are unchanged.
- `tomlctl/tests/plan_commit_paths.rs`: the existing work test asserts `stage` and `gone`. Four new tests (staged rename, staged deletion, created-then-deleted, all at once) stage the printed `stage` list and commit the printed `paths` list through `git --literal-pathspecs add/commit --pathspec-from-file`, then check HEAD and a clean status. The pathspec files are named relative to the repo because git cannot open the `\\?\` form a canonicalised Windows temp path takes.
- `claude/skills/tomlctl/references/plan-engine.md`: the output keys now include `stage` and `gone`, and a paragraph says why the stage list and the commit pathspec differ.

Task 39 (milestone C) owns `claude/skills/implement-v2-engine/references/finish.md`. Its accept check expects `get stage` there, so the drain's commit step moves to `git add` from the stage list in that task. Until it lands, the engine still stages `paths`.
