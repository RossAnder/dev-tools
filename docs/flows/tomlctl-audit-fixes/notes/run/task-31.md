Status: done — generated::touched now counts a folder entry that could hold an input-glob match

```toml run-note
files_touched = ["tomlctl/src/generated.rs"]

[[deviations]]
what = "Generator keeps its input globs as written (private input_globs field) and a new folder_holds walks them segment by segment: owns_folded over the glob's literal head, then each deeper entry segment against the glob's segment at that depth, with ** admitting anything beneath"
why = "a GlobSet cannot answer 'could some path under this folder match'; the alternatives were matching a synthetic probe path under the folder (wrong for patterns like *.yaml one level down) or treating any folder above the first literal segment as touching (too wide for api/*.yaml vs api/v1)"
means = "detail left the edit open"

[[tangential]]
kind = "annoyance"
area = "tomlctl/src/plan/check/generated_outputs.rs"
summary = "plan/generated-output-unheld lists the row's inputs by generator.inputs.is_match, so a row touched only through a folder entry gets a detail reading 'edits , an input of generator'"
why = "the finding now fires for folder entries, and its detail should name the folder entry instead of an empty list"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-tests=fail -E 'test(/generated::tests::folder_entry_/)'"
result = "pass"

[[checks]]
command = "cargo clippy --manifest-path tomlctl/Cargo.toml"
result = "pass"

[[checks]]
command = "rustfmt --edition 2024 --check tomlctl/src/generated.rs"
result = "pass"
```

## What changed

`tomlctl/src/generated.rs`:

- The file already carried an uncommitted edit from an earlier task (`missing_outputs` using `owns_folded`, and its folder test); it was kept as found.
- `Generator` gains a private `input_globs` field, the `inputs` globs less a leading `./`, filled in `parse`.
- `touched` keeps the exact `is_match` for every entry and adds `folder_holds(entry, glob)`. An entry is a folder only when it owns a path the glob could match, by `owns_folded`, never by checking the disk: an entry at or above the glob's literal head touches it (unless it equals a whole literal glob, which is the file itself and already matched), and an entry below the head must fit the glob's segments at each depth, with `**` taking anything beneath. An empty or `.` entry owns nothing, as `claims::owns` rules.
- Since `outputs_of`, `plan emit gate-list` and `plan check` all go through `touched`, a folder entry above an input now adds the generator's check and requires its outputs.
- Three tests, `folder_entry_above_an_input_touches_its_generator`, `folder_entry_beside_an_input_does_not_touch_its_generator` and `folder_entry_rule_leaves_a_file_entry_as_before`, cover literal and glob inputs (`schema/**/*.json`, `api/*.yaml`), case variants, siblings and prefix look-alikes (`sr`, `src2`, `schemas`).

Brace alternations that contain a `/` (`{a/b,c}`) are split at the slash by the segment walk and may answer wrong for a folder entry; no generator config in this repo uses one.
