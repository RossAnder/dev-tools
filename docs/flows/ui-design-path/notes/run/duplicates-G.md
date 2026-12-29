Verdict: Yes, nine duplicates; the ones to fix first are the search for `## Seen by mistake` on four pages, which `plan critique read` should report (`tomlctl/src/plan/critique.rs:1015`), the four-command swap of two patches (`claude/skills/implement-engine/references/finished-look.md:269`, `claude/skills/implement-engine/references/surface-loop.md:160`), and what is recorded of the version in place (`tomlctl/src/plan/page.rs:591`, `tomlctl/src/plan/run_look.rs:207`).

```toml sources
read_at = "885944e98903b5a4d6a97e7a41382a66e5345957"
dirty = [
  "claude/skills/implement-engine/SKILL.md",
  "claude/skills/implement-engine/references/finished-look.md",
  "claude/skills/implement-engine/references/gate.md",
  "claude/skills/implement-engine/references/surface-loop.md",
  "claude/skills/plan-engine/references/ui-directions.md",
  "claude/skills/tomlctl/references/plan-next.md",
  "claude/skills/tomlctl/references/plan-run.md",
  "claude/skills/ui-critique/references/test-set.md",
  "tomlctl/src/plan/critique.rs",
  "tomlctl/src/plan/next.rs",
  "tomlctl/src/plan/page.rs",
  "tomlctl/src/plan/run_look.rs",
  "tomlctl/tests/plan_next.rs",
  "tomlctl/tests/plan_run_records.rs",
]

[[source]]
path = "claude/agents/ui-critic.md"
line = 47
claim = "the critic writes what it should not have known under `## Seen by mistake`"

[[source]]
path = "claude/skills/implement-engine/references/surface-loop.md"
line = 130
claim = "says `read` does not pass the section on, searches the notes for it, and holds the four-command swap (160) and the walk back from `after-<n>` to a version (174)"

[[source]]
path = "claude/skills/implement-engine/references/finished-look.md"
line = 161
claim = "searches the same notes, and holds the four-command swap (269), the `run look` payload rules (210) and the no-second-look rule (225)"

[[source]]
path = "claude/skills/plan-engine/references/ui-directions.md"
line = 234
claim = "searches the notes of the directions round, and lists what the harness hands a critic (211)"

[[source]]
path = "claude/skills/ui-critique/references/test-set.md"
line = 45
claim = "searches the notes of a test run, and lists what the harness hands a critic (21)"

[[source]]
path = "tomlctl/src/plan/critique.rs"
line = 1015
claim = "`read_note` is the one reader of a critic's note; `version_of` (302) and `changes_asked` (152) are here too"

[[source]]
path = "tomlctl/src/plan/critique_score.rs"
line = 197
claim = "scoring a test run reads each note through `read_note`"

[[source]]
path = "tomlctl/src/plan/run_look.rs"
line = 207
claim = "joins the last pick with the attempts that speak for the version in place"

[[source]]
path = "tomlctl/src/plan/page.rs"
line = 591
claim = "joins the same two again for the page"

[[source]]
path = "tomlctl/src/plan/next.rs"
line = 498
claim = "tests whether a look asked for a change of any surface"

[[source]]
path = "claude/skills/tomlctl/references/plan-next.md"
line = 63
claim = "the `look` rule: `land`, `keep-old` and `other-version` alone lead to the commit; the version rules follow at 75"

[[source]]
path = "claude/skills/tomlctl/references/plan-run.md"
line = 308
claim = "the reference for what `plan run look` takes for `other-version`"

[[source]]
path = "claude/skills/implement-engine/SKILL.md"
line = 70
claim = "states the no-second-look rule again in its commit row"

[[source]]
path = "claude/skills/implement-engine/references/gate.md"
line = 99
claim = "lists the look answers that mint rows and come back to the gate"

[[source]]
path = "claude/skills/ui-capture/scripts/save-patch.sh"
claim = "the existing script home for saving the patch of a built surface"

[[source]]
path = "tomlctl/tests/plan_next.rs"
line = 1273
claim = "writes two saved and read rounds of a surface to the disk"

[[source]]
path = "tomlctl/tests/plan_run_records.rs"
line = 3176
claim = "writes the same two rounds again"
```

```toml duplicates
[[duplicate]]
what = "the search of a critic's notes for a `## Seen by mistake` section"
copies = [
  "claude/skills/implement-engine/references/surface-loop.md:130",
  "claude/skills/implement-engine/references/finished-look.md:158",
  "claude/skills/plan-engine/references/ui-directions.md:231",
  "claude/skills/ui-critique/references/test-set.md:42",
]
home = "tomlctl/src/plan/critique.rs"
class = "other"
shipped = false
older = false
own = true

