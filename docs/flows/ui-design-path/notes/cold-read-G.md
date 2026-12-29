Verdict: tasks 53 and 55 can be carried out as written; 52 and 54 mostly can, but four points (two in 52, two in 54) leave the worker to decide something the plan does not settle

```toml sources
read_at = "6b29982dd8e3d5a9dfe3edc28db36da797915725"
dirty = ["docs/flows/ui-design-path/design/records.md"]

[[source]]
path = "docs/flows/ui-design-path/design/records.md"
line = 206
claim = "Defines the other version as the one keep of round 2 does not name, and what landed by the user's newest answer"

[[source]]
path = "tomlctl/src/plan/schema_look.rs"
line = 88
claim = "newest_answer gives only the latest answer on a surface"

[[source]]
path = "tomlctl/src/plan/critique.rs"
line = 190
claim = "landed_before can name an after-<n> or change-<n> round as the one that landed"

[[source]]
path = "tomlctl/src/plan/critique.rs"
line = 583
claim = "open copies only capture files into an after-<n> round's folder, so it holds no changes.patch"

[[source]]
path = "tomlctl/src/capture/mod.rs"
line = 240
claim = "files_of gives pictures, grids and the two JSON files, never a patch"

[[source]]
path = "claude/skills/implement-engine/references/finished-look.md"
line = 189
claim = "A surface settled at an earlier look is answered again when its screen changed since"

[[source]]
path = "claude/skills/implement-engine/references/finished-look.md"
line = 221
claim = "The keep-old row takes its patch from the round that landed"

[[source]]
path = "claude/skills/implement-engine/references/finished-look.md"
line = 228
claim = "Only surfaces whose newest answer is land have their new patterns written to the design document"

[[source]]
path = "claude/skills/ui-capture/fixtures/self-test.sh"
line = 293
claim = "A saved patch with binary files is already tested coming off and going on again"
```

## Unactionable

### 1. Task 52: what `other_version` is once the user has taken it

Sentence: "names the other round as landed once the user took it" (first accept entry), with the design's "`plan next` prints them under `surfaces`, one `{surface, landed, other_version}`".

- By the design's definition (records.md:206), the other version is the round that `keep` of round 2 does not name. That does not change with the pick, so after it `landed` and `other_version` would be the same round.
- The accept entry lists when no other version is printed (a blocker, one round, a change asked for) and does not list this case.

Missing: whether `other_version` is then `null`, or the round the user passed over. It decides three things:

- what the test asserts;
- whether `plan run look` takes a second `other-version` for the surface;
- whether the page shows two versions when the look is taken again, which task 54 provides for ("so the look is taken again").

### 2. Task 52: what landed when a later look answers `land` after `other-version`

Sentence: "What landed is what `keep` names, until the user's newest answer on the surface is `other-version`. From then on it is the other round" (records.md:210).

- The first half makes it depend on the newest answer, and the precedent has the worker call `newest_answer` (schema_look.rs:88), which gives only that one. "From then on" says the pick lasts.
- They part in a case the plan itself creates. Task 54 takes the look again when the screen differs after the swap, and finished-look.md:189 then has the surface answered again. If the user says `land`, reading the newest answer alone turns `landed` back to the version that is no longer in the tree.

Missing: a rule that a `land` after `other-version` leaves the picked round as landed, and an accept case for it.

### 3. Task 54: which patch is "the version in place" when the landed round is `after-<n>`

Sentences: "Step 2 takes the round that landed from `surfaces` of `tomlctl plan next`" and "`means` name the two patches: `git apply -R` of the version in place, then `git apply` of the other". The keep-old row uses the same patch.

- When a gate changed the screen and a critic read it again, `keep` of `after-0` is `after-0`, so `landed` is `after-0` (critique.rs:190).
- That round's folder has no `changes.patch`: `open` copies only capture files into it (critique.rs:583, capture/mod.rs:240), and surface-loop.md step 4 saves patches only in a builder's rounds.
- The other version is still offered then, since the design looks only at rounds 1 and 2 for blockers. The row would name a file that does not exist.

