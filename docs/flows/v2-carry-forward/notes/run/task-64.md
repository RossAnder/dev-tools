Status: done — git's ls-tree listing has one reader, and the gate modules encode hex with `hex_lower`

```toml run-note
files_touched = ["tomlctl/src/git_stdin.rs", "tomlctl/src/gate/run_list.rs", "tomlctl/src/review/survey.rs", "tomlctl/src/gate/base.rs", "tomlctl/src/gate/run.rs"]

[[provides]]
symbol = "git_stdin::tree_entries"
path = "tomlctl/src/git_stdin.rs"
use = "the mode, blob id and path of each entry of an `ls-tree -r -z` listing"
changed = ""
owns = "reading git's ls-tree listing"

[[reuse]]
need = "take a git ls-tree listing apart"
found = "tomlctl/src/git_stdin.rs numstat_files, the nearest reader, for a different format"
did = "followed"

[[reuse]]
need = "encode bytes as lowercase hex"
found = "tomlctl/src/integrity.rs hex_lower"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 64"
result = "pass"
```

## What changed

- `tomlctl/src/git_stdin.rs`: added `TreeEntry` and `tree_entries`, and named `ls-tree` in the module doc.
- `tomlctl/src/gate/run_list.rs`: `head_blobs` uses the reader and still gives up on an unreadable entry; the local `hex` is gone and its callers use `hex_lower`.
- `tomlctl/src/review/survey.rs`: `read_tree` uses the reader and still passes over an unreadable entry and keeps only `100` modes.
- `tomlctl/src/gate/base.rs`, `tomlctl/src/gate/run.rs`: the inline encoders call `hex_lower`; the folder and job names are the same bytes.
- `tomlctl/src/integrity.rs`: no edit needed, since `hex_lower` served as it stood.

What a present user sees changed: nothing with the listings git prints. The one difference is for an entry git does not produce, with a tab but fewer than three fields before it: `head_blobs` used to take its last field as the id and now gives up.

`review/bounds.rs` also runs `ls-tree`, with `--name-only`, so it has no entry to take apart and was left alone.
