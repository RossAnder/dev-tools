Verdict: not quite as written; 13 of the 16 tasks can be carried out, and 3 points in tasks 2, 6 and 12 stop or mislead a worker, with 2 false premises in tasks 1 and 10

```toml sources
read_at = "c22b7f47b59019b67466149b1f442633452c02d8"
dirty = []

[[source]]
path = "claude/skills/implement-engine/references/gate.md"
line = 135
claim = "A row minted after a gate is stopped on purpose has the reason `gate <id> stopped: <why>`, and the stopped run is left unrecorded"

[[source]]
path = "tomlctl/src/plan/next.rs"
line = 520
claim = "several_tasks leaves out every row whose reason opens `gate `, the stopped form included"

[[source]]
path = "tomlctl/src/plan/next.rs"
line = 316
claim = "duplicates is named only when no gate round is recorded and several_tasks holds"

[[source]]
path = "tomlctl/src/plan/next.rs"
line = 255
claim = "The reproduce rule reads only `gate <id> round `, not the stopped form"

[[source]]
path = "tomlctl/src/review/bounds.rs"
line = 85
claim = "coverage answers for all finished runs together"

[[source]]
path = "tomlctl/src/review/runs.rs"
line = 407
claim = "The second present caller of bounds::coverage"

[[source]]
path = "tomlctl/src/plan/checkpoint.rs"
line = 162
claim = "The first present caller of bounds::coverage"

[[source]]
path = "tomlctl/src/plan/mod.rs"
line = 5
claim = "Submodules are private unless marked pub(crate), as claims, progress, schema and store are; holders and request are private"

[[source]]
path = "tomlctl/src/tasks/update.rs"
line = 278
claim = "tasks/update.rs reaches the plan group only through a pub(crate) module"

[[source]]
path = "tomlctl/src/plan/view.rs"
line = 944
claim = "owner_lines prints a concern whole; the view has no helper that cuts long text"

[[source]]
path = "tomlctl/src/convert.rs"
line = 24
claim = "one_line folds whitespace and shortens nothing"

[[source]]
path = "tomlctl/src/output/template.rs"
line = 197
claim = "truncate_text is an existing helper that cuts text to a length"

[[source]]
path = "claude/skills/tomlctl/references/plan.md"
line = 315
claim = "plan.md links its own section as `#check-classes`, not `plan.md#check-classes`"

[[source]]
path = "tomlctl/src/plan/note_sources.rs"
line = 81
claim = "The second find_block takes the first `toml sources` fence anywhere"

[[source]]
path = "tomlctl/src/plan/run_note.rs"
line = 173
claim = "The kept find_block skips other fences, and an unclosed one swallows the rest of the note"
```

## Unactionable points

1. **Task 2, "Every reason it does not know is a planned row."** The task lists the forms origin.rs holds: "a gate, reproduce, visual or look fix row with its round, a base fix row, a duplicate-check fix row, and a cleanup row". A further form is in use and is not listed: `gate <id> stopped: <why>`, which has no round (`claude/skills/implement-engine/references/gate.md:135`).
   - Today `several_tasks` leaves such a row out, because it matches on `gate ` alone (`tomlctl/src/plan/next.rs:520`). By the task's text it becomes a planned row and is counted. The stopped run is left unrecorded, so no gate round exists and the `duplicates` rule can still fire (`next.rs:316`). A one-task milestone would then gain a duplicate check, which the task's outcome forbids.
   - Treating it as an ordinary gate fix row is not safe either: the reproduce rule and `next_round_rows` match only `gate <id> round `, and their behaviour is to stay as it is.
   - Missing: that this form exists, that `several_tasks` leaves it out, and that the round-based rules do not see it.

2. **Task 6, "give it a form that answers per run and have the present callers use that".** `bounds::coverage` has two present callers: `tomlctl/src/plan/checkpoint.rs:162`, which the task holds, and `tomlctl/src/review/runs.rs:407`, which it does not.
   - Missing: either `tomlctl/src/review/runs.rs` in the task's files, or a statement that `coverage` keeps its signature as a union over the per-run form, so that its callers need no edit.

3. **Task 12 with task 2, "`tasks update` ... on a joined cleanup row is refused" by what origin.rs says.** The check sits in `tomlctl/src/tasks/update.rs`, outside the `plan` module. A plain `mod origin;` in `tomlctl/src/plan/mod.rs` cannot be reached from there; only `pub(crate)` modules can, such as `progress` (`update.rs:278`). Task 2 creates the module and is not told that a caller outside `plan` is coming. Task 12 holds neither `plan/mod.rs` nor `origin.rs`, and the plan modules it does hold, `holders` and `request`, are private too.
   - Missing: a line in task 2 making `origin` and the joined-cleanup question `pub(crate)`, or `plan/mod.rs` and `origin.rs` in task 12's files.

## False premises

1. **Task 10, "cutting long text with the helper the view already uses for that or `one_line`".** `tomlctl/src/plan/view.rs` has no helper that cuts text: its two `truncate` calls only trim trailing space from the whole output (lines 191 and 609). `one_line` folds whitespace and shortens nothing (`tomlctl/src/convert.rs:24`). `truncate_text` in `tomlctl/src/output/template.rs:197` does cut. The task gives no length to cut to either.

2. **Task 1, "Links to repoint: `plan.md#check-classes` in plan.md's own body".** Minor. The link there is `[plan classes](#check-classes)` (`claude/skills/tomlctl/references/plan.md:315`). The task's second accept check searches for `plan\.md#check-classes`, so it passes with that link left dead, and the link test checks that paths exist, not anchors.

