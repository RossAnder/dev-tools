Status: done — gate-list --after-round carries nothing when a milestone files entry is a directory; reproduce units and generator outputs match through the ownership rule

```toml run-note
files_touched = ["tomlctl/src/plan/emit.rs", "tomlctl/src/generated.rs", "tomlctl/tests/plan_emit.rs"]

[[deviations]]
what = "generated::missing_outputs now counts an output as held when any files entry owns it (claims::owns_folded), so a folder entry above a generator output holds it"
why = "generated.rs is in this task's files but the action names no edit there; the one files-against-path match it holds is missing_outputs, and routing it through the ownership rule follows the folder-owns-what-is-under-it decision. Alternatives: leave generated.rs untouched (a folder entry would still be reported as missing a generator output it owns), or also make generated::touched match a folder entry against input globs (needs glob-prefix reasoning globset does not offer, so left as is)"
means = ""

[[tangential]]
kind = "debt"
area = "tomlctl/src/generated.rs"
summary = "generated::touched matches generator input globs against files entries exactly, so a folder entry that holds a generator input does not pull in that generator's check or outputs"
why = "a milestone whose only claim on a generator input is a folder entry gets no generator check in gate-list and no output requirement in plan check"

[[checks]]
command = "cargo clippy --manifest-path tomlctl/Cargo.toml --all-targets"
result = "pass"

[[checks]]
command = "rustfmt --edition 2024 --check tomlctl/src/plan/emit.rs tomlctl/src/generated.rs tomlctl/tests/plan_emit.rs"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^plan_emit::carry_folder_entry_/)'"
result = "not-run"
```

## What changed

- `tomlctl/src/plan/emit.rs`: `whitespace_round` returns no round to carry when any of the milestone's `files` entries is a directory under the repo root (`Path::is_dir`), checked before any digest comparison. A directory reads as deleted in every round, so without this a folder entry looked unchanged. Plans with no folder entry take the same path as before. In `reproduce_units` with `--since-launch`, a unit counts as edited when any dispatched entry and any of the row's entries overlap under `claims::overlaps`, replacing the exact `contains` test.
- `tomlctl/src/generated.rs`: `missing_outputs` holds an output when a files entry owns it with case folded (`claims::owns_folded`), which keeps the earlier case-variant behaviour and adds folder entries. Unit test `a_folder_entry_holds_the_outputs_beneath_it` added.
- `tomlctl/tests/plan_emit.rs`: `carry_folder_entry_keeps_the_full_list_when_a_file_beneath_it_changed` seeds a round whose tree records the folder entry (`pkg` and `pkg/`) as deleted, changes a file beneath it, and asserts the full list, no `carried` and `narrowed = false`.

The accept check builds and is the gate's (`Run by: gate`, covered by the full suite), so it was not run here. No reproduce-units integration case was added for the overlap change; the existing since-launch test covers the exact-entry path.
