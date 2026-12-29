Status: done — one function says what speaks for a version, and one method of `Look` says whether a change was asked

```toml run-note
files_touched = ["tomlctl/src/plan/run_look.rs", "tomlctl/src/plan/page.rs", "tomlctl/src/plan/schema_look.rs", "tomlctl/src/plan/next.rs", "tomlctl/src/plan/critique.rs"]

[[provides]]
symbol = "run_look::speaking_for"
path = "tomlctl/src/plan/run_look.rs"
use = "get the user's last pick and the attempts whose notes speak for the version of a surface in place"
changed = "replaces attempts_building and returns the pick beside the attempts"

[[provides]]
symbol = "Look::asks_change"
path = "tomlctl/src/plan/schema_look.rs"
use = "tell whether a look asked for a change of any surface"
changed = ""

[[reuse]]
need = "the pick and attempts that speak for a version"
found = "tomlctl/src/plan/run_look.rs attempts_building"
did = "extended"

[[reuse]]
need = "whether a look asked for a change"
found = "tomlctl/src/plan/schema_look.rs Look"
did = "extended"

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 58"
result = "pass"
```

## What changed

- `run_look.rs`: `attempts_building` became `speaking_for`, which looks the last pick up once and returns it with the attempts. `looked` reads both from it.
- `page.rs`: `Shown::noted` reads both from `speaking_for` and no longer calls `last_pick`.
- `schema_look.rs`: added `Look::asks_change`, whose doc comment says how it differs from `answer` being `Change`.
- `next.rs`, `critique.rs`: `look_step` and `changes_asked` call `asks_change`; the unused `SurfaceAnswer` import left `next.rs`.