## Check commands

Run from the repository root. Each fails only because its change is not made yet, so each discriminates.

| Task | Command | Result |
|---|---|---|
| 1 | first accept check (`plan/brief-missing` row on plan-check.md and gone from plan.md) | exit 2, `plan-check.md: No such file or directory`; plan.md holds the row once |
| 1 | `! grep -rn 'plan\.md#check-classes' claude CLAUDE.md` | exit 1; generated.md:53, plan-engine.md:8, flow-contract-task-store/SKILL.md:242 |
| 2 | `! grep -rn 'fn instant(' tomlctl/src/plan` | five hits: checkpoint.rs:482, next.rs:555, run_report.rs:172, lane.rs:324, gate/list.rs:1289 |
| 2 | second accept check (no reason scan in the four files) | eight hits: next.rs:393, 428, 523, 550; checkpoint.rs:361; surface_round.rs:87; gate/list.rs:1271, 1272. All are real scans |
| 2 | premise, `grep -q 'change.reason.starts_with("gate ") ...' tomlctl/src/plan/next.rs` | exit 0, holds |
| 3 | `! grep -q 'fn find_block' tomlctl/src/plan/note_sources.rs` | exit 1 |
| 4 | `grep -q 'provides' .../plan-run.md`; `grep 'reuse' .../plan-store.md` | exit 1 for each half |
| 7 | `grep -q 'plan/precedent-no-use' .../plan-check.md` (first half) | exit 2, the page does not exist yet |
| 14 | `! grep -n 'fn base64' tomlctl/src/plan/page.rs glimpse/src/clipboard.rs` | exit 1; page.rs:1251 and 1274, clipboard.rs:125 and 148 |
| 15 | first accept check (`milestone_index` in drop.rs, no message of its own) | exit 1 |
| 16 | the loop over the six feature names | exit 1 |

## Seen, not counted

- Task 3: today a `toml sources` block that comes after an unclosed fence of another kind is still found. The kept function skips from an unclosed fence to the end of the note (`tomlctl/src/plan/run_note.rs:173`), so that malformed note would no longer read. The constraint says a sources block that reads today reads the same afterwards; the task names only the quoted-in-a-fence case as a wanted change.
- Task 12: the two crossing cases (a grant that finds the row started, a start that finds the file granted) have no accept entry of their own.
- Task 2 lists `tomlctl/src/plan/gate/record.rs`, which uses neither `instant` nor an add reason. Harmless.

## Coverage

Tasks read: 1 to 16, worker view and files list of each. Actionable as written: 3, 4, 5, 7, 8, 9, 11, 13, 14, 15, 16, and 1 and 10 apart from the false premises above. Every task cites `design/direction.md#milestone-a`, and the milestone holds no `ui_states` and no surfaces.

Code was read in the parts each task relies on, not every named file in full. Read most closely: `plan/next.rs`, `checkpoint.rs`, `surface_round.rs`, `gate/list.rs`, `run_note.rs`, `note_sources.rs`, `run_notes.rs`, `schema_look.rs`, `run_look.rs`, `claims.rs`, `holders.rs`, `drop.rs`, `review/bounds.rs`, `review/schedule.rs`. Read only by search: `plan/emit.rs`, `plan/lane.rs`, `concern_owners.rs`, `tomlctl/README.md`, `capabilities.md`, `owners.md`, `plan-run.md`, `plan-request.md` and most test files.

Not run: every `cargo` accept check, since each compiles the crate; most filter for tests that do not exist yet. The gate settles those. Point 3 rests on Rust's visibility rules and the module list, not on a compile.
