Status: done — backlog check counts no evidence files for a row whose id names no folder, and one reader in evidence.rs serves list, show and check

```toml run-note
files_touched = ["tomlctl/src/backlog/evidence.rs", "tomlctl/src/backlog/query.rs", "tomlctl/src/backlog/check.rs"]

[[provides]]
symbol = "evidence::files_of"
path = "tomlctl/src/backlog/evidence.rs"
use = "the files of a backlog item's evidence folder by id, absent for an id that can name no folder"
changed = "backlog check now answers for such a row, with 0 evidence files, where it stopped with a validation error"

[[reuse]]
need = "read the files of an item's evidence folder, tolerating an id that names none"
found = "tomlctl/src/backlog/query.rs evidence_files"
did = "extended"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 197"
result = "pass"
```

## What changed

- `tomlctl/src/backlog/evidence.rs`: gained `files_of`, the reader that was `evidence_files` in query.rs.
- `tomlctl/src/backlog/query.rs`: its private reader is gone; `--has-evidence` and `backlog show` call `evidence::files_of`, with the same answers as before.
- `tomlctl/src/backlog/check.rs`: `evidence_count` is gone and the candidate's count comes from `evidence::files_of`. Added the test `a_row_whose_id_names_no_folder_does_not_stop_the_check`. The test `evidence_files_counts_the_directory_at_read_time` is renamed to `the_evidence_count_is_read_from_the_directory_at_call_time`, because its old name matched the pattern of the accept check that the reader stands in evidence.rs alone.

`evidence::dir_for` is unchanged, so it and `backlog evidence dir` still refuse such an id. plan/open.rs is untouched.
