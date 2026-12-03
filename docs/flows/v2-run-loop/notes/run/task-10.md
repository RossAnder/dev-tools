Status: done — plan requests carry writes items, validated by add and copied by tomlctl on a grant

```toml run-note
files_touched = ["tomlctl/src/plan/request.rs", "tomlctl/src/plan/schema_request.rs", "tomlctl/src/plan/schema.rs", "tomlctl/src/plan/holders.rs", "tomlctl/tests/plan_request.rs", "claude/skills/tomlctl/references/plan-request.md", "tomlctl/src/plan/lane.rs"]

[[deviations]]
what = "add records a writes item that breaks a rule as denied by tomlctl, with the rule as its reason, instead of refusing the whole call"
why = "that is how add already treats a forbidden path item; the request stays on record for the orchestrator, and valid items in the same payload are not lost. A malformed payload (missing key, unknown key, empty or repeated target) is still refused outright"
means = "detail: add refuses each case the design lists"

[[deviations]]
what = "renamed task 4's PlanStore::holds_narrow_shapes to holds_schema_8_shapes and made it also count a request holding a writes item"
why = "both shapes stamp the same schema_version 8, and the method's only callers are in schema.rs"
means = "a writes item stamped through write_version"

[[deviations]]
what = "'named by its spec' means the whole path, case and slashes folded, appears with no path character joined to either end in the row's title, action, detail or acceptance, or in the spec's outcome, constraints, accept behaviours and checks, means text and detail, or design; a files entry that owns the path also counts"
why = "the design gives no rule for what naming means; matching whole paths stops `.claude/a.toml` from matching inside `x/.claude/a.toml` or `.claude/a.toml.bak`"
means = "a path neither the task's files nor its spec names"

[[deviations]]
what = "rule re-checks every rule on a granted writes item and copies all granted items before it stores any ruling, so a failed copy refuses the batch and stores nothing"
why = "the staged file or the target's sidecar can change between add and rule"
means = "rule copies from to path on a grant"

[[tangential]]
kind = "debt"
area = "claude/skills/tomlctl/references/plan-store.md"
summary = "plan-store.md lists the [[request]] record's keys but not the new [[request.writes]] items (path, from, ruling, by, reason); plan-request.md now documents them"
why = "plan-request.md says the record's keys are plan-store.md's, so the two now disagree until plan-store.md gains the writes row"

[[checks]]
command = "cargo clippy --manifest-path tomlctl/Cargo.toml --all-targets"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- plan::request plan::holders plan::schema_request plan::schema::tests::a_narrow"
result = "pass"

[[checks]]
command = "rustfmt --edition 2024 --check (each edited .rs file)"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-tests=fail -E 'test(/^plan_request::writes_/)'"
result = "not-run"
```

## What changed

- `tomlctl/src/plan/schema_request.rs`: new `WriteItem {path, from, ruling, by, reason}` and `Request.writes`, read and written as `[[request.writes]]` (omitted while empty), with a round-trip and stamp unit test.
- `tomlctl/src/plan/schema.rs`: a store holding a writes item stamps `NARROW_SCHEMA_VERSION` (8), the version task 4 added, through `write_version`. The doc comments say so.
- `tomlctl/src/plan/holders.rs`: the absolute and `..` checks moved into a shared `escapes`, which `forbidden` still uses. New `unwritable(root, path)` handles the target rules: beneath `.claude/`; not under `.claude/flows/`, `backlog.toml`, `inputs.toml` or `active-flow.toml`; not a `.sha256` file or a file with a sidecar; not `settings.json` or `settings.local.json`. New `unstaged(root, slug, from)` handles the source rules: an existing file beneath `.implement-v2-runs/<slug>/` that still resolves inside it once links are followed. Both have unit tests.
- `tomlctl/src/plan/request.rs`: the payload takes `writes` (`{path, from}`, both canonicalised, at most 16, each target once). `add` denies a writes item that breaks a rule, with by tomlctl, and leaves the rest open. `rule` accepts `w<n>`. On a grant it checks every rule again, copies each granted item through `guard_write_path` and `atomic_write`, then stores the rulings, and reports the copies as `copied: [{item, from, path}]`. `list` and the summary show the writes items.
- `tomlctl/tests/plan_request.rs`: eight `writes_` tests. A named, staged item is left open. A files entry counts as naming. Each rule's denial has a test, plus one for settings.local. A grant copies the file and reports it. A denial copies nothing. A grant is refused once the staged file is gone. The store stamps version 8.
- `claude/skills/tomlctl/references/plan-request.md`: the `writes` payload, the `w<n>` ids, a "Writes items" section with the refusal rules and the copy, `rule`'s `copied` output, and `list`'s `writes` column.
- `tomlctl/src/plan/lane.rs` (granted by request Q2, p1 granted by the orchestrator): its test helper `granted_request` gets `writes: Vec::new()`, so the lib test target compiles.

Security: the copy target must pass every `unwritable` rule twice, at add and again at grant, and then `guard_write_path`, which keeps the canonical target inside `.claude/` and refuses a symlinked leaf pointing outside it. The source must sit inside the flow's run directory once links are resolved, so the worker cannot have tomlctl read an arbitrary file into `.claude/`. Settings files, hooks set through settings, and tomlctl stores are never targets. Every ruling still goes through the orchestrator: add never grants a writes item.

The gate-owned accept check (`plan_request::writes_`) was not run here, since it is the gate's. The lib unit tests for these modules pass.
