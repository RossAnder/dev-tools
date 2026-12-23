Status: done — a milestone can hold its surfaces through `tomlctl plan surface set|list|remove`, a row names the one it builds, and a store with neither keeps its bytes

```toml run-note
files_touched = [
  "tomlctl/src/tasks/surfaces.rs",
  "tomlctl/src/tasks/schema.rs",
  "tomlctl/src/tasks/mod.rs",
  "tomlctl/src/tasks/add.rs",
  "tomlctl/src/tasks/update.rs",
  "tomlctl/src/tasks/show.rs",
  "tomlctl/src/tasks/snapshot.rs",
  "tomlctl/src/tasks/remove.rs",
  "tomlctl/src/plan/surface.rs",
  "tomlctl/src/plan/milestone.rs",
  "tomlctl/src/plan/mod.rs",
  "tomlctl/src/plan/dispatch.rs",
  "tomlctl/src/plan/lane.rs",
  "tomlctl/src/plan/store.rs",
  "tomlctl/src/cli/types/plan.rs",
  "tomlctl/src/cli/types/mod.rs",
  "tomlctl/src/store_guard.rs",
  "tomlctl/README.md",
  "tomlctl/tests/plan_surface.rs",
  "tomlctl/tests/it.rs",
  "tomlctl/tests/output_options.rs",
  "tomlctl/tests/capabilities.rs",
  "claude/skills/tomlctl/SKILL.md",
  "claude/skills/tomlctl/references/plan-surface.md",
  "claude/skills/tomlctl/references/plan-milestone.md",
  "claude/skills/tomlctl/references/tasks-store.md",
  "claude/skills/tomlctl/references/tasks-write.md",
  "claude/skills/tomlctl/references/tasks.md",
  "claude/skills/tomlctl/references/capabilities.md",
  "claude/skills/flow-contract-task-store/SKILL.md",
]

[[deviations]]
what = "a change to a row's spec key `surface` does not show in `review_delta`"
why = "the plan digest holds one key per row for every spec field it covers, so covering this one would mark every row of an already reviewed plan as changed; the alternative, a key only when set, needs an edit to plan/target.rs"

[[deviations]]
what = "a review edit aimed at `milestone:<id>.surfaces` is refused, naming `plan surface set`"
why = "a must-have marked as the user's could otherwise be written by a review edit; a review can still target the field"

[[deviations]]
what = "`--ui-control` and `--ui-describe` are refused on a milestone holding surfaces, as `--ui-state` is, and `plan surface set` is refused beside any of the three"
why = "either list alone would leave capture keys beside surfaces, which is the mix the rule is there to stop"

[[deviations]]
what = "`set` accepts a surface with no states, and a part with no `why`; a spec's `surface` is stored without looking for the surface"
why = "the plan check's surface classes report these, and a surface is set twice while planning"

[[tangential]]
kind = "debt"
area = "claude/skills/review-method/references/plan-records.md"
summary = "the list of milestone fields a review finding may target does not name `surfaces`"
why = "a plan reviewer would not know a surface can be targeted, nor that an edit to it is refused"
proposal = "add `surfaces` to the milestone fields, with the note that it takes no review edit"

[[tangential]]
kind = "debt"
area = "tomlctl/src/plan/target.rs"
summary = "taking out a milestone's last surface after a review leaves `review_delta` empty"
why = "a milestone with no surface adds no digest key, and the delta looks only at keys the plan has now, so the removal goes unseen"
proposal = "also report a digested key the plan no longer has, for a milestone that is still stored"

[[tangential]]
kind = "debt"
area = "tomlctl/src/capture/compare.rs"
summary = "a non-test build warns of an unused `PathBuf` import"
why = "the warning is in the committed code and shows on every build of the crate"
proposal = "drop `PathBuf` from the import"

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 12"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-fail-fast -E 'test(/^plan_surface::/) + test(/^output_options::/) + test(/^capabilities::/) + test(/plan::/) + test(/tasks::/) + test(/store_guard/) + test(/^plan_milestone::/) + test(/^tasks_/) + test(/^plan_approve::/) + test(/^review_apply/)'"
result = "pass"
```

## What changed

- `tomlctl/src/tasks/surfaces.rs` (new) holds the shape of a surface: its structs, the strict reader, the writer that leaves out every key holding nothing, and the JSON form. `schema.rs` holds only the two fields and the calls. `SCHEMA_VERSION` stays 8.
- `tomlctl/src/plan/surface.rs` (new) holds the three verbs and every rule a stored surface keeps: names, sizes, themes, paths, the `by` and `how` words, one `name` and `theme` pair per milestone, and a state name on one surface only. `set` replaces a surface whole and in place, all or nothing. An audited store needs `--reason` and gets one `[[changes]]` row per changed milestone, none when nothing changed.
- `tomlctl/src/plan/milestone.rs` refuses capture flags on a milestone holding surfaces, and gives the plan digest `surfaces` only when the milestone has some, so a plan reviewed before keeps an empty delta.
- The task verbs read, write, audit and print the spec key `surface`, printed only when set. `tasks snapshot` prints it too; a milestone's surfaces stay out of the snapshot.
- `plan_surfaces` is the new capability. The refusal of a generic write to `tasks.toml` now names `plan surface`.
- `tomlctl/tests/plan_surface.rs` (new) covers the round trip, the bytes of a store with capture states, controls and descriptions after another verb's write, both refusals of a mixed milestone, the state rules, malformed rows, the audit trail, the spec key and the review delta.
- `plan-surface.md` (new) is the reference; the store, task and milestone references, both skills and the README point to it.

The hand-run test selection ran 951 tests, all passing. The whole suite was not run.