[[duplicate]]
what = "taking one version's patch out of the tree and putting another's in, with its proof and its recovery"
copies = [
  "claude/skills/implement-engine/references/surface-loop.md:160",
  "claude/skills/implement-engine/references/finished-look.md:269",
]
home = "claude/skills/implement-engine/references/surface-loop.md"
class = "differs"
shipped = false
older = true
own = true

[[duplicate]]
what = "which records tell the departures and new patterns of the version in place: the last pick, then the attempts that build the surface"
copies = [
  "tomlctl/src/plan/run_look.rs:207",
  "tomlctl/src/plan/page.rs:591",
]
home = "tomlctl/src/plan/run_look.rs"
class = "rule-twice"
shipped = true
older = false
own = true

[[duplicate]]
what = "following `previous` back from an `after-<n>` to the version it shows"
copies = [
  "tomlctl/src/plan/critique.rs:302",
  "claude/skills/implement-engine/references/surface-loop.md:174",
]
home = "tomlctl/src/plan/critique.rs"
class = "other"
shipped = true
older = false
own = true

[[duplicate]]
what = "what the harness hands a critic besides its assignment"
copies = [
  "claude/skills/implement-engine/references/surface-loop.md:130",
  "claude/skills/implement-engine/references/finished-look.md:125",
  "claude/skills/plan-engine/references/ui-directions.md:211",
  "claude/skills/ui-critique/references/test-set.md:21",
]
home = "claude/skills/tomlctl/references/plan-critique.md"
class = "other"
shipped = false
older = false
own = true

[[duplicate]]
what = "which look answers lead to the commit with no second look once the gate passes again"
copies = [
  "claude/skills/tomlctl/references/plan-next.md:63",
  "claude/skills/implement-engine/SKILL.md:70",
  "claude/skills/implement-engine/references/finished-look.md:225",
  "claude/skills/implement-engine/references/gate.md:99",
]
home = "claude/skills/tomlctl/references/plan-next.md"
class = "other"
shipped = false
older = true
own = true

[[duplicate]]
what = "what `plan run look` asks of an `other-version` answer, that a second one undoes the first, and what the tree holds until its row is done"
copies = [
  "claude/skills/tomlctl/references/plan-run.md:308",
  "claude/skills/tomlctl/references/plan-run.md:314",
  "claude/skills/tomlctl/references/plan-next.md:86",
  "claude/skills/implement-engine/references/finished-look.md:211",
  "claude/skills/implement-engine/references/finished-look.md:263",
]
home = "claude/skills/tomlctl/references/plan-run.md"
class = "other"
shipped = false
older = false
own = true

[[duplicate]]
what = "the test for a look that asked for a change of any surface"
copies = [
  "tomlctl/src/plan/critique.rs:158",
  "tomlctl/src/plan/next.rs:498",
]
home = "tomlctl/src/plan/schema_look.rs"
class = "rule-twice"
shipped = true
older = true
own = false

[[duplicate]]
what = "the test fixture that writes rounds 1 and 2 of `library` as saved and read clean"
copies = [
  "tomlctl/tests/plan_next.rs:1273",
  "tomlctl/tests/plan_run_records.rs:3176",
]
home = "tomlctl/tests/common/mod.rs"
class = "other"
shipped = false
older = false
own = true
```

## Answer

Nine duplicates, in the order worth fixing:

1. The `## Seen by mistake` search, on four pages. The reported lead holds, and `test-set.md` is a fourth. `plan critique read` should name the readings.
2. The four-command patch swap. The two copies already differ on a failed first command.
3. The join of the last pick with the builders' notes, in `run_look.rs` and `page.rs`.
4. The walk from `after-<n>` back to a version, done by code and again by hand in `surface-loop.md`. `plan critique open` could print the version.
5. What the harness hands a critic, on four pages.
6. Which answers need no second look, on four pages.
7. The rules of an `other-version` answer, in the verb references and `finished-look.md`.
8. The test for "this look asked for a change", in two Rust files. Both copies are older than this change.
9. A test fixture for two rounds on disk.

No entry of `tomlctl owners list` is rewritten in code. Item 2 sits beside the owner of saving a patch, `save-patch.sh`.

## Findings

