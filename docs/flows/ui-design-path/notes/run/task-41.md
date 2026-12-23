Status: done — each rule the design module and its readers share now stands in one place

```toml run-note
files_touched = [
  "tomlctl/src/convert.rs",
  "tomlctl/src/design/mod.rs",
  "tomlctl/src/design/passages.rs",
  "tomlctl/src/design/looks.rs",
  "tomlctl/src/design/parts.rs",
  "tomlctl/src/plan/surface_brief.rs",
  "tomlctl/src/plan/emit.rs",
  "tomlctl/src/plan/check/surfaces.rs",
  "tomlctl/src/ui_capture.rs",
  "tomlctl/src/plan/critique.rs",
  "tomlctl/src/plan/page.rs",
]

[[deviations]]
what = "The shared `opening` starts after the design home and its documents are loaded, so those two statements stay in both `held_to` and `rules_quoted`"
why = "What it returns borrows from the home and the documents. Sharing only the grade and `area_passages` was the other way, and would have left the order of the steps written twice"
means = "one function for the opening of `held_to` and `rules_quoted`"

[[deviations]]
what = "`rules_quoted` now looks up the `firm` passages before the surface's area, as `held_to` does. A declaration with both a dead `firm` name and a dead passage of an area is still refused, but `plan critique read` names the `firm` one first"
why = "The two functions had opposite orders and one function has one"
means = "what every command prints is unchanged"

[[deviations]]
what = "`design check` no longer counts a listed entry that is a folder on the disk, such as a submodule, as a file. A glob in an area's `paths`, or in `tokens`, that matches only such an entry is now reported as matching nothing"
why = "The task's detail asks for `is_file` in the shared function, where `design check` tested `exists`"
means = "no command refuses anything it did not before"

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 41"
result = "pass"
```

## What changed

- `convert.rs`: `same_text` compares two texts folded to one line, without case.
- `design/mod.rs`: `literal` builds a regex written in the source, and `listed_on_disk` lists
  git's files that are on the disk. `Grade::parse` finds a grade by its word and `Grade` is
  ordered, least settled first. `DesignHome::graded` gives the area's grade and reason, or else
  the project's.
- `design/passages.rs`: `Miss::told` writes the name, the fault and the hint; each caller puts the
  source in front. `plain` folds with `one_line`.
- `design/looks.rs`: uses `one_line`, `literal` and `listed_on_disk`. Files are filtered once when
  listed, not at each use.
- `design/parts.rs`: `PartTable::only` takes the texts of the headed passages and gives the table
  or a `NoTable` reason. `read` is private.
- `plan/surface_brief.rs`: `opening` holds the steps the two readers share. `held_to` reads an
  area's passages through `area_passages`, so a dead one always names the area. `rank` is gone.
- `ui_capture.rs`: `command_or_refusal` refuses an unreadable config for `plan/critique.rs`,
  `plan/page.rs` and `plan/emit.rs`. `load_command` stays for `plan/view.rs`.
- `plan/emit.rs`, `plan/critique.rs`, `plan/page.rs`, `plan/check/surfaces.rs`: call the shared
  functions, with their own wording kept.

The second and third deviations are the only changes in behaviour I found beyond the wording the
task allows. No test covers either, and I confirmed them by reading only.
