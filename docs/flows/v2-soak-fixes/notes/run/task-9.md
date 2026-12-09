Status: done — tasks list takes --with, tasks update verifies commit values with git, and a dotted spec key gets a refusal naming its nested form

```toml run-note
files_touched = [
  "tomlctl/src/tasks/list.rs",
  "tomlctl/src/tasks/update.rs",
  "tomlctl/src/tasks/dispatch.rs",
  "tomlctl/src/cli/types/tasks.rs",
  "tomlctl/tests/tasks_write.rs",
  "tomlctl/tests/tasks_audit.rs",
  "tomlctl/tests/tasks_import.rs",
  "tomlctl/tests/tasks_read.rs",
  "claude/skills/tomlctl/references/tasks.md",
  "claude/skills/tomlctl/references/tasks-write.md",
]

[[deviations]]
what = "tasks list --with does not add the part a --select/--get/--template path needs, as tasks show does; the caller names the part in --with"
why = "show's with_requested helper is private to tomlctl/src/tasks/show.rs, which this task does not hold; copying it would duplicate the part table. Documented in tasks.md."
means = ""

[[deviations]]
what = "A commit value is verified by running git rev-parse in the store file's directory, and a store outside any git work tree is refused like an unresolved value"
why = "The action asks for a refusal whenever rev-parse does not resolve; skipping outside a work tree would let a mistyped sha through there. The alternative (skip outside a repo, as check_links_untracked in plan/milestone.rs does) was weighed and rejected as weaker. Easy to unwind."
means = ""

[[deviations]]
what = "tasks list --with conflicts with --count, --count-by, --group-by, --pluck, --count-distinct, --exclude, --distinct, --ndjson and --raw"
why = "Those flags reshape stored rows or pick a non-row output; the show shape is printed instead, so combining them has no single meaning"
means = ""

[[tangential]]
kind = "debt"
area = "tomlctl/src/output.rs"
summary = "No public emitter prints a row array with the global --where filters dropped; tasks list --with copies write_emitted's few lines to do it"
why = "A list-like verb printing rows the query already filtered has to bypass print_report (the emit doc comment warns of the double filter); a print_report variant taking OutputOpts would remove the copy"

[[tangential]]
kind = "debt"
area = "tomlctl/tests/common/mod.rs"
summary = "Three test files now each carry a small helper that makes an empty commit and returns its sha"
why = "Any test stamping a commit needs a real one now; a shared common helper would remove the copies"

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 9"
result = "pass"
```

## What changed

- `tomlctl/src/cli/types/tasks.rs`: `tasks list` gains `--with` (the `ShowPart` set), conflicting with the shape, projection and raw/ndjson flags.
- `tomlctl/src/tasks/dispatch.rs`: passes `with` through to `list::dispatch`.
- `tomlctl/src/tasks/list.rs`: with `--with`, the query (predicates, `--grep`, `--sort-by`, `--offset`) picks rows from the typed store, each is built by `show::show`, and the array is printed with every output option except the global `--where*` filters, which the query already applied (re-filtering rows whose part omits the filtered field dropped them all — found by the first test run).
- `tomlctl/src/tasks/update.rs`: `verify_commits` runs before any read or write in `update_many` and `update_rows`, covering `--commit`, `--set commit=` and an `--ndjson` row's `commit` (or `set.commit`); each distinct non-empty value is checked with `git -C <store dir> rev-parse --verify --quiet <value>^{commit}`, a value starting with `-` is refused without calling git, and an empty value is accepted. `dotted_spec_key` builds the refusal for `spec.<field>` keys (beside `ids`, inside `set`, or to `--set`), naming the key and the nested form, e.g. `"spec":{"outcome":…}`; a bare `spec` given to `--set` now gets a message naming the row-key form instead of the verb already in use.
- Tests: `tasks_write.rs` adds `update_refuses_a_commit_unresolved_by_git`, `commit_unresolved_check_passes_a_real_commit_and_an_empty_one` and `update_names_a_dotted_spec_key_and_its_nested_form`, and two commit-train tests now stamp real commits; `tasks_audit.rs` and `tasks_import.rs` stamp a real commit where they used a made-up sha (`tasks_import`'s stage dir gets a `git init`); `tasks_read.rs` adds `list_with_spec_prints_the_specs_of_the_filtered_rows`.
- Docs: `tasks.md` documents `tasks list --with` and drops the old "takes no `--with`" workaround; `tasks-write.md` documents the commit check and the dotted-key refusal.

The task check passed on its third call: the first failed on a `#[cfg(test)]`-only `query::run` (switched to `run_counted`), and one call failed clippy with exit 0xC0000142, a Windows process-start failure with an empty log, which passed on the next call.
