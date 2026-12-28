Status: done — flow active honours --no-create, write.md names every verb that takes --dry-run, and the repeated remove test is gone

```toml run-note
files_touched = ["tomlctl/src/flow/active.rs", "tomlctl/tests/flow_active.rs", "claude/skills/tomlctl/references/write.md", "claude/skills/tomlctl/references/capabilities.md"]

[[provides]]
symbol = "flow::active::check_registry"
path = "tomlctl/src/flow/active.rs"
use = "what flow active add, remove and touch check before they preview or write: the layout stamp, then the --no-create refusal"
changed = ""

[[reuse]]
need = "a NotFound error tagged with the file when a flag is set and the file is missing"
found = "tomlctl/src/io.rs strict_read_check"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 217"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^flow_active::/)'"
result = "pass"
```

## What changed

- `tomlctl/src/flow/active.rs`: `check_registry` runs in `add`, `remove` and `touch` before their dry-run branches. It takes over the layout check the three dry runs each made, so an unmigrated repository still gets the layout refusal first, then refuses a missing registry under `--no-create` with `kind=not_found`. `mutate_active` still seeds a missing registry, so `plan open`, `plan close` and `plan approve` are unaffected.
- `tomlctl/tests/flow_active.rs`: `remove_then_list_shows_zero_entries` is deleted. One new test runs each verb, live and dry, with `--no-create` in a repository with no registry, and checks the error and that `.claude/` stays empty, the layout stamp included. Another checks the flag changes nothing when the registry exists.
- `claude/skills/tomlctl/references/write.md`: the Dry-run section names `json set`, `json unset` and the three `flow active` verbs, and the `--no-create` paragraph covers `flow active`.
- `claude/skills/tomlctl/references/capabilities.md`: the `dry_run` row points at that Dry-run section instead of naming two verbs.
