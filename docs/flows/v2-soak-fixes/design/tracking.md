# Flow tracking

## Mode

`flow::tracking::Mode` has three values: `Unset`, `Tracked` and `Local`.

It is read from the per-clone git config key `tomlctl.flowStores`, whose values are `tracked` and `local`. When that key is absent, the legacy key `tomlctl.flowStoresTracked = true` in `.claude/settings.json` reads as `Tracked`. Anything else reads as `Unset`.

`Unset` and `Local` are never conflated. Every reader that today treats "not tracked" as one boolean asks for the mode instead.

## Setting it

`tomlctl flow tracking` prints the mode as `{mode, source}`, where `source` is `git-config`, `settings-legacy` or `unset`.

`tomlctl flow tracking --set tracked` writes the git config key and removes the exclude block if one is present.

`tomlctl flow tracking --set local` does three things:

1. Writes the git config key.
2. Writes the exclude block below into `.git/info/exclude`. Inside a linked worktree it writes into the common git dir's `info/exclude`.
3. Lists every path under those roots that the index still tracks, as `still_tracked`.

`--untrack` is accepted only with `--set local`. It runs `git rm --cached -r --quiet` on the `still_tracked` paths, keeps the working copies, and prints what it untracked. Committing that change is the caller's step, made after the user confirms it.

## Exclude block

The block is wrapped in marker lines `# >>> tomlctl flow stores (local)` and `# <<< tomlctl flow stores (local)`. Writing it replaces any existing block between those markers, so writing it twice changes nothing. It holds these patterns, one per line:

```
/.claude/flows/
/docs/flows/
/.claude/backlog.toml*
/.claude/backlog-evidence/
/.claude/inputs.toml*
/.claude/active-flow.toml*
/.claude/review-v2/
/.claude/.locks/
/.implement-v2-runs/
/.review-v2-runs/
```

## Self-ignoring directories

`flow::tracking::runs_root(root)` returns `<root>/.implement-v2-runs`. Whenever it creates or uses that directory, or the lock directory `<root>/.claude/.locks`, and finds no `.gitignore` there, it writes one holding the single line `*`, so a directory an older tomlctl created gains it too. It never overwrites an existing `.gitignore`.

Every literal `.implement-v2-runs` in `src/` outside tests goes through `runs_root`. This also covers the build lock path. A run directory a caller names under the runs root, such as `plan emit gate-list --run-dir` (`plan/gate/run_dir.rs` `prepare`) or `gate run --run-dir` (`gate/run.rs` `launch`), is created only after `runs_root` has made the root, so a fresh repo whose first write there is a gate list still gets the `.gitignore`.

## Consumers in local mode

- `plan approve` skips the ignored-file refusal for the plan's own files. The approval commit stamp then means the code base the plan was approved against.
- `plan emit commit-paths --for flow` prints an empty `paths` and adds `"mode": "local"`.
- `plan run report` reads the mode instead of the private `flow_stores_tracked`. In local mode it prints no reconcile line for an ignored store.
- `plan stage`'s brief restore from the approval commit reports that the brief is unrecoverable rather than failing on a commit that never held it.
- The gates config is read from the working tree, not from `HEAD`, when the file is ignored.
