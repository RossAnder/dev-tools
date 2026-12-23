Status: done — surface ids that would share a critic's note are refused, the name rule and milestone lookup have one home, and the new verbs are in each index

```toml run-note
files_touched = [
  "tomlctl/src/plan/milestone.rs",
  "tomlctl/src/plan/surface.rs",
  "tomlctl/tests/plan_surface.rs",
  "tomlctl/src/capture/compare.rs",
  "claude/skills/tomlctl/SKILL.md",
  "tomlctl/README.md",
  "claude/skills/tomlctl/references/capabilities.md",
  "claude/skills/tomlctl/references/plan-surface.md",
  "claude/skills/review-method/references/plan-records.md",
]

[[tangential]]
kind = "debt"
area = "tomlctl/src/plan/drop.rs"
summary = "`plan milestone drop` holds its own copy of the milestone lookup and its not-found message"
why = "`milestone_index` in plan/milestone.rs is now the shared lookup, so the two messages can drift apart"
proposal = "call `milestone_index` from plan/milestone.rs in place of the `position` lookup"

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 43"
result = "pass"
```

## What changed

- `tomlctl/src/plan/milestone.rs`: `UI_NAME_RULE` holds the name rule in words beside `ui_name_well_formed`, and both refusals here use it. `milestone_index` lives here and `patch_milestone` calls it. The refusals read as before.
- `tomlctl/src/plan/surface.rs`: uses both, with its own copies gone. `set` refuses an id ending in `-change` or `-after` and says that it would share the names of another surface's critic's notes. Only `set` checks this, so a store that already holds such an id is still read. Writing that surface again needs a new id.
- `tomlctl/tests/plan_surface.rs`: three `id_` tests: the refusal with its reason, ids holding either word elsewhere (`change` and `after` alone included), and a stored id with such an ending still being listed.
- `tomlctl/src/capture/compare.rs`: the unused `PathBuf` import is gone.
- `claude/skills/tomlctl/SKILL.md`: `design passages`, `design looks`, `plan emit surface-args` and `plan run look` stand in the command table and in the reference list.
- `tomlctl/README.md`: command lines for `design passages`, `design looks` and `plan emit surface-args`, what `design check` also covers, and the `design_home` row. `plan run look` was already in the `plan_run_look` row.
- `claude/skills/tomlctl/references/capabilities.md`: the `design_home` row names the new verbs, and `plan_run_look` has a row.
- `claude/skills/tomlctl/references/plan-surface.md`: the `id` row gives the ending rule and links the critic's note.
- `claude/skills/review-method/references/plan-records.md`: `surfaces` is among the milestone fields a finding may name, with the refusal of an edit to it.
