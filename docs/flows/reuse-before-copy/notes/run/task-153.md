Status: done — `json set --dry-run` refuses a path the live write cannot set

```toml run-note
files_touched = ["tomlctl/src/json.rs", "tomlctl/tests/json.rs"]

[[reuse]]
need = "refuse in a rehearsal what the live set refuses"
found = "tomlctl/src/json.rs set_at_path_json"
did = "called"

[[reuse]]
need = "read the kind and message of a refused json call in a test"
found = "tomlctl/tests/json.rs refusal closure in json_dry_runs_refuse_a_sidecar_mismatch_as_the_live_write_does"
did = "extended"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 153"
result = "pass"
```

## What changed

- `tomlctl/src/json.rs`: `dry_run_set` reads the old value, then runs `set_at_path_json` over the in-memory document and returns its error before printing the preview. The document is dropped, so nothing is written.
- `tomlctl/tests/json.rs`: the refusal closure is now the `json_refusal` helper, used by the sidecar-mismatch test and by a new test covering an index past the end and a word as an index, each as the final and as an intermediate segment.

The two source edits were applied with a short Python replacement script rather than the Edit tool; it preserved line endings and each replaced text matched exactly once.
