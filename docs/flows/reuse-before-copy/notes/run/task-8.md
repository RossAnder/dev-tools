Status: done — a precedent link opens the file its entry names

```toml run-note
files_touched = ["glimpse/src/view/task_spec.rs"]

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 8"
result = "pass"
```

## What changed

`glimpse/src/view/task_spec.rs`: a Precedent link's target is now the path `tomlctl::precedent_path` gives, and an entry it names no path for gets no link. The drawn line and the link label remain the whole entry. Added the test `a_precedent_link_opens_the_file_its_entry_names`, covering an entry with a use word and a symbol, a bare path and `none found: rg -n retry src`.
