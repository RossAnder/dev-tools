Verdict: The worker view prints none of the three today beyond need ids (`tomlctl/src/plan/view.rs:860`) and path-matched owners (`view.rs:957`), but can read all three from disk at task start; for a need finished in the same launch, what it built is described only in its run note file, and tomlctl sets no size limit, while Claude Code shows about 30,000 characters inline.

```toml sources
read_at = "c22b7f47b59019b67466149b1f442633452c02d8"
dirty = []

[[source]]
path = "tomlctl/src/plan/view.rs"
line = 860
claim = "Needs prints as a list of ids only"

[[source]]
path = "tomlctl/src/plan/view.rs"
line = 944
claim = "owner_lines loads the owner store live and prints only entries touching the row's files"

[[source]]
path = "tomlctl/src/plan/view.rs"
line = 98
claim = "the worker view is printed through print_text, with no size limit of its own"

[[source]]
path = "tomlctl/src/concern_owners.rs"
line = 90
claim = "touched matches by owner path or path glob, never by concern"

[[source]]
path = "tomlctl/src/tasks/update.rs"
line = 627
claim = "an owns note reaches the owner store only for a done row that carries a commit"

[[source]]
path = "tomlctl/src/tasks/schema.rs"
line = 124
claim = "owned_concern reads the (owns: <concern>) form of a stored file note"

[[source]]
path = "tomlctl/src/plan/run_note.rs"
line = 28
claim = "the parsed fields of a run note; prose is not among them"

[[source]]
path = "tomlctl/src/plan/run_notes.rs"
line = 38
claim = "plan run notes copies each note's block into an attempt in plan.toml"

[[source]]
path = "tomlctl/src/plan/schema.rs"
line = 514
claim = "the fields an attempt stores"

[[source]]
path = "tomlctl/src/plan/task_check.rs"
line = 127
claim = "task-result.json holds the task's check outcomes under the run directory"

[[source]]
path = "claude/skills/implement-engine/references/drain.md"
line = 99
claim = "attempts are recorded at the drain, after the run has ended"

[[source]]
path = "claude/skills/implement-engine/references/finish.md"
line = 66
claim = "commits are stamped after the milestone commit"

[[source]]
path = "claude/workflows/implement-milestone.js"
line = 369
claim = "a dependent starts once every need has returned done, inside the same launch"

[[source]]
path = "claude/agents/plan-worker-lite.md"
line = 41
claim = "a worker writes its note before it sets its final status"

[[source]]
path = ".claude/owners.toml"
claim = "48 owner entries at the commit read"

[[source]]
url = "https://code.claude.com/docs/en/tools-reference"
claim = "successful Bash output is inline up to about 30,000 characters by default, then a saved file with a preview of up to 2,000"
```

## Answer

Where each fact lives when a dependent task starts:

| Fact | Need finished in this launch | Need drained earlier |
|---|---|---|
| Title, planned files, outcome, `status`, `agent` | `tasks.toml` | `tasks.toml` |
| Planned owner: a `(owns: <concern>)` file note | `tasks.toml` | same, and `.claude/owners.toml` once the commit is stamped |
| `Status:` summary, `files_touched`, deviations, new patterns, sources | **run note file only** | also `[[attempt]]` in `plan.toml` |
| Prose: new helpers, advice to later tasks | **run note file only** | **run note file only** |
| The code itself | working tree, uncommitted | tree, or git once committed |
| Check outcomes | `task-result.json` in the run directory | also the attempt |

- **Needs:** print title, `Status:` summary and files touched, read from the note file, which works in both columns.
- **Finished tasks' owners:** `owns:` notes of `done` rows in the milestone, from `tasks.toml` alone. A helper nobody planned as an owner is not there.
- **General helpers for new files:** the store is already loaded, but nothing marks an entry as general. Printing all 48 costs about 4,000 characters today.
- **Size:** no limit in tomlctl. Views now have a median of about 9,400 bytes and a maximum of about 44,000; 14 of 985 pass 30,000 characters.

## Findings

- **Library/API or file**: `tomlctl/src/plan/view.rs:860` `task_block`
- **Source**: `view.rs:527-612` (`worker`), `view.rs:854-883`; `claude/workflows/implement-milestone.js:369`; `claude/skills/implement-engine/references/drain.md:99`
- **Evidence-grade**: high
- **Finding**: The view names needs by id only, and a same-launch need's report exists only as its note file when the dependent starts.
- **Details**: The pool starts a dependent as soon as its needs return `done`, while `plan run notes` writes attempts only at the drain. Of 1,149 need edges stored in this repository, 967 join tasks of one milestone, so a view reading attempts alone would miss most cases. `run_note::parse` (`run_note.rs:75`) is already callable from the `plan` module.
- **Counter**: Wrong if something else records attempts during a run; `run_notes.rs` is the only writer found, and a milestone relaunched after a drain does have attempts for its earlier tasks.
- **Impact on plan / report**: Read the note file first. Treat a missing or malformed note as one line in the view: the Workflow accepts a `done` return with no note (`implement-milestone.js:304`).

