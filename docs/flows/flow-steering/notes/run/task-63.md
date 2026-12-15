Status: done — optional-field list and the seen/edit table rows updated in output-options.md

```toml run-note
files_touched = ["claude/skills/tomlctl/references/output-options.md"]

[[deviations]]
what = "The optional-field list also names `candidates`"
why = "OPTIONAL_FIELDS in tomlctl/src/output/template.rs, as task 42 left it, includes `candidates`; the finding's list predates that"
means = "the finding's proposed list"

[[checks]]
command = "tomlctl plan task-check --slug flow-steering --task 63"
result = "pass"
```

## What changed

`claude/skills/tomlctl/references/output-options.md`: the optional-field list now matches OPTIONAL_FIELDS (adds `candidates`, `need`, `problem`, `proposal`, `settled_by`, `value`, `waits_on`; drops `context`). Added the `backlog seen` and `backlog edit` rows after `backlog add-many`.
