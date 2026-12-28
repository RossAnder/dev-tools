Status: done — the worker view lists recorded owners once per file, those directly in a `src` folder first

```toml run-note
files_touched = ["tomlctl/src/concern_owners.rs", "tomlctl/src/plan/view/usable.rs", "tomlctl/tests/plan_view.rs", "claude/skills/tomlctl/references/owners.md", "claude/skills/tomlctl/references/plan.md"]

[[deviations]]
what = "The concerns are gathered by owner in `near`, not in usable.rs as the decision's last lines suggest"
why = "The order, the Markdown rule and the grouping all work on the owner's folded path; grouping in usable.rs would have to fold it again. usable.rs keeps the limit, the joining and the line length."
means = ""

[[deviations]]
what = "A single concern longer than a line is printed whole on its own line, and the last line counts only the files past the forty, not the Markdown pages left out"
why = "The decision says no concern is cut, and the pages are left out on purpose rather than for want of room"
means = ""

[[provides]]
symbol = "concern_owners::near"
path = "tomlctl/src/concern_owners.rs"
use = "the recorded owners that do not touch some files, one `NearOwner` per owner path with its concerns, in the order a worker is shown them"
changed = "returns `NearOwner` groups instead of entries, puts owners directly in a `src` folder first, and leaves out Markdown pages of other top-level folders"

[[reuse]]
need = "compare two paths with letter case folded"
found = "tomlctl/src/generated.rs path_key"
did = "called"

[[reuse]]
need = "order owners by nearness"
found = "tomlctl/src/concern_owners.rs near"
did = "extended"

[[reuse]]
need = "join texts into lines of at most a given length without cutting one"
found = ""
did = "new"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 242"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-fail-fast -E 'test(/^concern_owners::/) or test(/^plan_view::(usable|owner_lines)/)'"
result = "pass"
```

## What changed

- `tomlctl/src/concern_owners.rs`: `near` gathers the entries by owner path, sorts owners lying
  directly in a `src` folder first and the rest by shared folders, newest first among equals, and
  leaves out a Markdown page unless one of the task's files shares its top-level folder. A page at
  the repository root is shown only to a task that holds another file at the root. Its tests cover the
  order, the grouping and the Markdown rule.
- `tomlctl/src/plan/view/usable.rs`: prints each file's concerns joined with `; `, carried on in a
  further entry for the same file when they pass 200 characters. The limit of forty and the last
  line, now `<n> more files, listed by ...`, count files.
- `tomlctl/tests/plan_view.rs`: the limit test counts files and covers joined concerns and a page
  left out; a new test covers concerns carried on uncut.
- `owners.md` and `plan.md`: the reader paragraphs say the same. `plan.md` keeps its 533 lines.

The view of task 205, printed with the rebuilt binary, now opens with the files at the root of
`tomlctl/src` and leaves out 41 files; the review finding counted 183 entries left out before.

The milestone's reproduce check belongs to the gate and was not run here.
