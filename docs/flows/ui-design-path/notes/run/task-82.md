Status: done — one helper of looks.rs tells a position inside `url(`, asked by both callers

```toml run-note
files_touched = ["tomlctl/src/design/looks.rs"]

[[reuse]]
need = "tell whether a position stands just inside url("
found = "tomlctl/src/design/looks.rs the url( tests of hex and Page::drop_comments"
did = "extended"

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 82"
result = "pass"
```

## What changed

`tomlctl/src/design/looks.rs`: a private `in_url` trims space, then one opening quote, then space, and compares the last four bytes with `url(` in any letter case. `hex` and `Page::drop_comments` both ask it. A unit test covers the upper-case, spaced and quoted forms for `hex`; the `drop_comments` case is covered by `an_unquoted_address_in_url_opens_no_comment`, which was already in the working tree with an inline form of the test when this run started.

What a report changes, compared with the committed code:

- A `#` address is no longer a colour after `URL(`, after `url( ` with space or a line break before the address or its quote, in any letter case.
- The test is on the four characters alone, as before, so a call whose name ends in `url`, such as `curl( #fff )`, now also reports no colour when space stands before the `#`.
- `//` just inside `url(` opens no line comment.
