Status: done — one parser reads a `precedent` entry, and `plan check` warns on a missing use word and on an `extend` outside the task's files

```toml run-note
files_touched = ["tomlctl/src/tasks/precedent.rs", "tomlctl/src/tasks/mod.rs", "tomlctl/src/plan/check.rs", "tomlctl/src/lib.rs", "tomlctl/tests/plan_check.rs", "tomlctl/tests/plan_lifecycle.rs", "tomlctl/tests/library_facade.rs", "claude/skills/tomlctl/references/plan-check.md", "claude/skills/tomlctl/references/tasks-write.md"]

[[deviations]]
what = "An entry opening `none found` counts as none found even without the colon straight after it, and use words are read in any letter case."
why = "Stored entries hold forms such as `none found for HTML output: <search>`, which mean the same thing. Reading only `none found:` would warn on them and could give a path out of the search text; it would match the design's form exactly."
means = ""

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 7"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-fail-fast -E 'test(tasks::precedent) or test(/^library_facade::precedent/) or test(/^plan_lifecycle::/) or test(/^plan_check::spec_no_precedent/)'"
result = "pass"
```

## What changed

- `tomlctl/src/tasks/precedent.rs` (new): `parse` gives an entry's use, path and symbol, and refuses
  nothing. The path also loses a trailing `:` or `;`, so `extend src/a.rs: <concern>` reads. After a use
  word the first word is taken as the path whatever it looks like, so `extend Makefile` works; without
  one it needs a slash or a file extension that holds a letter.
- `tomlctl/src/tasks/mod.rs`: declares the module.
- `tomlctl/src/lib.rs`: `tomlctl::precedent_path(entry) -> Option<&str>`, for glimpse.
- `tomlctl/src/plan/check.rs`: `rows_being_authored` holds the rule on which rows are checked, and
  `no_precedent_findings` and the new `precedent_use_findings` both use it. `plan/precedent-no-use` is one
  finding per row, quoting the entries; `plan/extend-outside-files` is one per entry. Both cover rows of
  any executor, since the plan asks for them on any spec with such an entry; `plan/spec-no-precedent`
  still covers only `lite` and `deep`. Its message now says calls, extends or follows, and its comment
  stays true when a scheduled fix names an owner.
- `tomlctl/tests/plan_check.rs`: four `precedent_use` cases, among them the old form staying silent on an
  approved plan. The clean case now uses `follow`, and the approved-plan-with-a-run fixture is a shared
  function.
- `tomlctl/tests/plan_lifecycle.rs`: the two fixture entries open with `extend`.
- `tomlctl/tests/library_facade.rs`: a case for `precedent_path`.
- `claude/skills/tomlctl/references/plan-check.md`: a row for each class.
- `claude/skills/tomlctl/references/tasks-write.md`: what a `precedent` entry takes.