- **Library/API or file**: `tomlctl/src/plan/run_note.rs:28` `RunNote`
- **Source**: `run_note.rs:28-41`; `plan/schema.rs:514-537`; `docs/flows/ui-design-path/notes/run/task-20.md`
- **Evidence-grade**: high
- **Finding**: No structured field says which functions, rules or helpers a task added; that is only in the note's prose, permanently.
- **Details**: The block has `files_touched`, `deviations`, `tangential`, `checks`, `sources`, `new_patterns` (interface parts) and `handover`. Task 20's note has a prose section "For the tasks that call it", which its attempt does not hold. Notes have a median of about 2,200 bytes and a maximum of 12,337; attempt summaries have a median of 96 characters and a maximum of 260.
- **Counter**: Wrong if names can be taken reliably from the working tree instead; a diff would show them, but the milestone's edits are uncommitted together, so a shared file does not say which task added what.
- **Impact on plan / report**: Naming what a need built takes a new optional block key, or printing the need's prose under a cap. The parser reads an unknown key as malformed, so a new key needs the parser, both worker bodies and the installed binary to move together.

- **Library/API or file**: `tomlctl/src/tasks/update.rs:627` `stamped_owners`
- **Source**: `update.rs:624-664`; `tasks/schema.rs:124`; `claude/skills/implement-engine/references/finish.md:66`
- **Evidence-grade**: high
- **Finding**: An owner built in a milestone reaches `.claude/owners.toml` only after the milestone commit, yet its declaration is in `tasks.toml` from planning on.
- **Details**: `stamped_owners` returns nothing unless the row is `done` with a commit. The view already holds the whole task store, so it can list the `owned_concern` of each `done` row's file notes with no new storage. Only 42 `owns:` notes exist across 985 stored tasks, so coverage depends on planners writing them.
- **Counter**: Wrong if a review fix's owner matters here: that comes from the finding, through `review reconcile` (`review/reconcile.rs:123`), not from a file note.
- **Impact on plan / report**: Same-milestone owners can be printed from the store alone. Owners a worker creates unplanned need the note.

- **Library/API or file**: `tomlctl/src/concern_owners.rs:90` `touched`
- **Source**: `view.rs:944-961`; `tomlctl owners list --touching tomlctl/src/plan/new_helper.rs` returned `"owners": []`
- **Evidence-grade**: high
- **Finding**: A new file sees an owner only when the entry's owner path or a path glob already covers it.
- **Details**: Two other made-up new paths also returned none, though the store holds general entries such as "folding text to one line" (`tomlctl/src/convert.rs`). A planned new file can match, because stamping adds the files of dependent rows as globs. An entry has `id`, `concern`, `owner`, `paths`, `source` and `added`, with no mark for "general".
- **Counter**: Wrong if general helpers were given broad globs in `paths`; none of the three probes met one, but not every path was tried.
- **Impact on plan / report**: Choose a rule for "general": a new key, a broad glob, the owner's crate, or the whole list for tasks with a `(new)` file. The whole list is cheap now and grows with the store.

- **Library/API or file**: `tomlctl/src/plan/view.rs:98` `run`
- **Source**: `tomlctl/src/output.rs:1370` `cap_text`; https://code.claude.com/docs/en/tools-reference (fetched 2026-12-27); `tomlctl plan view --for worker` run over 985 stored tasks with tomlctl 0.35.0
- **Evidence-grade**: high
- **Finding**: The only limit on the view is the harness's inline limit on Bash output, about 30,000 characters by default.
- **Details**: `cap_text` cuts only when the caller passes `--max-chars`, and the Workflow's command does not. Past the limit the worker gets a file path and a preview of up to 2,000 characters; the worker bodies tell it to read that file whole (`claude/agents/plan-worker-lite.md:34`). View sizes: median 9,401 bytes, 90th percentile 17,184, maximum 44,241.
- **Counter**: Wrong if a user sets `bashOutputMaxChars`, which the page says goes up to 128,000; neither settings file checked here sets it. Views of finished flows were measured as they print today, not as they printed at launch.
- **Impact on plan / report**: Most views have room. Cap each need's entry and the number of needs (mean 1.2 per task, 90th percentile 3, maximum 17), and name the note path for the rest.

Coverage: read `drain.md` and the worker procedure in full; `view.rs` from the top through `spec_block`, with part of `surface_block`; the non-test code of `concern_owners.rs` up to its entry parsing; `run_notes.rs` to line 260; the types and head of `run_note.rs`; and the pool part of `implement-milestone.js`. Ran the view over every stored task and counted need edges, `owns:` notes, note sizes and attempts. No build or test was run. Ruled out: attempts as the only source for needs, since they arrive at the drain.
Searched: one web search on the Bash output limit, then the official tools reference (fetched 2026-12-27, no page date seen). Context7 was not queried, since the search returned the official page. One third-party page in the results gave 10,000 as the default, against the official 30,000.
