Status: done — table cells on the finished page now use `overflow-wrap: break-word`, and the stored example is rewritten

```toml run-note
files_touched = ["tomlctl/src/plan/page.html", "claude/skills/ui-capture/fixtures/drive/plan-page.html"]

[[checks]]
command = "PLAN_PAGE_WRITE_EXAMPLE=1 cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(=plan_page::finished_page_is_the_stored_example)'"
result = "pass"

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 61"
result = "pass"
```

## What changed

- `tomlctl/src/plan/page.html`: in the `th, td` rule, `overflow-wrap: anywhere` became `overflow-wrap: break-word`. The `p, li` rule is unchanged.
- `claude/skills/ui-capture/fixtures/drive/plan-page.html`: rewritten by the test. Its diff is the same CSS line and the written-at time.

The narrow-window layout was not measured again here; the milestone's reproduce check covers it.
