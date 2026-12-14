Status: done — layout flipped to plain names, .claude/layout.toml stamp added, unmigrated repos refused at store access naming cargo xtask migrate

```toml run-note
files_touched = [
  "tomlctl/src/layout.rs",
  "tomlctl/src/io.rs",
  "tomlctl/src/lib.rs",
  "tomlctl/src/flow/tracking.rs",
  "tomlctl/src/test_support.rs",
  "tomlctl/tests/layout_stamp.rs",
  "tomlctl/tests/it.rs",
  "tomlctl/src/repo_files.rs",
  "tomlctl/src/sweep.rs",
  "tomlctl/src/inputs.rs",
  "tomlctl/src/flow/list.rs",
]

[[deviations]]
what = "The first-store stamp is written in io's serialised sidecar writer (write_serialized_with_sidecar, under write_toml_with_sidecar and the mutate_doc pipeline), through layout::stamp_if_fresh, not only in the mutate path"
why = "flow init's bootstrap_seeded_store (plan open's first write) and flow active's mutate_active create stores with write_toml_with_sidecar / write_doc_unless_unchanged, bypassing mutate_doc. Stamping only in mutate_doc would leave a fresh repo's first plan open unstamped, so its next read would be refused. stamp_if_fresh never refuses and never stamps a repo already holding flow data, so the migration's writes below the refusal are unaffected"
means = "detail: the mutate path writes the stamp first when it is missing and the repo held no flow data"

[[deviations]]
what = "Only a positive (stamped) verdict is cached per root; a refusal and the no-flow-data verdict are recomputed on each access"
why = "integration tests run in-process and glimpse is long-lived: caching a refusal would outlive a migration run in another process, and caching 'no flow data' would outlive the first store write"
means = "detail: caching the verdict per root for the process"

[[deviations]]
what = "An empty flow directory (no file inside) is not flow data"
why = "plan open creates .claude/flows/<slug>/ before writing its first store; counting the bare directory would refuse the very write that should stamp the repo"
means = ""

[[deviations]]
what = "lib.rs read wrappers (snapshot_if_changed, flow_list_matching, review_finding, ledger_read_if_changed, inputs_read_if_changed) call layout::require_migrated(root) directly"
why = "tasks::snapshot, ledgers::read and inputs::list_if_changed read store bytes with fs::read and parse_toml_bytes, which never check; the explicit call keeps glimpse's reads refused without editing those modules"
means = ""

[[deviations]]
what = "The refusal is tagged ErrorKind::Validation"
why = "it rejects the repository state before any read; no existing kind fits better and Other is for failed external commands"
means = ""

[[tangential]]
kind = "debt"
area = "tomlctl/src/layout.rs"
summary = "A repo whose only flow data is a pre-rename .claude/review-v2/ scope store is not detected as unmigrated, since the predicate looks only at the new REVIEW_SCOPE_DIR"
why = "the constraint forbids naming old directories in tomlctl; such a repo is stamped at its first new store and its old scope stores are then simply unseen until cargo xtask migrate runs"

[[tangential]]
kind = "bug"
area = "tomlctl/src/agents/record.rs"
summary = "load_flows reads every agents.toml with std::fs::read plus parse_toml_bytes, so the agents hook's correlation read skips the stamp check; only its write is refused (through mutate_doc_conditional)"
why = "the hook has nobody to report to and its write is refused anyway, so it is not a hole in the refusal, but the read side is inconsistent with the other stores. The file was held by a sibling row"

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 68"
result = "pass"

[[checks]]
command = "cargo clippy --manifest-path tomlctl/Cargo.toml --all-targets (on a HEAD copy with this task's files, scratch target dir)"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- layout:: flow::list repo_files sweep:: inputs:: flow::tracking (on the HEAD copy)"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --test it -- layout_stamp:: (on the HEAD copy)"
result = "pass"
```

## What changed

- `tomlctl/src/layout.rs`: the plain names (`review.toml`, `review`, `.review-runs`,
  `.implement-runs`, `review`/`optimise`/`review-plan`, `review-lenses`) and the new
  `METHOD_SKILL_DIR = "review-method"`. It adds `LAYOUT_STAMP` (`.claude/layout.toml`),
  `LAYOUT_VERSION`, `LAYOUT_STAMP_CONTENT` (`version = 1`), `UNMIGRATED_MESSAGE` (naming
  `cargo xtask migrate <folder>`), the path predicate `flow_data_root`, `pub fn
  require_migrated(root)`, `check_store_path(path)` and `stamp_if_fresh(path)`, with unit tests.
- `tomlctl/src/io.rs`: `read_toml_with_source` (so `read_toml` and the mutate read too),
  `read_doc_borrowed`, `read_doc`, `read_doc_owned`, `read_doc_either`, `mutate_doc` and
  `mutate_doc_conditional` call `check_store_path`. `write_serialized_with_sidecar` stamps a
  fresh repo. `atomic_write` and `parse_toml_bytes` are unchanged. The module header now
  says this.
- `tomlctl/src/lib.rs`: the store read wrappers check `require_migrated(root)`, and the
  header comment says so.
- `tomlctl/src/flow/tracking.rs`: `"/.claude/layout.toml"` is added to `patterns()`.
- `tomlctl/src/test_support.rs`: `RootGuard` writes the stamp. The shipped-gitignore block
  is untouched.
- `tomlctl/tests/layout_stamp.rs` and its line in `tomlctl/tests/it.rs`: an unmigrated repo
  is refused for tasks, plan, review (slug and scope), backlog, the registry, flow list and
  inputs list. Capabilities and a `get` on `.claude/gates.toml` still pass. A first
  `backlog add` stamps a fresh repo, a stamped repo opens, and a stamp of another version is
  refused.
- Granted under request Q12, with all four paths `granted`:
  - `repo_files.rs` and `sweep.rs`: their listing tests now expect the sandbox's stamp.
  - `inputs.rs`: `list_if_changed` calls `check_store_path`.
  - `flow/list.rs`: `enumerate_flows` calls `require_migrated`, and its unit test stamps
    its tempdir.

## Checks and fallout

The shared tree does not compile: sibling rows are cutting `tasks::schema` fields such as
`acceptance`, `deps_note` and `find_override`. So the task check reported c8 (dispatch
tests), c10 (workspace clippy) and c14 (`layout_stamp` nextest) as `noise`, every one naming
only sibling files. It exited 0.

To confirm my own edits, I copied HEAD (`git archive`) into the session scratchpad, put this
task's files over it, and ran clippy and the narrow tests there with a separate target dir.
All of the tests listed above pass there.

The same copy also shows in-crate and integration tests that later rows of milestone E fix,
not this one:
- Literals that still use the old names: `agents::correlate`, `review::apply`,
  `review::store`, `store_guard`, `gate::run_list`, `plan::gate::run_dir`, `plan::holders`,
  and `flow_tracking_e2e`'s `--command review-v2`.
- Integration tests that write flow stores by hand into an unstamped `common::sandbox`. For
  example, every `flow_list::` test is now refused. Rows 76, 102 and 103 cover the stamp in
  the test helpers.
