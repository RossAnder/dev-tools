Status: done — a test now pins that `--lens +<id>` refuses a lens above the run's depth

```toml run-note
files_touched = ["tomlctl/tests/review_catalogue.rs"]

[[reuse]]
need = "run a refused `--lens +idioms` edit on a standard run and read its stderr"
found = "tomlctl/tests/review_catalogue.rs a_deprecated_lens_edit_is_named_as_deprecated"
did = "extended"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 120"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^review_catalogue::(a_lens_edit_above|a_deprecated_lens_edit)/)'"
result = "pass"
```

## What changed

`tomlctl/tests/review_catalogue.rs`: the setup of `a_deprecated_lens_edit_is_named_as_deprecated` moved into
`refused_idioms_edit`, which takes the change that makes the `idioms` lens unusable and returns the refusal's
stderr. That test calls it, with its assertion unchanged. The new `a_lens_edit_above_the_run_depth_is_refused`
calls it with `apply_when = { min_depth = "deep" }` and asserts the depth message.

That dropping the `check_depth` call would fail the new test was not tried, since it means editing a file
outside this task.
