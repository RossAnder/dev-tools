Verdict: Five duplicates, none large: two rules in `tomlctl/src/plan/critique.rs` whose copies already differ (when two part names are one part, `critique.rs:1531` against `:1661`; which round a carried entry is stamped with, `:1520` against `:1541`), one repeated JSON accessor (`:1528`), and two facts in prose and tests whose older copy is now out of date.

```toml sources
read_at = "5318fce0cfdd4b423505791b90b2ac4a7fe0e1ea"
dirty = [
  "claude/skills/tomlctl/references/plan-critique.md",
  "claude/skills/ui-capture/fixtures/self-test.sh",
  "claude/skills/ui-critique/pairs/draw.sh",
  "claude/skills/ui-critique/references/test-set.md",
  "docs/flows/ui-design-path/design/records.md",
  "tomlctl/src/plan/critique.rs",
  "tomlctl/src/plan/page.rs",
]

[[source]]
path = "tomlctl/src/plan/critique.rs"
line = 1531
claim = "carry_parts compares part names with same_text, blind to case and spacing"

[[source]]
path = "tomlctl/src/plan/critique.rs"
line = 1661
claim = "parts_of compares part names exactly, and again at line 1676"

[[source]]
path = "tomlctl/src/plan/critique.rs"
line = 1520
claim = "carry_blockers stamps the round just before, and drops the entry's earlier `by`"

[[source]]
path = "tomlctl/src/plan/critique.rs"
line = 1541
claim = "carried stamps the round an entry was first said in, and keeps an earlier stamp"

[[source]]
path = "tomlctl/src/plan/critique.rs"
line = 1503
claim = "carry_blockers has its own closure reading a string key of a JSON entry"

[[source]]
path = "tomlctl/src/plan/page.rs"
line = 1244
claim = "text_of reads a string key of a JSON entry, empty when absent; list_of at line 1240 does the same for a list"

[[source]]
path = "tomlctl/src/convert.rs"
line = 39
claim = "same_text is the shared comparison blind to case and spacing"

[[source]]
path = "claude/skills/tomlctl/references/plan-critique.md"
line = 115
claim = "the parts row says that parts are carried over for an unchanged state"

[[source]]
path = "docs/flows/ui-design-path/design/records.md"
line = 189
claim = "the design record says that read carries over the earlier verdict and blockers, and names no parts"

[[source]]
path = "claude/skills/ui-critique/references/test-set.md"
line = 33
claim = "the test set is the fifteen folders 01 to 15"

[[source]]
path = "claude/workflows/tests/ui-judge.test.mjs"
line = 11
claim = "the test writes the same list as 01 to 12 and breaks/1 to breaks/3"

[[source]]
path = "tomlctl/src/plan/surface_round.rs"
line = 177
claim = "the doc comment gives breaks/2 as a pair's name"

[[source]]
path = "claude/skills/ui-capture/fixtures/self-test.sh"
line = 218
claim = "broken_side is the one shell reader of the planted breaks, called by both tests"

[[source]]
path = "claude/skills/ui-critique/pairs/draw.sh"
line = 33
claim = "the pairs are listed from the folders by one glob"
```

```toml duplicates
[[duplicate]]
what = "the rule for when two part names in a critique mean the same part"
copies = ["tomlctl/src/plan/critique.rs:1531", "tomlctl/src/plan/critique.rs:1661", "tomlctl/src/plan/critique.rs:1676"]
home = "tomlctl/src/plan/critique.rs"
class = "differs"
shipped = true
older = true
own = true

[[duplicate]]
what = "which round an entry carried over from an earlier critique is said to come from"
copies = ["tomlctl/src/plan/critique.rs:1520", "tomlctl/src/plan/critique.rs:1541"]
home = "tomlctl/src/plan/critique.rs"
class = "differs"
shipped = true
older = true
own = true

[[duplicate]]
what = "reading a string key of a JSON entry, empty when it is absent"
copies = ["tomlctl/src/plan/critique.rs:1528", "tomlctl/src/plan/critique.rs:1503", "tomlctl/src/plan/page.rs:1244"]
home = "tomlctl/src/plan/critique.rs"
class = "passed-over"
shipped = true
older = true
own = true

[[duplicate]]
what = "what reading a round keeps of a state that did not change"
copies = ["claude/skills/tomlctl/references/plan-critique.md:115", "docs/flows/ui-design-path/design/records.md:189"]
home = "claude/skills/tomlctl/references/plan-critique.md"
class = "differs"
shipped = false
older = true
own = true

[[duplicate]]
what = "the names of the folders in the critic's test set"
copies = ["claude/skills/ui-critique/references/test-set.md:33", "claude/workflows/tests/ui-judge.test.mjs:11", "tomlctl/src/plan/surface_round.rs:177"]
home = "claude/skills/ui-critique/references/test-set.md"
class = "differs"
shipped = false
older = true
own = true
```

## Answer

1. **Same part or not**: the new `carry_parts` ignores case and spacing, `parts_of` does not. The new copy is better. Home: one comparison in `critique.rs`, over `same_text`.
2. **Round of a carried entry**: `carried` keeps the first round, `carry_blockers` names the latest one. `carried` is better. Home: `critique.rs`.
3. **String key of a JSON entry**: a new closure repeats the one 25 lines above it and `text_of` in `page.rs`. `text_of` is better, since it borrows and takes any key. Home: `critique.rs`, from which `page.rs` already imports `entry_of`.
4. **What an unchanged state keeps**: the reference now says parts too, the design record still says verdict and blockers. The reference is better, as it matches the code.
5. **Folders of the test set**: the page says `01` to `15`, a Workflow test and a doc comment still say `breaks/<n>`. The page is better, as it matches the folders.