- **Library/API or file**: `claude/skills/implement-engine/references/finished-look.md:158`, "Was the critic blind?"
- **Source**: `rg -n -i "seen by mistake" claude tomlctl`: four pages with a `grep -l`, the agent that writes the section, and no hit in `tomlctl/`
- **Evidence-grade**: high
- **Finding**: Four pages search critics' notes by hand for a section the program that reads those notes ignores; have `read_note` find it, and print the readings that hold it.
- **Details**: `read_note` (`critique.rs:1015`) is the only reader of a critic's note, and `plan critique score` uses it too (`critique_score.rs:197`), so one change there serves all four pages. A key such as `not_blind` in the critique would also reach the finished page and survive into later rounds, which `finished-look.md:158` now has the orchestrator trace by hand through `carried`. What each page does next differs rightly (go on, tell the user, throw the run out) and stays on the page. No copy is better than the others; the program is the better home.
- **Counter**: The critic's note is prose after its block, so a heading written otherwise would be missed by the program, as it is by the `grep` now.
- **Instances**: `surface-loop.md:130`, `finished-look.md:158`, `ui-directions.md:231`, `test-set.md:42`; swept `seen by mistake` over `claude` and `tomlctl`; complete
- **Impact on plan / report**: Touches `critique.rs`, `critique_score.rs`, `plan-critique.md`, the four pages and `plan_critique.rs` tests. Task 55 raised it as a tangential entry for three pages.

- **Library/API or file**: `claude/skills/implement-engine/references/finished-look.md:269`, "Putting a version in or out by its patch"
- **Source**: `surface-loop.md:160-167` and `:174-176` beside `finished-look.md:266-290`
- **Evidence-grade**: high
- **Finding**: The same four `git apply` commands, the same rule for a failed third command and the same rule for files another row changed are written on both pages; keep one.
- **Details**: `surface-loop.md:166` says what to do when the first command fails (save the patch again); `finished-look.md` says nothing of it, so a swap row's worker is left without a rule. `finished-look.md` is otherwise the better copy: it carries `--exclude` in the commands and says how a restart finds its place. `finished-look.md:290` already sends the orchestrator to `surface-loop.md` step 4 for the save command, so sending it to step 7 for the swap fits. A script beside `save-patch.sh` would be a stronger home, since the commands are always the same and only the two paths and the excluded files change.
- **Counter**: The swap row's worker does not read either page, so the orchestrator must still write the commands out in the row; one home saves the second description, not that step.
- **Impact on plan / report**: Touches both pages; a script would add a file and a permission line in the shared block of both `plan-worker-*` agents.

- **Library/API or file**: `tomlctl/src/plan/page.rs:586` `Shown::noted`, and `tomlctl/src/plan/run_look.rs:198` `looked`
- **Source**: both call `last_pick` and `attempts_building` with the same arguments, then chain the pick's lists before the attempts' lists
- **Evidence-grade**: high
- **Finding**: The rule for what speaks for the version in place is written twice; have `run_look.rs` return the pick and the attempts together, and let both callers map from that.
- **Details**: `attempts_building` (`run_look.rs:238`) itself calls `last_pick` a further time to leave out the notes of the version taken out, so the pick is found twice on each path. The copy in `run_look.rs` is the better one: it also trims, drops blanks and drops repeats, so a departure recorded at the pick and again by a later change is stored once but listed twice on the page. The page needs `why` and where each pattern was named, so the shared part is the pair, not the final lists.
- **Counter**: If the page is meant to show a repeated departure once per source, only the selection is shared and the difference in repeats is right.
- **Impact on plan / report**: Touches `run_look.rs` and `page.rs`; no change to a store or to output.

- **Library/API or file**: `claude/skills/implement-engine/references/surface-loop.md:174`, "Find the version"
- **Source**: `critique.rs:302` `ReadRounds::version_of`; `critique.rs:745` prints `stands` from `key.previous`
- **Evidence-grade**: high
- **Finding**: The builder is told to walk `critique.json` files by hand along `previous`, which `version_of` already does; have `plan critique open` print the version beside `stands`.
- **Details**: `open` already works out `Versions::before` (`critique.rs:607`) and keeps only `judged`, dropping `landed`, which is the version the builder is looking for. The code is the better copy: it stops on a loop and on a round with no critique. `surface-loop.md:248` asks for the same walk again in a restart, by running `open` once more.
- **Counter**: If `landed` as `open` sees it could differ from the version behind `stands`, the printed key must come from `version_of` instead; by reading, `judged` is chosen as the newest round that goes back to `landed`, so they agree.
- **Impact on plan / report**: Touches `critique.rs`, `plan-critique.md`, `surface-loop.md` and `plan_critique.rs` tests.

- **Library/API or file**: `claude/skills/ui-critique/references/test-set.md:21`
- **Source**: `rg -n "memory index" claude`: four pages, each listing CLAUDE.md, the memory index and changed files with commit subjects
- **Evidence-grade**: high
- **Finding**: The list of what the harness hands a critic is on four pages; state it once and leave each page its own difference.
- **Details**: The common part is a measured fact about the harness and will change for all four at once. The part that differs is real: a builder's critic gets none of the user's messages, one from a Workflow gets the launching message and often earlier ones, one from the conversation gets them all. `plan-critique.md` suits as the home, since a critic is not sent to it; `judging.md` and `ui-critic.md` do not, since the critic reads them. No copy is complete alone, so the home should hold all three cases.
- **Counter**: Each page needs the fact at the point of use, and a link costs a read; if the search moves into `read`, most pages need the list no longer.
- **Impact on plan / report**: Prose only; best done with the first finding.

