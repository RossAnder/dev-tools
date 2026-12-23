Verdict: not as written; tasks 9, 12, 14 and 16 can be carried out, but 9 points stop or split the workers of tasks 10, 11, 13, 15, 17 and 18, and 1 claim about the tree is false.

```toml sources
read_at = "0f5da302a2a4502c2d8dc624ae134dfcbf22b042"
dirty = ["docs/flows/ui-design-path/design/records.md", ".claude/flows/ui-design-path/tasks.toml"]

[[source]]
path = "docs/flows/ui-design-path/design/records.md"
line = 6
claim = "The design home section gives no shape for the Choosing a part table"

[[source]]
path = "docs/flows/ui-design-path/design/records.md"
line = 54
claim = "The only mention of a directions directory is the patch path in the surface example"

[[source]]
path = "docs/flows/ui-design-path/design/records.md"
line = 67
claim = "The run directory table lists no directions, no today capture for planning, and no file recording a read"

[[source]]
path = ".claude/flows/ui-design-path/tasks.toml"
claim = "Task needs: 13, 14 and 15 need 10 and 12; 18 needs 15 and 16; 11 needs 9; no task creates check/surfaces.rs"

[[source]]
path = "tomlctl/src/repo_files.rs"
line = 38
claim = "tracked_files lists every tracked or unignored file, whatever its type"

[[source]]
path = "tomlctl/src/plan/next.rs"
line = 417
claim = "Existing run steps such as visual:<id> are keyed by milestone"

[[source]]
path = "tomlctl/src/plan/check.rs"
line = 1428
claim = "ui_findings also raises look-without-states and look-state-unknown, which task 14 does not mention"

[[source]]
path = "tomlctl/tests/plan_check.rs"
line = 1766
claim = "plan_check already holds tests, so task 14's filter matches tests before the change"

[[source]]
path = "tomlctl/tests/plan_next.rs"
claim = "Holds 28 tests today, so task 17's filter matches tests before the change"

[[source]]
path = "tomlctl/tests/plan_checkpoint.rs"
claim = "Holds 9 tests today, so task 17's filter matches tests before the change"

[[source]]
path = "tomlctl/src/plan/holders.rs"
line = 74
claim = "Task 9's premise on DECLARED_CONFIGS holds"

[[source]]
path = "tomlctl/src/tasks/schema.rs"
line = 30
claim = "SCHEMA_VERSION is 8"
```

## Unactionable points

1. **Task 10, the parts check has no table format.** "every file matching `parts` has its stem named there or is listed as internal, and every part its table names exists." Nothing in the view or the cited passages section says which column of the "Choosing a part" table holds the part name, whether the name is a stem or a path, or how a part is "listed as internal". `rg 'Choosing a part|internal'` over the flow's `design/` folder finds nothing. Task 13 reads the same table for the critic, so two workers would each invent a parser. Missing: the table's columns and the way an internal part is written.

2. **Task 11, what is scanned with no `--path`.** `--path` is optional, and the only limits given are "files git tracks or would track" and the `tokens` and `parts` skips. The named precedent lists every such file of any type (`tomlctl/src/repo_files.rs:38`), so Markdown (the design document included), JSON and Rust files holding a hex colour would be reported. The worker has to pick the file types or a default scope. Missing: which extensions count.

3. **Task 13, `--directions`.** "`--directions` prints the same for two or three directions and today's surface." Not settled: where each direction's capture and today's capture live during planning, what labels three or four candidates get (the critique block allows only `a`, `b` or `none`), whether `--round` and `--reading` apply, and the note path. The only hint is the `patch` path in the surface example (`records.md:54`). The run directory table (`records.md:67`) has no directions row, and its `before/` is the capture taken for the build.

4. **Task 15, the critic's argument strings belong to task 13, which it does not need.** `open` "prints the two critic argument strings". That object is `plan emit surface-args`, which task 13 adds in `emit.rs`, and contract C3 says the critic reads its assignment from that verb and nowhere else. Task 15 needs only 10 and 12, does not hold `emit.rs`, and its view does not show C3 or name `surface-args`. It could run before 13 and write a second version of the object. Also unsaid is whether a "string" is the command line to run or the JSON itself. Missing: a `needs` on 13, and which of the two is printed.

5. **Task 15, "round 2 with no read of round 1 on disk".** `read` is described only as parsing notes and printing an object, and the run directory table names no file for it. The worker must decide whether the round 1 critic notes count as the read, or whether `read` saves its result and where. The two choices refuse different cases, and this is the rule behind the round limit.

