Status: done — one rule in plan/authored.rs decides which design file may be read, for the listing, the digest, a citation and a review edit

```toml run-note
files_touched = [
  "tomlctl/src/plan/authored.rs",
  "tomlctl/src/plan/check.rs",
  "tomlctl/src/plan/target.rs",
  "tomlctl/src/review/apply.rs",
]

[[deviations]]
what = "the rule is two functions, `design_id` for how a path is spelt and `design_file`, which calls it, for where the path leads"
why = "a review target is parsed without a flow or a file system, so `target::parse` can use only the spelling half; one function would have left it with a rule of its own"
means = "one function in plan/authored.rs holds the rule"

[[deviations]]
what = "`check::design_path` became `plan::target::design_path`, a one-line wrapper that finds the anchor and calls `design_file`"
why = "`store::authored_anchor` is private to `plan`, and review/apply.rs needs the path; the wrapper saves three callers from pairing the anchor with the rule themselves"
means = "extend tomlctl/src/plan/check.rs::design_path"

[[provides]]
symbol = "plan::authored::design_file"
path = "tomlctl/src/plan/authored.rs"
use = "the real path of a design file that may be read, given the flow's anchor; never asks for the process root"
changed = ""

[[provides]]
symbol = "plan::authored::design_id"
path = "tomlctl/src/plan/authored.rs"
use = "whether a path is spelt as a design file, and its id, without touching the file system"
changed = ""

[[provides]]
symbol = "plan::target::design_path"
path = "tomlctl/src/plan/target.rs"
use = "the real path of a design file for a caller that has a process root set"
changed = "replaces `check::design_path`; a path with an empty or `.` part, a backslash or a colon is now refused, and so is a folder named like `x.md`"

[[provides]]
symbol = "plan::authored::design_files"
path = "tomlctl/src/plan/authored.rs"
use = "every design path below a flow's `design/`, entering no linked folder below it"
changed = "leaves out a name holding a backslash or a colon, which no reader takes"

[[provides]]
symbol = "authored_list, authored_read, authored_paths"
path = "tomlctl/src/lib.rs"
use = "list and read a flow's authored files"
changed = "a design file linked to elsewhere in the flow, such as a note, is no longer listed or read; a design link that loops is left out where it failed the whole listing; `authored_paths` no longer carries a folder named like a note"

[[reuse]]
need = "one rule for which design file may be read"
found = "tomlctl/src/plan/check.rs design_path, tomlctl/src/plan/authored.rs classify and resolve"
did = "extended"

[[reuse]]
need = "one reader of a folder for md_names and design_files"
found = "tomlctl/src/plan/authored.rs md_names and design_files, each with its own loop"
did = "extended"

[[reuse]]
need = "the anchor a link below the repository root cannot move"
found = "tomlctl/src/plan/store.rs authored_anchor"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 205"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(malformed_targets_are_refused) | test(/^plan::authored::/) | test(/^plan_check::a_design_/) | test(a_citation_that_leaves_design)'"
result = "pass"
```

## What changed

- `plan/authored.rs`: `design_id` holds the spelling rule and `design_file` resolves links and then checks that the real path is a file inside the flow's own `design/`. The listing and the read go through it for design files. `read_folder` is the one reader of a folder, and it keeps folders apart from files, so a folder named like `x.md` is not listed in `design/` or any `notes/` folder.
- `plan/check.rs`: its own path rule is gone, and a citation is read through `target::design_path`.
- `plan/target.rs`: parsing a `design/` target asks `design_id`, and the digest reads through `design_path`. The words of the refusal are unchanged.
- `review/apply.rs`: calls the moved `design_path`.

## What a present user sees changed

- glimpse no longer lists a design file that links to somewhere else in the flow. A citation already refused it.
- A citation or a review target written `design/a//x.md`, `design/./x.md`, or with a backslash or colon, no longer resolves. A search of the stored flows and their documents found no such citation.
- The plan digest no longer fails when a link named like `x.md` leads to a folder; the link is left out.
- `design/.md` is refused as a review target when it is parsed, not later.

## Left as it was

A folder below `design/` that links to another folder below `design/` is still not entered by the listing or the digest, and glimpse's read still refuses a path through it with its present words. A citation through such a folder still resolves, since the real path is inside `design/`. The file itself is listed under its real path. Entering linked folders would list files twice and could loop; refusing the citation would take away something that works.

## Security

The rule decides what can be copied into a worker's prompt. It takes less than each of the rules it replaces, except that the listing now skips a design link it cannot resolve instead of failing. Links are resolved before the containment check, and the anchor is still the real repository root joined with the flow's path. The new test covers a design link to another design file, to a note, to a file outside the flow, to a folder and to itself, and asserts that the listing, the read, the digest, the citation and the review edit's path all answer alike.