- **Library/API or file**: `claude/skills/implement-engine/SKILL.md:70`, commit row
- **Source**: the uncommitted diff adds the third answer to each of the four places
- **Evidence-grade**: high
- **Finding**: Which answers lead to the commit with no second look is written on four pages, and this change had to edit them all; keep it in `plan-next.md`.
- **Details**: `tomlctl plan next` decides the step, and `plan-next.md:63` is the owner of what it prints and the most exact copy. `SKILL.md:70` can say that `plan next` names `commit`, which it already does in its last sentence. `gate.md:99` needs only "a finished look that mints rows". `finished-look.md:225-226` may keep its table of what follows, without the condition.
- **Counter**: The user-facing option texts at `finished-look.md:180-181` must still say that no second look follows, so that page keeps one mention.
- **Impact on plan / report**: Prose only. Task 54 found `gate.md` missed at first, which is the cost of the copies.

- **Library/API or file**: `claude/skills/implement-engine/references/finished-look.md:211`
- **Source**: `plan-run.md:308`, `plan-run.md:314`, `plan-next.md:82-87`
- **Evidence-grade**: high
- **Finding**: That `other-version` needs both lists, that a second one takes the first back, and that the tree holds the old version until the row is done are each stated in a verb reference and again in the engine page.
- **Details**: All copies agree today. The reference is the better home, since the program enforces the first two. `finished-look.md` needs only the instruction: give both lists, record once, read the versions after recording.
- **Counter**: The orchestrator may not open `plan-run.md` during a look, and a pick recorded twice is silently undone, so one short warning at the point of use is worth keeping.
- **Impact on plan / report**: Prose only; low value alone.

- **Library/API or file**: `tomlctl/src/plan/next.rs:498` `look_step`, and `tomlctl/src/plan/critique.rs:158` `changes_asked`
- **Source**: both test `look.surfaces.iter().any(|surface| surface.answer == SurfaceAnswer::Change)`
- **Evidence-grade**: high
- **Finding**: Give `Look` one method for this in `schema_look.rs`, the recorded owner of the user's answers, and call it from both.
- **Details**: It is not the same as `answer == LookAnswer::Change`, which also covers a look that only kept an old screen or took the other version, so the name is worth having. The two copies are equal and neither is better.
- **Counter**: Three lines each; the gain is the name, not the length.
- **Impact on plan / report**: Touches `schema_look.rs`, `next.rs` and `critique.rs`.

- **Library/API or file**: `tomlctl/tests/plan_run_records.rs:3176` `two_versions`, and `tomlctl/tests/plan_next.rs:1273` `Rounds::two`
- **Source**: both write `changes.patch` and a `critique.json` of `round`, `previous`, `keep` and `blockers` for rounds 1 and 2
- **Evidence-grade**: high
- **Finding**: Move the writer of one saved and read round to `tests/common/mod.rs`, beside `implement_runs_dir`, and call it from both.
- **Details**: `Rounds` is the better copy: it writes any round, with any `keep` and blockers, and can save or read alone. A new key that `Versions` comes to need would otherwise have to be added to both. `plan_critique.rs` and `plan_page.rs` make their rounds through the real verbs and are no copy.
- **Counter**: Two test files only; the copies cost little until the critique's shape changes.
- **Impact on plan / report**: Tests only.

Coverage: read the whole uncommitted diff of the listed files; `page.html`, `plan-page.html` and `tests/capabilities.rs` have none, and no listed file is untracked. Read around each change in the Rust files and pages, not the files whole, and `ui-critic.md` and the `ui-critique` skill beside them. Ran `tomlctl owners list --touching` once per listed file. No build or test was run, so "behaves the same" is from reading. Ruled out: the forbidden-ops block in both `plan-worker-*` agents (a shared block a script keeps equal), and its patch rules beside `surface-loop.md` (a permission, not the procedure); the `other_version` rows of `README.md`, `capabilities.md`, `types/mod.rs` and the pre-flight table (the standing layout for every capability); the version rules in `plan-next.md` beside `critique.rs` (the verb's reference; `plan-critique.md` links to it); the meaning of round 2's `against` in `finished-look.md:168` beside `page.rs:783` (the orchestrator tells it in chat, the page shows it); the sentences on `against` in `critic_word` and `Rival` (different rivals and wording); the count of looks at `finished-look.md:113` and `:228` (taken before and after recording the answer); the `[[look]]` texts of the test files (different answers for different tests).
