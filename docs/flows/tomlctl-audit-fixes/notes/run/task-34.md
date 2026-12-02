Status: done — compact write-envelope test now asserts the header-field fallback and still asserts the lenient path.

```toml run-note
files_touched = ["tomlctl/src/output.rs"]

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-tests=fail -E 'test(=output::tests::compact_rows_shape_the_row_field_and_stay_lenient)'"
result = "pass"

[[checks]]
command = "rustfmt --edition 2024 --check < tomlctl/src/output.rs"
result = "pass"
```

## What changed

In `tomlctl/src/output.rs`, the test `compact_rows_shape_the_row_field_and_stay_lenient` now expects `--get added` on the write envelope to print the header value `B-1` with no warning. A second case uses `--get missing`, which neither the rows nor the header carry, and asserts the unshaped envelope plus the `--get path` warning. The fallback itself is correct for write envelopes and was not changed.