The extractions this change made leave one copy each: `broken_side`, `carried` within `states_of` and `carry_parts`, `Told::round_of` and `reading_of`.

## Findings

- **Library/API or file**: `tomlctl/src/plan/critique.rs:1531` `carry_parts`; `:1661` and `:1676` `parts_of`
- **Source**: the three lines, and `tomlctl/src/convert.rs:39` `same_text`
- **Evidence-grade**: high for the difference, medium for how often it shows
- **Finding**: One question, whether two names are one part, has two answers in the reading of one round; give it one comparison.
- **Details**: `carry_parts` uses `same_text`. `parts_of` lists names with `Vec::contains` and tests `wrong` with `BTreeSet::contains` over `Block::wrong_parts` (`:839`). When one reading writes `Card` and the other `card`, the round lists two parts, neither of them `wrong`, so `next` is not `bolder`; across rounds the same two names count as one part.
- **Counter**: Invalid if exact names within a round are deliberate. No comment or test says so, but `test-set.md` accepts, for the score, that two readings may "name the part differently", and `critique_score.rs:311` intersects the names exactly. A fix must decide whether the score follows.
- **Impact on plan / report**: A small change that can alter a verdict, so it needs a test with two spellings.

- **Library/API or file**: `tomlctl/src/plan/critique.rs:1520` `carry_blockers`; `:1541` `carried`
- **Source**: the two lines; `plan-critique.md:113` and `:115`
- **Evidence-grade**: high (code reading, not run)
- **Finding**: A blocker carried over twice names the middle round, while a state or part carried over twice names the round that first said it.
- **Details**: `carried` leaves an existing stamp alone. `carry_blockers` always writes `round-` and the round of the critique it reads, and never looks at the entry's own `by`. A blocker from round 1 carried through round 2 into `after-0` therefore says `round-2`, where a part says `1`.
- **Counter**: Invalid if `by` is meant to name the critique it was copied from. The reference says only "`round-<r>` for one carried over", the test at `plan_critique.rs:627` covers one step, and `page.rs` does not show `by`, so the effect is limited to readers of `critique.json`.
- **Impact on plan / report**: Keep an earlier `round-<r>` in `by`. The two output forms may stay, since `by` also names readings and the capture.

- **Library/API or file**: `tomlctl/src/plan/critique.rs:1528` closure `name`; `:1503` closure `text`; `tomlctl/src/plan/page.rs:1244` `text_of`
- **Source**: the three lines
- **Evidence-grade**: high
- **Finding**: Move `text_of` to `critique.rs` as `pub(super)` and call it from all three places.
- **Details**: All three are `entry[key].as_str().unwrap_or_default()`; the closures add `to_string()`. `list_of` (`page.rs:1240`) can move with it, as `critique.rs:1504` and `:1530` spell out the same walk.
- **Counter**: Invalid if one-line accessors are held to be too small to share. The gain is small.
- **Impact on plan / report**: No behaviour changes.

- **Library/API or file**: `docs/flows/ui-design-path/design/records.md:189`; `claude/skills/tomlctl/references/plan-critique.md:115`
- **Source**: the two lines
- **Evidence-grade**: high
- **Finding**: The design record leaves out the parts that `read` now carries over.
- **Details**: It says that `read` "carries over its earlier verdict and blockers". This change edited the record's test-pair section but not this bullet. Line 66 of the reference, "keeps what was said of them", is still true.
- **Counter**: Invalid if the record is kept as history. This change updating its other section speaks against that.
- **Impact on plan / report**: Add the parts to the bullet, or point it at the reference.

- **Library/API or file**: `claude/workflows/tests/ui-judge.test.mjs:11` `NAMES`; `tomlctl/src/plan/surface_round.rs:177` `pair_name`; `claude/skills/ui-critique/references/test-set.md:33`
- **Source**: `git grep` for `breaks/` over the tracked files
- **Evidence-grade**: high
- **Finding**: Two places outside the changed files still give the test set's old folder names.
- **Details**: `NAMES` stands for the whole set under its real path, and later cases in the file use `breaks/2` too (lines 86, 95, 115 and 116). The doc comment offers `breaks/2` as an example name. Nothing fails, since neither reads the folders.
- **Counter**: Invalid if the nested names are kept to exercise a pair in a subfolder, which `pair_name` and the Workflow still accept. The invented paths in `plan_emit.rs`, `plan_critique.rs` and the unit test in `surface_round.rs` do that, and are not counted as copies.
- **Impact on plan / report**: A text edit in two files, outside this change's file list.

Coverage: read the whole diff except the moved pairs, `draw.sh`, `test-set.md` and `ui-judge.js` in full, and the parts of `critique.rs`, `page.rs`, `critique_score.rs`, `self-test.sh`, both Rust test files, `plan-critique.md`, `finished-look.md` and `records.md` around the change; ran `tomlctl owners list` over the ten paths (output cut short, then listed again by concern) and searches for `breaks/`, `carried`, `same_text`, `unchanged` and `answers.toml`; ran no build or test. Ruled out: `broken_side` beside `parse_answers` in `critique_score.rs` (shell and Rust, and the score verb needs notes the self-test does not have); the fault kinds of 13 to 15 in `self-test.sh` (written nowhere else); the counts 12 and 3 there (a check on the set, not a copy); `carry_parts` beside `carry_blockers` as a whole (one filters by state, the other cannot); the `LATER` note in `plan_page.rs` (different content, in the form that file's other notes have).
