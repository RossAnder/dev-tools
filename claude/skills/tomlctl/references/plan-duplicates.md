# tomlctl — plan duplicates reference

`plan run duplicates` stores what became of every duplicate a check or a survey named, a dropped one
included, as one `[[duplicates]]` row of `plan.toml` ([plan-store.md](plan-store.md)). It takes the
required `--slug` and the write bundle described in [plan.md](plan.md). `plan duplicates` prints the
figures drawn from those rows, and takes `--slug` and the read bundle.

## Contents

- [The block](#the-block)
- [`plan run duplicates`](#plan-run-duplicates)
- [`plan duplicates`](#plan-duplicates)

## The block

The note of a check or a survey holds one fenced block with the info string `toml duplicates`. It may
stand anywhere in the note outside another fence, and the first one is read.

```toml
[[duplicate]]
what = "parsing an ISO date"
copies = ["src/forms/date_field.rs:40", "src/import/rows.rs:112"]
home = "src/dates.rs"
class = "differs"
shipped = true
older = true
```

| Key | Meaning | Default |
|---|---|---|
| `what` | What is written more than once. | required |
| `copies` | Where each copy is, as `path:line`. | required, at least one |
| `home` | The one place it should live. | `""`, when none fits |
| `class` | `differs`, `rule-twice`, `passed-over` or `other`. What each means, and which one a copy takes, is in [shared-code.md](../../implement-engine/references/shared-code.md#which-copies-are-worth-a-fix), `Which copies are worth a fix`. | required |
| `shipped` | `false` when every copy is in tests, docs or prose. | required |
| `older` | `true` when one of the copies was there before the change that was checked. | required |
| `own` | `true` when the change that was checked wrote at least one of the copies, `false` when every copy was there before it. | unknown, never `false` |

A check that found no duplicate leaves an empty block. A note with no block is refused, since that is
not the same as no duplicates.

## `plan run duplicates`

Joins the note's block with the outcomes given and stores the result. It decides no outcome.

```bash
tomlctl plan run duplicates --slug <slug> --milestone <id> --source check --note <path> --ndjson <src>
tomlctl plan run duplicates --slug <slug> --milestone <id> --source survey --folder <path> --note <path> --ndjson <src>
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--milestone` | id | The milestone checked, or beside which the survey ran. An undeclared one is refused as in [`plan emit`](plan-engine.md#plan-emit). | required |
| `--source` | word | `check` for the milestone's duplicate check, `survey` for a survey of one folder. | required |
| `--folder` | path | The repo-relative folder surveyed. Required with `survey`, refused with `check`. An absolute path and one with a `..` segment are refused. Two spellings of one folder, such as `src/plan/` and `./src/plan`, are stored as one, and the repository root is stored as `.`. | none |
| `--note` | path | The repo-relative note holding the block. A missing note is `kind=not_found`, and one that resolves outside `docs/flows/<slug>/`, by a link or otherwise, is refused. | required |
| `--ndjson` | source | One row per duplicate in the keys below; `-` reads stdin, anything else a file (a `.toml` path is a [record file](write.md)). Leave it out when the block is empty. | none |

| Row key | Meaning | Default |
|---|---|---|
| `n` | The duplicate's place in the note, from 1. | required |
| `outcome` | `fixed`, `deferred`, `dropped` or `left`. | required |
| `tasks` | The ids of the tasks that fix it, each in the task store. Required with `fixed`. | `[]` |
| `item` | The backlog item that holds it. Required with `deferred`. | `""` |
| `why` | Why it was dropped or left. Required with `dropped` and `left`. | `""` |

Every duplicate needs exactly one outcome. A duplicate without one, a place the note does not have or
one given twice, an unknown key, a value outside its list and each missing key above are named together
in one `kind=validation` refusal, and nothing is stored.

The row is keyed on (`milestone`, `source`, `folder`), so recording the same check again replaces it. A
store holding one is stamped at least `13`, or at least `16` when a duplicate in it carries `own`.

Prints `{"ok":true,"milestone":"B","source":"check","found":4,"fixed":1,"deferred":1,"dropped":1,"left":1}`.

## `plan duplicates`

What a milestone's duplicate check found, what became of it, what it cost and what later reviews still
found, how large the milestone's change is, and the folders a larger cleanup is due for. Read-only.

```bash
tomlctl plan duplicates --slug <slug> [--milestone <id>] [--for human|digest]
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--milestone` | id | Only this milestone's figures. An undeclared one is refused as in [`plan emit`](plan-engine.md#plan-emit). The folders are the whole flow's either way. | every milestone |
| `--for` | word | `human` prints lines, `digest` one JSON object of the same facts. | `human` |

```text
Milestone B: 14 found, 4 fixed, 3 deferred, 7 dropped
Check 5 min, fixes 12 min, 11% of the time to the first gate
Later reviews: 1 more duplication finding on these files
+1,240 lines net, 6 new files, 41% of the added lines are tests

Heavy duplication: src/store (5 copies of older code)
```

A figure whose source is missing is said to be missing in the lines and `null` in the digest, never 0.
A missing `size` has no line.

When every duplicate of a milestone's check carries `own`, the first line also says how many of the
shipped ones are the milestone's own, as in `20 found, 7 its own in shipped code, 4 fixed, …`, and
`milestones[].duplicates.own` holds that count. With any duplicate lacking it, neither is given, and a
check that found no duplicate gives none either.

| Digest key | Holds | `null` when |
|---|---|---|
| `milestones[].id` | The milestone. | never |
| `milestones[].duplicates` | `{found, fixed, deferred, dropped, left}` of the milestone's `check` row. The lines name `left` only when there is one. | the milestone has no such row |
| `milestones[].check_s` | Seconds of the milestone's finished `duplicates:<id>` runs. | none finished |
| `milestones[].fix_s` | Seconds of the `implement:<id>` runs whose `tasks` hold a row the check minted, one whose add entry's reason opens `duplicates <id>: `; an abandoned run is left out. `0` when the check called for no fix. | such a row has no recorded run or its run is still open, no check is recorded, or the check's row counts a fix that no such row made |
| `milestones[].fix_shared` | `true` when one of those runs also held other rows, so the time is not the check's alone. | never |
| `milestones[].share_percent` | `check_s` and `fix_s` together, as a percentage of the time from the start of the milestone's first `implement:<id>` run to its first gate round. | any part of it is missing |
| `milestones[].later_findings` | Findings of the `duplication` lens on the files of the milestone's rows, from finished code reviews of the flow that cover one of its commits. Those refuted, superseded or marked the same as another are left out. | no finished code review covers the milestone |
| `milestones[].size` | `{added, deleted, net, new_files, deleted_files, test_percent}` of the distinct commits stamped on the milestone's rows, read from git on each call and stored nowhere. The first three count lines. A renamed file is neither new nor deleted, nor is one that one of the commits adds and another deletes. `test_percent` is the share of the added lines in files whose path holds `test` or `spec` in any letter case, never a Markdown file; Rust tests inside a source file are missed; it is `null` when no line was added. The lines name deleted files only when there are some. | no row carries a commit stamp, or git cannot read one of the commits |
| `due` | The folders a larger cleanup is due for, each `{folder, count, by}` with `milestone` when `by` is `check` or `run` when it is `review`. A folder tripped more than once is listed once, with its highest count. `.` is the repository root. | neither a check nor a finished code review is recorded |

A folder is due when either holds, counting only files directly in it:

- **A check**: at least six entries of its row are both `shipped` and `older`, and at least four of those
  have a copy in the folder. The check of a milestone whose `support` is `cleanup` trips nothing.
- **A code review**: at least four duplication findings of one finished run are in the folder, are `open`,
  carry no `same_as` and are not among the run's recorded picks. A search for copies alone trips nothing:
  a run with a `duplication` cell and no cell of a lens other than `duplication` and `doc-consolidation`,
  whatever `probe:` cells it has.

A folder stops being due once a run of step `survey:<folder>` exists that was not abandoned.
