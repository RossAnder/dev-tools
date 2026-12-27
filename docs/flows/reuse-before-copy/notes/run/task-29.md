Status: done — the four note block readers give the shared one-line TOML reason, and blank required keys go through `run_note::require`

```toml run-note
files_touched = [
  "tomlctl/src/plan/run_duplicates.rs",
  "tomlctl/src/plan/run_note.rs",
  "tomlctl/src/plan/critique.rs",
  "tomlctl/src/plan/note_sources.rs",
]

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 29"
result = "pass"
```

## What changed

- `run_note.rs`: `read_block` parses with `io::parse_toml_reason`; `require` is `pub(super)`; the blank `claim` refusal in `source` goes through it, with the same message.
- `run_duplicates.rs`: `read_block` parses with `parse_toml_reason`; the blank `what` refusal goes through `run_note::require`.
- `critique.rs`: `parse_block` parses with `parse_toml_reason`.
- `note_sources.rs`: `block_sources` parses with `parse_toml_reason`, so its message is now one line.

Each message keeps its opening; what follows it is now the shared reason, with the line counted from the start of the block.
