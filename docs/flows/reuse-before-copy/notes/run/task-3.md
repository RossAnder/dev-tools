Status: done — one `find_block` in run_note.rs serves the run note, the critic's note and the sources block

```toml run-note
files_touched = ["tomlctl/src/plan/run_note.rs", "tomlctl/src/plan/note_sources.rs", "tomlctl/src/plan/critique.rs"]

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 3"
result = "pass"
```

## What changed

- `run_note.rs`: `find_block` takes a `Placement` (`AfterFirstLine` or `Anywhere`); run notes keep the strict placement.
- `critique.rs`: passes `Placement::AfterFirstLine`.
- `note_sources.rs`: its own block finder is removed; it calls the shared one with `Placement::Anywhere` over every line of the note. Added a test that a sources block quoted inside a longer fence is not read.

Besides the quoted-block change, the shared finder also accepts a sources fence indented by up to three spaces or written with tildes, which the removed finder did not.
