Status: done — the link, selector and theme overlays measure their titles in terminal cells

```toml run-note
files_touched = ["glimpse/src/view/links.rs", "glimpse/src/view/selector.rs", "glimpse/src/view/themes.rs"]

[[reuse]]
need = "the width of a title in terminal cells"
found = "glimpse/src/view/mod.rs text_width"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 139"
result = "pass"
```

## What changed

`links.rs`, `selector.rs` and `themes.rs` each size their overlay by `text_width` of the title in place of its character count.

Request Q13 asked for two corrections, and both items (`c1` accept, `c2` means) were granted. The three titles are built from a link count, from `on` or `off`, and from the constant `TITLE`, so none can hold wide characters and no test can draw one. The second accept check now says the overlay tests still pass, and no test was added.
