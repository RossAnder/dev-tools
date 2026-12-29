Status: done — a surface id ending in `-change` or `-after` is refused only when it would share its critic's notes with another surface

```toml run-note
files_touched = ["tomlctl/src/plan/surface.rs", "tomlctl/src/plan/surface_round.rs", "tomlctl/tests/plan_surface.rs", "claude/skills/tomlctl/references/plan-surface.md"]

[[reuse]]
need = "refusing two surfaces whose critic's notes share a path"
found = "tomlctl/src/plan/surface.rs refuse_shared_note"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 86"
result = "pass"
```

## What changed

- `tomlctl/src/plan/surface.rs`: removed the check on the ending from `check_shape`, with its comment and the `NUMBERED` import.
- `tomlctl/src/plan/surface_round.rs`: `NUMBERED` is private.
- `tomlctl/tests/plan_surface.rs`: the ending test is now `id_ending_like_a_round_is_refused_only_beside_the_shorter_name`. For both endings it covers each write order and one call, with the store unchanged after a refusal. The test that read such an id from a hand-edited store is gone.
- `claude/skills/tomlctl/references/plan-surface.md`: the `id` row states when two surfaces clash, in one milestone too.

The taken-alone case is covered by the first write of the long-name-first order.

The task check before the first edit failed only on the check that no ending rule is left, as expected.

A sweep for `surface id`, `may not end` and the two endings found no other page that says an id may not end that way.
