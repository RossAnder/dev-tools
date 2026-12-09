Status: done — flow::tracking module, `flow tracking [--set tracked|local [--untrack]]` and the self-ignoring lock directory are in place

```toml run-note
files_touched = [
  "tomlctl/src/flow/tracking.rs",
  "tomlctl/src/flow/mod.rs",
  "tomlctl/src/flow/dispatch.rs",
  "tomlctl/src/cli/types/flow.rs",
  "tomlctl/src/io.rs",
  "tomlctl/tests/flow_tracking.rs",
  "tomlctl/tests/it.rs",
  "tomlctl/tests/output_options.rs",
  "tomlctl/tests/common/mod.rs",
  "claude/skills/tomlctl/references/flow.md",
]

[[deviations]]
what = "runs_root(root) returns Result<PathBuf> and creates the directory with its .gitignore; a pub(crate) RUNS_DIR const is exported beside it for callers that only need the relative name"
why = "the design says runs_root writes the .gitignore whenever it creates or uses the directory, which needs I/O and so a Result; callers that build a relative string (holders.rs) need the bare name without touching disk"
means = "design/tracking.md#self-ignoring-directories"

[[deviations]]
what = "the read form prints pretty JSON through print_json; the --set form prints one compact line through print_json_compact, and its envelope adds exclude (the exclude file path) and block (written|unchanged|removed|absent)"
why = "write envelopes in this crate go through print_json_compact so a failed --get on them warns rather than fails, which the output_options write cases assert; block makes the idempotence observable"
means = "design/tracking.md#setting-it"

[[deviations]]
what = "--untrack feeds the still-tracked paths to `git --literal-pathspecs rm --cached -r --quiet --pathspec-from-file=- --pathspec-file-nul` and the report lists still_tracked again afterwards (empty on success)"
why = "a long store list on the command line can pass the Windows command-line limit; literal pathspecs keep a store name with glob characters exact"
means = "detail: git rm --cached -r --quiet on the still-tracked paths"

[[deviations]]
what = "a git config value other than tracked or local reads as Unset with source unset, without falling back to the legacy settings key; the key is read with plain `git config --get` and written with `--local`"
why = "the design falls back to the legacy key only when the git key is absent; any other value is Unset"
means = "design/tracking.md#mode"

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 4"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^output_options::every_case_honours_the_output_options::flow$/) | test(/^output_options::every_leaf_command_has_a_case$/)'"
result = "pass"
```

## What changed

- `tomlctl/src/flow/tracking.rs` (new): `Mode` (`Unset`, `Tracked`, `Local`), `mode(root)`, `mode_with_source(root)` (git config `tomlctl.flowStores`, then the legacy `.claude/settings.json` `tomlctl.flowStoresTracked = true` as Tracked), `runs_root(root)` and `lock_dir(root)`, both creating their directory and a `.gitignore` holding `*` only when none exists (create_new, never overwritten), and the verb: `--set` writes the config key with `--local`, writes or removes the marked block in the common git dir's `info/exclude` (via `git rev-parse --git-common-dir`, so linked worktrees share it), lists `still_tracked` from `git ls-files` over the block's roots, and `--untrack` runs `git rm --cached`. Unit tests cover block idempotence, a missing exclude file and an existing `.gitignore`.
- `tomlctl/src/io.rs`: `lock_path_for` gets its directory from `flow::tracking::lock_dir`, so an existing lock directory an older tomlctl made gains the `.gitignore` on its next use.
- `tomlctl/src/cli/types/flow.rs`, `flow/dispatch.rs`, `flow/mod.rs`: the `Tracking` variant, the `TrackingSet` value enum, `--untrack` requiring `--set` (and refused at runtime with `--set tracked`).
- `tomlctl/tests/flow_tracking.rs` (new) with its `mod` line in `it.rs`: unset default, legacy key, idempotent local block and config key, tracked removes the block, `--untrack` drops stores from the index and keeps working copies with nothing committed, refusal, and an existing lock directory gaining a `.gitignore` while an existing one is kept.
- `tomlctl/tests/output_options.rs`: a read case and a git write case for `flow tracking`.
- `tomlctl/tests/common/mod.rs`: the fixture-cache comment no longer claims the cached `.git` tracks lock files; the self-ignoring directory keeps them out of a fixture's commit. The cache logic needed no change: the lock directory stays out of the key and is still copied beside the template.
- `claude/skills/tomlctl/references/flow.md`: a `flow tracking` section with its flag table and contents entry. The Quick Reference table in `claude/skills/tomlctl/SKILL.md` is held by a sibling task and was not edited.

Routing every other `.implement-v2-runs` literal through `runs_root`, and the local-mode consumers, are other tasks' work under contract C2; until they land, `mode` and `runs_root` have no caller outside this module's tests.
