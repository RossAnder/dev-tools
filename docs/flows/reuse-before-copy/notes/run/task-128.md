Status: done — a trailing slash on a config glob is ignored, and `plan check` asks the UI path globs through `PathGlobs::touches`

```toml run-note
files_touched = [
  "tomlctl/src/generated.rs",
  "tomlctl/src/ui_capture.rs",
  "tomlctl/src/plan/check.rs",
  "tomlctl/src/review/survey.rs",
  "tomlctl/tests/plan_check.rs",
]

[[provides]]
symbol = "generated::path_glob"
path = "tomlctl/src/generated.rs"
use = "parse one config glob over repo-relative paths"
changed = "a trailing `/` is ignored, so `src/gen/` matches the canonical `src/gen`, and `src/**/` now means `src/**`"

[[provides]]
symbol = "generated::PathGlobs"
path = "tomlctl/src/generated.rs"
use = "a config's path globs: `touches` for a row's entry, `is_match` for a known file's canonical path, `is_empty`"
changed = "`is_empty`, `is_match` and `Clone` are new; the error for a glob that does not parse quotes it as written, a leading `./` included"

[[provides]]
symbol = "ui_capture::load_paths"
path = "tomlctl/src/ui_capture.rs"
use = "the UI path globs of the capture config"
changed = "returns a `PathGlobs` in place of a bare `GlobSet`"

[[reuse]]
need = "match a row's file or folder entry against the UI path globs"
found = "tomlctl/src/generated.rs PathGlobs"
did = "extended"

[[tangential]]
kind = "debt"
area = "claude/skills/tomlctl/references/plan-check.md"
summary = "The `plan/ui-milestone-no-states` row says `files` match a `paths` glob; a folder entry that could hold a match now counts too. generated.md's `inputs` row likewise names only the ignored leading `./`, not the trailing `/`."
why = "The reference describes slightly less than the check does"
proposal = "Say in the class row that a folder entry which could hold a match counts, and in generated.md that a trailing `/` is ignored"

[[tangential]]
kind = "debt"
area = "tomlctl/src/gates_config.rs"
summary = "The `paths` parsing near line 354 builds its own GlobSet from `path_glob`, the loop `PathGlobs::new` holds"
why = "It is a second copy of building a config's path globs"
proposal = "Hold a `PathGlobs` there and ask its new `is_match` with the canonical path"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 128"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-fail-fast -E 'test(/^plan_check::check_ui/) + test(ui_accept_structural) + test(/^generated::/) + test(/^ui_capture::/) + test(/^config_fields::/) + test(/^gates_config::/) + test(/^concern_owners::/) + test(/^design::/) + test(/^review_survey::/)'"
result = "pass"
```

## What changed

- `tomlctl/src/generated.rs`: `path_glob` trims a trailing `/`. `PathGlobs::new` takes each glob's text from the parsed glob, so the trimming is written once. `PathGlobs` gains `is_empty` and `is_match`. The uncanonical-entry test covers the glob `src/gen/` with the entries `src/gen/` and `src/gen`.
- `tomlctl/src/ui_capture.rs`: `load_paths` builds its globs with `PathGlobs::new`.
- `tomlctl/src/plan/check.rs`: `ui_findings` and `ui_scope_findings` ask `touches` about each entry.
- `tomlctl/src/review/survey.rs`: holds a `PathGlobs` and asks `is_match` about the changed files git names.
- `tomlctl/tests/plan_check.rs`: the no-states test covers `web//App.vue`, `web/./App.vue` and the folder entry `web/`.

## What users will see

- Trimming reaches every config that reads its globs through `path_glob`: owners, the generated map, gates, the capture config and the design home. A glob such as `src/**/`, which matched no file before, now matches the files under `src`.
- Both UI findings now count a folder entry that could hold a UI file, as the owners and the generated map do. With a glob such as `**/*.vue`, any folder entry counts, and so does an entry with no extension that is not on disk, since it is read as a folder. So `plan/ui-milestone-no-states` and `plan/ui-accept-structural`, both warnings, may appear on rows where they did not before.

The hand-run tests passed, 127 of 127. The reproduce check is the gate's to run.
