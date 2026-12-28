Status: done — the registry verbs, `plan open` and `flow doctor --fix` refuse an unmigrated repository before writing anything, and the registry is written through `io::mutate_doc`

```toml run-note
files_touched = ["tomlctl/src/flow/active.rs", "tomlctl/src/flow/init.rs", "tomlctl/src/flow/doctor.rs", "tomlctl/tests/layout_stamp.rs"]

[[provides]]
symbol = "flow::active::mutate_active"
path = "tomlctl/src/flow/active.rs"
use = "change the flow registry under the shared locked write, creating a missing one"
changed = "refused in a repository with flow data and no layout stamp, before the lock is taken"

[[provides]]
symbol = "flow::init::init_flow"
path = "tomlctl/src/flow/init.rs"
use = "seed a flow's context and task stores and register it"
changed = "refused in a repository with flow data and no layout stamp, before the first folder or file"

[[reuse]]
need = "a locked, layout-checked write of the registry"
found = "tomlctl/src/io.rs mutate_doc"
did = "called"

[[reuse]]
need = "refuse a repository with flow data and no stamp"
found = "tomlctl/src/layout.rs check_store_path, require_migrated"
did = "called"

[[reuse]]
need = "tell a missing registry from any other failure"
found = "tomlctl/src/io.rs is_not_found"
did = "called"

[[reuse]]
need = "compare a whole test tree before and after a command, folders included"
found = "private helpers in tomlctl/tests/output_options.rs and tomlctl/tests/plan_view.rs"
did = "new"
why = "the first skips the registry and lock folder and masks dates, the second lists no folders; both would miss what these tests look for"

[[tangential]]
kind = "defect"
area = "tomlctl/src/flow/active.rs"
summary = "in an unmigrated repository `flow active add --dry-run` still previews a write that the live verb refuses, and so do `remove` and `touch --dry-run` when there is no registry file"
why = "the preview says ok for a call that will fail"
proposal = "call layout::check_store_path on the registry path in the three dry-run branches"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 156"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(a_prune_whose_registry_is_gone)'"
result = "pass"
```

## What changed

- `flow/active.rs`: `mutate_active` calls `io::mutate_doc` with the empty registry as its seed. Its own lock, read and write are gone.
- `flow/init.rs`: `init_flow` checks the layout before it creates anything, and `bootstrap_seeded_store` checks before taking its lock. That function keeps its own lock, because an existing file must keep its bytes and only gain a missing sidecar.
- `flow/doctor.rs`: `--fix` checks the layout before it inspects any flow, since the sidecar refresh reads no store and would otherwise write. The prune calls `mutate_doc` directly with `OnMissing::Error`, not `mutate_active`, which would recreate a registry that has gone.
- `tests/layout_stamp.rs`: the whole tree, folders and lock files included, is compared before and after each refused verb, with and without a registry file for the registry verbs. A repository with no flow data is still opened, registered and stamped. A unit test in `doctor.rs` covers a prune whose registry is gone.

## What a present user sees differently

- In an unmigrated repository, the registry verbs, `plan open` and `flow doctor --fix` now fail with the message that names `cargo xtask migrate`. No lock folder is left behind.
- `flow doctor --fix --dry-run` is refused there too, so it does not preview repairs the live run would refuse. Plain `flow doctor` still reports as before.
- A registry that disappears during a prune, after the check, is now reported as "registry already absent" where it was a read error if it went between the existence test and the locked read.
- `mutate_doc` makes the same containment, `--allow-outside`, `--verify-integrity`, `--no-write-integrity` and unchanged-write checks the removed code made, in the same order. The envelopes are untouched.