6. **Task 17, the key of the `before` run.** "while a surface with `replaces` has no before/ capture recorded by a finished `before:<id>` run". `<id>` may be the surface or the milestone. The sentence is about a surface, while every existing step of this form is keyed by milestone (`visual:<milestone>` at `next.rs:417`), and `look <id> round <n>` in the same paragraph uses the milestone. With several surfaces the two readings give different answers, and the orchestrator text written later must record the same key.

7. **Task 18, the looks list needs task 11.** The finished page holds "a list of looks written outside the tokens", which is what `tomlctl/src/design/looks.rs` of task 11 finds. Task 18 needs 15 and 16, which lead back to 10, 12 and 9 but never to 11. The module may not exist when 18 runs. Missing: a `needs` on 11.

8. **Task 18, the directions page has no source for its pictures or words.** "the directions side by side with today's screen in the same states, each with the critic's word". This is the gap of point 3 seen by a second worker: no path for the direction captures, none for today's screen before a build, and no name or format for the critic's note on directions, since the critique block and note name are defined for rounds of a build.

9. **Task 18, unproven look.** The detail asks for "light and dark by the reader's setting" and "pictures at their real size that open larger on a click". The one accept entry covers the finished page's contents, escaping and the absence of an http address. No look entry and no driving test would show the click or the theme working. The accept text does not cover `--kind directions` at all.

## False premises

1. **Task 14 lists `tomlctl/src/plan/check/surfaces.rs` as `edit`.** The file does not exist. `tomlctl/src/plan/check/` holds `case_collision.rs`, `generated_outputs.rs`, `git_index.rs` and `serves.rs`, and no other task in the plan lists the file, so no earlier task creates it. Every other new file in the milestone is marked "new, noted". The work itself is clear: create it as a submodule of `check.rs`.

## Check commands

Run:

| Task | Command | Result |
|---|---|---|
| 9, premise | `grep -q 'const DECLARED_CONFIGS' tomlctl/src/plan/holders.rs` | exit 0, holds |
| 12, accept 2 | `grep -Eq 'SCHEMA_VERSION: i64 = 8;' tomlctl/src/tasks/schema.rs` | exit 0, as a guard should |
| 14, premise | `grep -q 'plan/ui-controls-missing' tomlctl/src/plan/check.rs` | exit 0, holds |
| 18, precedent | `rg -n 'text/html\|<html' tomlctl/src glimpse/src` | exit 1, no hits, as claimed |

Not run, because each needs a build of the `it` test binary and its owner is the gate. Read against the source instead:

- **Task 14**, `test(/^plan_check::/)`, and **task 17**, `test(/^plan_next::/) | test(/^plan_checkpoint::/)`, are marked `forward` but cannot discriminate by name. They match 118, 28 and 9 existing tests, so they should pass today and would still pass if the worker added no test. A narrower prefix for the new tests, as tasks 13 and 16 have, would settle it.
- **Tasks 9, 10, 11, 12, 15 and 18** name test files that do not exist yet, and **tasks 13 and 16** name prefixes (`surface_`, `surface_args_`, `look_`) that no test function has today. Those filters match nothing before the change, so they do discriminate.

## Seen, not counted

- **Task 14** silences the ui-controls, ui-describe and ui-accept classes on a milestone with surfaces. It does not mention `plan/look-without-states` and `plan/look-state-unknown`, which `ui_findings` also raises (`check.rs:1428`). Left alone, a `run_by = "look"` accept entry on a surface row stays an error. That is workable, but the plan does not say it is meant.
- **Task 17**: after a `change` answer and before its rows are minted, the stated rule answers `look` again, so a session resuming at that moment is sent back to the user.

## Coverage

Tasks read: 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, each through its worker view and its file list. Task ids, needs, milestones and file lists of other tasks were read only to settle order and who creates a file.

Files read in full or in the parts the tasks rely on: `tomlctl/src/plan/` `check.rs`, `view.rs`, `emit.rs`, `next.rs`, `checkpoint.rs`, `stage.rs`, `run_note.rs`, `run_notes.rs`, `run_visual.rs`, `schema.rs`, `schema_request.rs`, `holders.rs`, `lane.rs`; `tomlctl/src/` `ui_capture.rs`, `sweep.rs`, `repo_files.rs`, `cli/types/mod.rs`; `tomlctl/tests/plan_request.rs` and `plan_check.rs`; `claude/skills/ui-capture/SKILL.md`; `.claude/gates.toml`. The design folder was searched for the terms in points 1 and 3, and `design/direction.md` was read in part beyond the Milestone B section.

Not checked: any behaviour that needs a build, and what milestone A will add. Task 15 relies on that milestone's capture check to say which states are unchanged; `tomlctl/src/capture/` does not exist yet. The other listed files (README, reference files, `add.rs`, `update.rs` and the rest) were checked for existence only.