Missing: which builder's round the patch comes from when `landed` is an `after-<n>` round. The fallback to hand edits covers a file another row changed, not a missing patch. finished-look.md:221 has the same gap today, where the patch is only something to read; the new row runs it.

### 4. Task 54: whether the picked version's new patterns reach the design document

Sentence: "The answer is `other-version`, recorded with the `departures` and `new_patterns` of that version".

- The section "New patterns, before the commit" (finished-look.md:228) takes only surfaces "whose newest answer is `land`". The task lists its edits to steps 2, 5 and 6 and to the rows, and does not name this section.
- Followed as written, the patterns are recorded and never written to the document, although the pick leads straight to the commit. D19, which reaches this task, says accepted patterns are written on the user's yes.

Missing: that the section also takes surfaces answered `other-version`.

## False premises

None. Claims checked and found true:

- `landed_before` reads critiques only. Its two callers are `open` and the finished page, and both hold the plan store.
- `page.rs` matches the look's answers exhaustively, so a new word breaks it.
- `plan surface set` refuses an unknown key (`parse_rows`, surface.rs).
- A look with no `change` leads from the gate to the commit (`look_step`, next.rs).
- `finished_page_is_the_stored_example` rewrites the stored page under `PLAN_PAGE_WRITE_EXAMPLE`.
- The two agents' shared block allows `git apply` only to a task that builds a surface.
- The third non-goal of brief.md already reads as D33 has it.
- Task 55's critic line is valid: `tomlctl plan emit surface-args` took those flags and printed an assignment. Both worker agents hold the `Skill` tool.

The one code `call` entries, `critique_of` and `newest_answer`, are `pub(super)` in `tomlctl/src/plan/` and reachable from task 52's files without another edit. Task 55's `call` of the critic's agent file needs no edit to it.

## Check commands

| Command | Printed or exited |
|---|---|
| The five premises of tasks 52 (two), 53, 54 and 55 | all exit 0 |
| 52, capability declared and asked for | exit 1, for the missing change |
| 54, the look offers the other version | exit 1, for the missing change |
| 54, no `git show` alone and no order of rounds | exit 1; both old phrases are there now |
| 54, the loop says both versions are seen | exit 1, for the missing change |
| 54, shared block | the `its means name` search exits 1; `verify-shared-blocks.sh` prints `shared-block parity: OK`, exit 0 |
| 55, test set's page | exit 1, for the missing change |
| 55, three pages look for the section | exit 1, for the missing change |
| 55, critic's instructions unchanged (guard) | exit 0 |

The 54 shared-block check searches for `its means name` without backticks, so the wording has to be written that way in both files.

No check covers a path that a later task has still to clear.

## Coverage

- Tasks read: 52, 53, 54, 55, each by its worker view and file list. The milestone holds no `ui_states` and no surfaces, and every task cites `design/direction.md#milestone-g`.
- Read whole or in the parts that bear on the tasks: `critique.rs`, `next.rs`, `run_look.rs`, `schema_look.rs`, `page.rs`, `surface_round.rs`, `surface.rs`, `capture/mod.rs`, `tests/plan_page.rs`, `finished-look.md`, `surface-loop.md`, `test-set.md`, the `ui-critique` skill, `ui-critic.md`, `save-patch.sh`, `plan-next.md`, and the `git apply` passages of both worker agents.
- Only searched: `ui-directions.md`, `plan-run.md`, `plan-store.md`, `capabilities.md`, `tests/plan_next.rs`, `tests/plan_run_records.rs`, `tests/plan_critique.rs`, `page.html`.
- Not run: the seven `cargo nextest` checks of tasks 52 and 53. They build the crate, are marked `run_by: gate`, and name tests that do not exist yet. No critic was started for task 55, so how a critic started by a worker is recorded was not observed.
- The finished look's new option and answer are proved only by searches of the page's text. This is not counted as a finding: they are instructions to the orchestrator, the parts in code have tests in tasks 52 and 53, and a saved patch coming off and going on again, binary files included, is tested by `self-test.sh`, which is one of the milestone's gates.
