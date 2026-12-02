Status: done — a tasks update that moves no row now writes nothing, so an echoed spec leaves the store's bytes as they were

```toml run-note
files_touched = ["tomlctl/src/tasks/update.rs"]

[[deviations]]
what = "Fixed the round trip by skipping the write when no row moves, not by keeping absent spec fields absent in the spec patch"
why = "The echoed empties already parse to the same TaskSpec as the stored one (TaskSpec holds no field presence, and an echoed empty executor already reads as absent), so spec_moves is empty. The bytes changed because store::mutate re-serialises the whole store through schema::spec_to_toml, which writes every spec field, for every spec, and stamps last_updated. That serialiser lives in schema.rs, a sibling's file. Weighed: (a) sparse serialisation in schema.rs, outside this task's files and a format change for every store; (b) presence tracking on SpecPatch, which cannot help since the second, untouched spec was rewritten too; (c) preview first and skip the write when every outcome's changed list is empty, inside update.rs, chosen"
means = "detail: keep an echoed spec's absent fields absent"

[[deviations]]
what = "A real tasks update that changes nothing no longer rewrites the store, its sidecar or last_updated"
why = "Same mechanism as io::mutate_doc_conditional's no-op skip for a dedupe hit; the envelope is unchanged. A changed update now parses the store twice (preview, then mutate under the lock, which recomputes from the locked read, so no stale result is written). A refused preview falls through to mutate, so refusals and the missing-store path keep their exact errors"
means = ""

[[tangential]]
kind = "debt"
area = "tomlctl/src/tasks/schema.rs"
summary = "spec_to_toml writes every spec field, including empty arrays and an empty executor, so any write of a hand-written sparse tasks.toml densifies every [[specs]] entry"
why = "Harmless for stores tomlctl wrote, but a store authored sparsely by hand or by a fixture changes bytes on its first unrelated write"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-tests=fail -E 'test(/echoed_(probe|ref)_/)'"
result = "pass"

[[checks]]
command = "cargo clippy --manifest-path tomlctl/Cargo.toml --all-targets"
result = "pass"

[[checks]]
command = "rustfmt --edition 2024 --check tomlctl/src/tasks/update.rs tomlctl/src/tasks/add.rs"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-fail-fast -E 'test(/tasks::update::|tasks_update|tasks_spec/)'"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-fail-fast -E 'test(/^(last_updated_stamp|tasks_write|tasks_audit|tasks_finding_links|tasks_graph|plan_probes)::/)'"
result = "pass"
```

## What changed

Before the edit the reproducer failed as the outcome describes: `plan_probes::echoed_probe_on_an_accept_entry_round_trips_unchanged` found every `[[specs]]` entry, the untouched second one included, gaining `constraints = []`, `premises = []`, `means = []`, `design = []`, `precedent = []` and `executor = ""`. The other seven echoed tests passed.

`tomlctl/src/tasks/update.rs`: `run` now takes an `Fn` closure that returns `Vec<Outcome>`. A dry run is unchanged. A real run calls `store::preview` first, and when every outcome's `changed` list is empty it returns those outcomes without writing. Otherwise, or when the preview is refused, it writes through `store::mutate` as before. The test-only `update` passes its patch through `std::slice::from_ref`, so the closure can run twice.

`tomlctl/src/tasks/add.rs` needed no change. An echoed empty executor already reads as absent, and an echoed empty list equals the stored empty list. The constraints still hold: `tasks add` refuses any probe (Authored mode, untouched), a forged probe on update is still refused (`refuse_forged_probes`, and the forged-probe tests pass), and an authored update that empties a list still moves that field and writes.

After the edit, all eight accept tests pass, as do 249 tests from the update, spec, audit, finding-link, graph, last_updated and probe suites.
