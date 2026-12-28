Verdict: One duplicate: the command that prints the owner record is written in six places with three different templates, and `claude/skills/review-lenses/lenses/duplication.md:34`, `tomlctl/src/plan/view/usable.rs:309` and `claude/skills/tomlctl/references/owners.md:90` still leave out the stale mark the other three print.

```toml sources
read_at = "dbb7e61ea00b31dbbe3dd1a00a30bedf26caedaf"
dirty = ["claude/agents/plan-investigator.md", "claude/skills/implement-engine/references/shared-code.md", "claude/skills/plan-engine/references/open-and-challenge.md", "claude/skills/plan-engine/references/write-and-prove.md", "claude/skills/tomlctl/references/owners.md", "claude/skills/tomlctl/references/plan-store.md", "tomlctl/src/concern_owners.rs", "tomlctl/src/plan/request.rs", "tomlctl/src/plan/run_look.rs", "tomlctl/src/plan/run_visual.rs", "tomlctl/src/plan/view/usable.rs", "tomlctl/tests/plan_view.rs"]

[[source]]
path = "claude/skills/review-lenses/lenses/duplication.md"
line = 34
claim = "Prints the concern and the owner's file only; this file is not part of the change."

[[source]]
path = "tomlctl/src/plan/view/usable.rs"
line = 309
claim = "The worker view's last owner line gives a command that prints the symbol and no stale mark."

[[source]]
path = "claude/skills/tomlctl/references/owners.md"
line = 90
claim = "The reference's example prints the symbol and no stale mark; lines 81-84 define stale."

[[source]]
path = "claude/agents/plan-investigator.md"
line = 24
claim = "Prints the symbol and the stale mark."

[[source]]
path = "claude/skills/implement-engine/references/shared-code.md"
line = 68
claim = "Prints the symbol and the stale mark; line 44 restates when a request for a held file is denied."

[[source]]
path = "claude/skills/plan-engine/references/write-and-prove.md"
line = 14
claim = "Prints the symbol and the stale mark, and says what to do with a stale entry."

[[source]]
path = "claude/skills/plan-engine/references/open-and-challenge.md"
line = 233
claim = "Filters stale entries out, so it needs no mark."

[[source]]
path = "tomlctl/src/concern_owners.rs"
line = 58
claim = "The view's own owner lines print a symbol only while the owner's file holds it."

[[source]]
path = "tomlctl/tests/plan_view.rs"
line = 1971
claim = "Asserts the view's command text; line 2025 asserts it again."

[[source]]
path = "tomlctl/src/plan/run_look.rs"
line = 362
claim = "The one reader of a u32 position in a plan verb's payload."

[[source]]
path = "tomlctl/src/plan/request.rs"
line = 386
claim = "Calls that reader."

[[source]]
path = "tomlctl/src/plan/run_visual.rs"
line = 116
claim = "Calls that reader, as does line 117."

[[source]]
path = "claude/skills/tomlctl/references/plan-store.md"
line = 14
claim = "The example's schema_version is 16, which line 266 requires for the own key at line 255."

[[source]]
path = "claude/skills/tomlctl/references/plan.md"
line = 368
claim = "Describes which finished rows the worker view lists."
```

```toml duplicates
[[duplicate]]
what = "the command and template that print the owner record for a reader who will act on it"
copies = ["claude/skills/review-lenses/lenses/duplication.md:34", "tomlctl/src/plan/view/usable.rs:309", "claude/skills/tomlctl/references/owners.md:90", "claude/agents/plan-investigator.md:24", "claude/skills/implement-engine/references/shared-code.md:68", "claude/skills/plan-engine/references/write-and-prove.md:14"]
home = "claude/skills/tomlctl/references/owners.md"
class = "differs"
shipped = true
older = true
own = true
```

## Answer

1. **Printing the owner record** (`differs`): the better copy is `{concern}: {owner} {symbol} (stale: {stale})`, as in `plan-investigator.md`, `shared-code.md` and `write-and-prove.md`. It names the function, and it shows when the entry can no longer be trusted. The other three should take it.
2. The home is `owners.md`, which documents the verb. Each page still has to spell the command out, since its reader runs it there, so the fix is one wording in all six places and not a link.
3. **The place to look in `duplication.md` is confirmed**: it is the weakest copy, with neither symbol nor mark.
4. **The place to look in `request.rs`, `run_visual.rs` and `run_look.rs` is clean**: one `index_of` is left, in `run_look.rs`, and both other files call it.

No rule or query is written twice in the shipped code this change touches.

## Findings

- **Library/API or file**: claude/skills/review-lenses/lenses/duplication.md:34, "Check the owner record"
- **Source**: the six lines in the block; `rg -n "owners list" claude tomlctl glimpse CLAUDE.md`
- **Evidence-grade**: high
- **Finding**: Three copies of the owner record command leave out the stale mark, and one of them the symbol too; give all three the fuller template.
- **Details**: A review agent running the lens's command gets a file and no function, and cannot tell that an entry's file is gone. The worker view prints a symbol only while the file holds it (`Owner::shown`), but the command it offers for the remaining files prints a lost symbol with nothing to mark it. Changing `usable.rs:309` also changes the two assertions at `tomlctl/tests/plan_view.rs:1971` and `:2025`.
- **Counter**: No entry is stale today (`tomlctl owners list --where stale=true` prints none), so the missing mark misleads nobody until an owner's file or symbol goes; the missing symbol in the lens costs its reader now.
- **Instances**: the six copies in the block, plus the two test assertions; sweep `owners list`; complete. `open-and-challenge.md:233` is no instance: it filters stale entries out on purpose, for a prompt that is pasted on.
- **Impact on plan / report**: one-line edits in `duplication.md`, `usable.rs` and `owners.md`, and the two assertions in `plan_view.rs`. `duplication.md` is outside the listed files.

## Seen beside the question

- `plan.md:368-370` describes which finished rows the view lists by extension and top-level folder. The code now also counts two paths where one holds the other. The two agree for a plain folder such as `src/`, so this is no duplicate that differs, but the page does not state the new case.

Coverage: read the whole diff of the 31 listed files, none of them untracked, and the parts of other files each candidate rests on; no listed file was read in full. Ran `tomlctl owners list` with one `--touching` per file. No build or test was run. Ruled out: `file_holds_symbol`, the one search for a symbol in an owner's file, called by both users; `share_a_kind`, which calls the recorded `overlaps_folded`; the integer reads in `items/ndjson.rs`, `plan/records.rs` and `plan/run_report.rs`, older than this change, which read task ids from a batch row and refuse by line number; `fill` in `task_check.rs` against `fill_rerun` in `gate/runner/rerun.rs`, which fill different placeholders and treat a quote in a name differently; `is_test` in `change_size.rs` against the `tests` globs of the review vocabulary, a rough share of a change's size against a routing list a project can extend; the `16` in `plan-store.md:14`, which its example's own data requires; the denial rule in `shared-code.md:44`, which agrees with `plan-request.md:66` and is needed where the choice is made; the step 2 text in both worker bodies, which agrees and which each worker needs in its own prompt; the parked-row text in `finish-reentry.md`, which points to `questions.md`; the size rule in `plan-duplicates.md:116` and the outcome mapping in `plan-run.md`, reference text that agrees with the code or page it describes; and the test cases, of which the change removes two copies and adds none that disagree.
