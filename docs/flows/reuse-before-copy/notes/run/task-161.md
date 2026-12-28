Status: done — one function drops every registry row of a flow, and the registry verbs' dry runs refuse an unmigrated repository in the live verbs' words

```toml run-note
files_touched = ["tomlctl/src/flow/active.rs", "tomlctl/src/flow/init.rs", "tomlctl/src/flow/doctor.rs", "tomlctl/tests/flow_active.rs", "tomlctl/tests/layout_stamp.rs"]

[[provides]]
symbol = "flow::active::drop_slug_rows"
path = "tomlctl/src/flow/active.rs"
use = "drop every registry row that names a slug, saying whether any went"
changed = ""

[[provides]]
symbol = "flow::init::deregister"
path = "tomlctl/src/flow/init.rs"
use = "drop a flow from the registry when it opens as a draft or closes"
changed = "every row of the slug goes, where only the first did"

[[reuse]]
need = "tell which flow a registry row belongs to"
found = "tomlctl/src/flow/active.rs find_slug_index"
did = "extended"

[[reuse]]
need = "drop a flow's rows from the registry"
found = "the retain in tomlctl/src/flow/doctor.rs apply_active_prune"
did = "extended"

[[reuse]]
need = "refuse a repository with flow data and no stamp"
found = "tomlctl/src/layout.rs check_store_path"
did = "called"

[[tangential]]
kind = "defect"
area = "tomlctl/src/flow/active.rs"
summary = "in a registry with two rows of one slug, `flow active add` replaces and `touch` updates only the first, so the stale second row stays"
why = "the module says the slug is the unique key, and a reader can still match the stale row's branch"
proposal = "have upsert_entry drop the slug's other rows when it writes the new one, and settle what touch does with them"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 161"
result = "pass"
```

## What changed

- `flow/active.rs`: `drop_slug_rows` drops every row of a slug and returns whether any went; `remove` reports that as `removed`. It and `find_slug_index` share one test of which flow a row belongs to. The dry-run branches of `add`, `remove` and `touch` call `check_store_path` on the registry first.
- `flow/init.rs`: `deregister`, which `plan open` and `plan close` call, uses `drop_slug_rows`.
- `flow/doctor.rs`: the prune calls it once per stale slug. It still writes with `OnMissing::Error`, so a registry that has gone is reported and not created.
- `tests/flow_active.rs`: a registry with two rows of one flow and one of another keeps only the other after `flow active remove`, `plan open` and `flow doctor --fix`. `plan close` is not run there; it reaches the same `deregister`.
- `tests/layout_stamp.rs`: each dry run is refused with the live verb's exact message and leaves the tree untouched, with and without a registry file. In a repository with no flow data the dry runs still succeed, write nothing and leave no stamp.

## Worth knowing

- `remove --dry-run` still shows one `removed_entry`, the first, when the live call would drop several, since the envelope was to stay as it is.
- `flow active list` is unchanged: with no registry file it still answers in an unmigrated repository.
- `remove --dry-run` and `touch --dry-run` with `--verify-integrity` on an existing registry still take the shared read lock every verified read takes, which can create a lock file in a stamped repository. That is the reader's own behaviour in `io.rs` and was left alone.
