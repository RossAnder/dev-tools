Status: done — the out-of-bounds message and the date doc are corrected; the owner-record entries are the orchestrator's by request Q19

```toml run-note
files_touched = ["tomlctl/src/convert.rs"]

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 234"
result = "pass"
```

## What changed

`tomlctl/src/convert.rs`:

- The parent-array out-of-bounds message of `set_at_path` now gives the array's length and suggests `tomlctl get <file> <parent>`.
- The `@date:` / `@datetime:` bullet in the doc of `parse_typed_value` says the value is passed as written and compared by `cmp_datetime`.
- The out-of-bounds test's doc comment names the corrected command, and the test asserts the message holds no `--path`.

`.claude/owners.toml` is unchanged by this task. Request Q19, item c1 (`detail`): granted. A plan worker may run no `owners` write verb, so the orchestrator corrects O94 and O126 and checks the entries of other findings whose task cites D22 at the drain, before the reproduce check.
