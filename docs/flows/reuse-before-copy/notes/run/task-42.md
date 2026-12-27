Status: done — the fix time, the stored folder and the refusals of `plan run duplicates` are corrected, and the three missing tests are in place

```toml run-note
files_touched = ["tomlctl/src/plan/duplicates.rs", "tomlctl/src/plan/run_duplicates.rs", "tomlctl/tests/plan_duplicates.rs"]

[[deviations]]
what = "a row whose `n` is missing, out of range or already answered is also checked for its other faults, and every unknown key is named, not only the first"
why = "the promise is every fault in one refusal, and either would still have cost a second round"
means = "gather the faults of the listed checks in `noted` and `settle` only"

[[reuse]]
need = "one stored form for the spellings of a folder"
found = "tomlctl/src/generated.rs canonical_path"
did = "called"

[[reuse]]
need = "refuse an absolute or `..` path"
found = "tomlctl/src/plan/claims.rs escapes"
did = "called"

[[reuse]]
need = "name every unknown key of a row and of a note entry"
found = "tomlctl/src/plan/run_look.rs check_keys and tomlctl/src/plan/run_note.rs strings"
did = "called"

[[reuse]]
need = "keep a read value or collect its fault"
found = ""
did = "new"

[[tangential]]
kind = "debt"
area = "tomlctl/src/plan"
summary = "`check_keys`, the refusal of an unknown key in a JSON row, is written four times: tomlctl/src/plan/run_look.rs:316, tomlctl/src/plan/request.rs:421, tomlctl/src/plan/records.rs:90 and tomlctl/src/plan/gate/record.rs:1512"
why = "the same message and rule are kept in step by hand, and each names only the first unknown key"
proposal = "keep one version, which returns every unknown key, and move the four callers to it"

[[tangential]]
kind = "debt"
area = "claude/skills/tomlctl/references/plan-duplicates.md"
summary = "the `--folder` row of `plan run duplicates` does not say that an absolute path or one with a `..` segment is refused, nor that the repository root is stored as `.`"
why = "the page is the flag's reference"
proposal = "add both to the Meaning cell of that row"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 42"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^plan_duplicates::/)'"
result = "pass"
```

## What changed

`tomlctl/src/plan/duplicates.rs`: with no minted row, `fix_time` gives 0 only when a recorded check
fixed nothing. A finished check with no recorded duplicates now has no fix time and no share. The
unused `check_s` parameter is gone.

`tomlctl/src/plan/run_duplicates.rs`:

- `folder_of` stores the canonical path, `.` for the repository root, and refuses an absolute path or
  one with a `..` segment, with the reason. The two earlier refusals keep their wording. `/` was
  refused as a missing folder and is now refused as absolute.
- `noted` and `settle` gather every fault instead of returning at the first, through a small private
  helper, `kept`. `check_keys` and `strings` each name one fault a call, so they are called once per
  key. A key that could not be read is not also reported as missing.
- `join` settles each row before it looks at the row's place. Faults of the rows' places now come with
  the other faults of the same row.
- Two limits remain: a `tasks` list with several entries that are not ids names the first, and a block
  with several unknown top-level keys names the first.

`tomlctl/tests/plan_duplicates.rs`: tests for each of these, and the three asked for: a note with a
`[[duplicates]]` array, a called-for fix that was not timed, and a folder tripped by both a check and a
review. The fix-time cases hold a launch and a gate round, so a fix time of 0 would print a share and
fail them. The four-findings closure of an existing test became the helper `open_copies`, which the new
folder test shares. All 23 tests of the file pass. They were not run against the code before the fix.
