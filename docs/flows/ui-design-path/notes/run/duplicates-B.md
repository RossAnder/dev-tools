Verdict: Yes, 19 duplicates: three rewrite a helper that already exists (`tomlctl/src/convert.rs:23` `one_line`, owner O13; `tomlctl/src/tasks/schema.rs:1773` `lf_array` with `lf_arr_value`; `tomlctl/src/plan/run_visual.rs:231` `check_keys`), and the rest are written twice within the change, mostly between `tomlctl/src/plan/critique.rs`, `tomlctl/src/plan/page.rs`, `tomlctl/src/plan/surface_brief.rs` and `tomlctl/src/design/mod.rs`.

```toml sources
read_at = "e76676c6c434e8e1e703ffb10f2cc8859cd8fd09"
dirty = ["tomlctl/src/cli/types/plan.rs", "tomlctl/src/design/looks.rs", "tomlctl/src/design/mod.rs", "tomlctl/src/design/passages.rs", "tomlctl/src/plan/check/surfaces.rs", "tomlctl/src/plan/critique.rs", "tomlctl/src/plan/critique_score.rs", "tomlctl/src/plan/emit.rs", "tomlctl/src/plan/milestone.rs", "tomlctl/src/plan/next.rs", "tomlctl/src/plan/page.rs", "tomlctl/src/plan/run_look.rs", "tomlctl/src/plan/schema_look.rs", "tomlctl/src/plan/surface.rs", "tomlctl/src/plan/surface_brief.rs", "tomlctl/src/plan/surface_round.rs", "tomlctl/src/tasks/schema.rs", "tomlctl/src/tasks/surfaces.rs", "tomlctl/tests/plan_critique.rs", "tomlctl/tests/plan_page.rs"]

[[source]]
path = "tomlctl/src/convert.rs"
line = 23
claim = "`one_line` folds every whitespace run to one space; owner O13 names this file"

[[source]]
path = "tomlctl/src/design/looks.rs"
line = 618
claim = "`squeezed` writes the fold again; line 44 filters listed files to those on disk; line 174 is a regex helper"

[[source]]
path = "tomlctl/src/design/passages.rs"
line = 347
claim = "`plain` writes the fold again; `says` at line 316 is the whole-word search; `Miss` at lines 143 to 157 has the parts of a refusal"

[[source]]
path = "tomlctl/src/design/mod.rs"
line = 439
claim = "`grade` parses a grade; lines 252, 268, 280, 534 and 587 hold further first copies"

[[source]]
path = "tomlctl/src/plan/emit.rs"
line = 467
claim = "`PairBrief::parse` lists and parses the grades again; line 345 repeats the capture config refusal"

[[source]]
path = "tomlctl/src/plan/surface_brief.rs"
line = 119
claim = "`rules_quoted` repeats the opening of `held_to` at line 48"

[[source]]
path = "tomlctl/src/plan/critique.rs"
line = 756
claim = "`entry_of`; also `place_of` at 1215, the kind words at 54, and two judging loops at 1461 and 1729"

[[source]]
path = "tomlctl/src/plan/page.rs"
line = 1271
claim = "second `entry_of`; also the place of a break at 910, the kind words at 916, `names` at 1088 and `last_answer` at 511"

[[source]]
path = "tomlctl/src/plan/critique_score.rs"
line = 25
claim = "`SIDES` and `NO_DIFFERENCE` restate words held elsewhere"

[[source]]
path = "tomlctl/src/plan/run_look.rs"
line = 145
claim = "`settled` finds the newest answer; `object_of` at 313 repeats `check_keys`; `attempts_building` at 203 joins rows to specs"

[[source]]
path = "tomlctl/src/plan/run_visual.rs"
line = 231
claim = "existing `check_keys` with the same body and message"

[[source]]
path = "tomlctl/src/plan/schema_look.rs"
line = 85
claim = "`lf_all` repeats the bodies of `lf_array` and `lf_arr_value`"

[[source]]
path = "tomlctl/src/tasks/schema.rs"
line = 1773
claim = "existing `lf_array`; `lf_arr_value` at 1834 and `spec_for` at 603"

[[source]]
path = "tomlctl/src/tasks/surfaces.rs"
line = 328
claim = "`put_texts` repeats `lf_arr_value`; the vocabularies stand at lines 18 and 19"

[[source]]
path = "tomlctl/src/plan/check/surfaces.rs"
line = 36
claim = "`surface_of`, the surface a row builds; line 232 repeats the passage refusal text"

[[source]]
path = "tomlctl/src/plan/surface_round.rs"
line = 69
claim = "the `look <milestone> round ` prefix; `pair_sides` at 168"

[[source]]
path = "tomlctl/src/plan/next.rs"
line = 495
claim = "second copy of the `look <milestone> round ` prefix"

[[source]]
path = "tomlctl/src/plan/surface.rs"
line = 257
claim = "the name rule in words, again at 288; the missing-milestone refusal at 138"

[[source]]
path = "tomlctl/src/plan/milestone.rs"
line = 433
claim = "existing `ui_name_well_formed`, whose rule is put into words at 456 and 471"

[[source]]
path = "tomlctl/src/cli/types/plan.rs"
line = 1128
claim = "the round names in clap help, again at 1504"

[[source]]
path = "tomlctl/tests/plan_critique.rs"
line = 924
claim = "`PairRig::write` is `Rig::write` at line 91"

[[source]]
path = "tomlctl/tests/plan_page.rs"
line = 627
claim = "a test repeats the steps of `Rig::judge` at line 215"
```

## Answer

Yes. Fix in this order; each number is a record below.

- Rewrites of an existing helper: whitespace fold (1), LF string arrays (2), payload key check (3).
- Copies that can drift into different verdicts: grade words (4), the grade that holds for an area and the steps to it (5), newest answer on a surface (6), `look` reason prefix (7), place and kind of a blocker (8), judging loops (9), rows that build a surface (10).
- Copies of a comparison or lookup: folded lowercase compare (11), whole-word search (12).
- Copies of a refusal or its rule: passage miss (13), "Choosing a part" table (14), capture config (15), name rule and missing milestone (16).
- Words listed twice (17), small design helpers (18), test helpers (19).

Homes: `convert.rs`, `tasks/schema.rs`, `tasks/surfaces.rs`, `design/`, `plan/critique.rs`, `plan/surface_brief.rs`, `plan/surface_round.rs`, `plan/schema_look.rs`, `plan/run_visual.rs` and `plan/milestone.rs`.
The stored example page is a copy of `page.html` on purpose, held to it by a test, so it is no finding.

1. **Whitespace fold**

- **Library/API or file**: `tomlctl/src/design/looks.rs:618` `squeezed`; `tomlctl/src/design/passages.rs:347` `plain`
- **Source**: `tomlctl/src/convert.rs:23`; `tomlctl owners list --touching tomlctl/src/convert.rs` gives O13, "folding text to one line"
- **Evidence-grade**: high
- **Finding**: Both write `one_line` out by hand; call `convert::one_line`.
- **Details**: The expression `split_whitespace().collect::<Vec<_>>().join(" ")` is identical in all three places. Only the fold is shared: the cut in `squeezed` and the mark stripping in `plain` stay where they are.
- **Counter**: Wrong if either site needed a different idea of whitespace; both use the same standard method, and no comment claims a difference.
- **Instances**: `design/looks.rs:squeezed`, `design/passages.rs:plain`; swept `split_whitespace\(\)` over `src/design` and `src/convert.rs` now and over `src` earlier; complete
- **Impact on plan / report**: Mechanical fix in two files.

2. **LF-normalised string arrays**

- **Library/API or file**: `tomlctl/src/plan/schema_look.rs:85` `lf_all`; `tomlctl/src/tasks/surfaces.rs:328` `put_texts`
- **Source**: `tomlctl/src/tasks/schema.rs:1773` `lf_array` and `:1834` `lf_arr_value`, both older and private
- **Evidence-grade**: high
- **Finding**: Raise the two helpers to `pub(crate)` and use them for reading and writing.
- **Details**: `lf_all(&str_array(entry, key))` is `lf_array(entry, key)`, and `str_arr_value(&lf_all(texts))` is `lf_arr_value(texts)`. `put_texts` maps `lf` and then calls `str_arr_value`, which is `lf_arr_value` again; its test for an empty list stays.
- **Counter**: Wrong if the helpers were private by design; they carry no such comment, and `lf`, `str_array` and `str_arr_value` beside them are already `pub(crate)`.
- **Instances**: `plan/schema_look.rs:look_from_toml`, `plan/schema_look.rs:surface_to_toml`, `tasks/surfaces.rs:put_texts`; swept the helper names; complete for the changed files
- **Impact on plan / report**: Touches `tasks/schema.rs`, `plan/schema_look.rs`, `tasks/surfaces.rs`.

3. **Unknown key of a payload**

- **Library/API or file**: `tomlctl/src/plan/run_look.rs:313` `object_of`
- **Source**: `tomlctl/src/plan/run_visual.rs:231` `check_keys`, an older function
- **Evidence-grade**: high
- **Finding**: The second half of `object_of` is `check_keys`, message included; make that one `pub(super)` and call it.
- **Details**: Both find the first unknown key and refuse with "unknown key ... expected one of ...", as a validation error. `request.rs:421` and `gate/record.rs:1512` hold older copies of the function, which are homes to choose from and no finding here.
- **Counter**: Wrong if the error kinds differed; both build `ErrorKind::Validation` with no file.
- **Instances**: `plan/run_look.rs:object_of`; swept `fn check_keys` and `unknown key`; complete for the changed files
- **Impact on plan / report**: Touches `run_visual.rs` and `run_look.rs`. The `text` reader in `run_look.rs` trims and takes an absent key, so it is not the same as either reader in `run_visual.rs`.

4. **A grade from its word**

- **Library/API or file**: `tomlctl/src/design/mod.rs:439` `grade`; `tomlctl/src/plan/emit.rs:467` `PairBrief::parse`
- **Source**: both sites, and `Grade::ALL` at `tomlctl/src/design/mod.rs:89`
- **Evidence-grade**: high
- **Finding**: Add `Grade::parse` beside `Grade::ALL` and call it from both.
- **Details**: `emit.rs` lists the three grades again because `ALL` is private, and names them a further time in its refusal. `surface_brief.rs:166` `rank` states the order of `ALL` once more, which deriving `PartialOrd` and `Ord` on `Grade` would give.
- **Counter**: Wrong if a test brief were to accept other grades than the design home; it builds the same `Grade` type.
- **Instances**: `design/mod.rs:grade`, `plan/emit.rs:PairBrief::parse`, `plan/surface_brief.rs:rank`; swept `Grade::Placeholder, Grade`, `const ALL` and `fn rank`; complete
- **Impact on plan / report**: Touches `design/mod.rs`, `plan/emit.rs`, `plan/surface_brief.rs`.

5. **What a surface is held to**

- **Library/API or file**: `tomlctl/src/plan/surface_brief.rs:48` `held_to`; `tomlctl/src/plan/surface_brief.rs:119` `rules_quoted`; `tomlctl/src/design/mod.rs:252` `show`
- **Source**: `surface_brief.rs:49-59` against `124-135`; the area's grade at `design/mod.rs:252`, `surface_brief.rs:86` and `surface_brief.rs:130`
- **Evidence-grade**: high
- **Finding**: Put the shared opening in one function of `surface_brief.rs`, and "the area's grade and reason, else the project's" in one method of `DesignHome`.
- **Details**: Both functions load the home, read the documents, find the surface's own passages, its area and the firm passages. `rules_quoted` says its grade is the one `held_to` gives, which only the repeated steps ensure. Within `held_to`, line 66 looks up the area's passages without `area_passages` (line 179), so the same fault is refused in two wordings.
- **Counter**: The shared function has to return values that borrow from `documents`; if that proves awkward, sharing only the grade and `area_passages` still removes the drift.
- **Instances**: `design/mod.rs:show`, `plan/surface_brief.rs:held_to`, `plan/surface_brief.rs:rules_quoted`; swept `map_or\(\(?home.grade`; complete
- **Impact on plan / report**: Touches `design/mod.rs` and `plan/surface_brief.rs`.

6. **The user's newest answer on a surface**

- **Library/API or file**: `tomlctl/src/plan/run_look.rs:145` `settled` in `check_none_unanswered`; `tomlctl/src/plan/page.rs:511` `last_answer`
- **Source**: both sites
- **Evidence-grade**: high
- **Finding**: Give the plan store one method that returns the newest look and entry for a surface, in `schema_look.rs`.
- **Details**: Both walk `looks` in reverse, keep those of the milestone, and take the first that names the surface. One decides whether a surface may be left out of a look, the other whether the page shows it, so they have to agree.
- **Counter**: Wrong if one were to skip some looks; neither has a further filter.
- **Instances**: `plan/run_look.rs:check_none_unanswered`, `plan/page.rs:last_answer`; found by reading all of the changed source. `next.rs:look_step` asks for the newest look of the milestone, which is another question; complete
- **Impact on plan / report**: Touches `schema_look.rs`, `run_look.rs`, `page.rs`.

7. **The reason of a row minted for a look**

- **Library/API or file**: `tomlctl/src/plan/surface_round.rs:69` `rounds_opened_by`; `tomlctl/src/plan/next.rs:495` `look_step`
- **Source**: both sites format `look <milestone> round `
- **Evidence-grade**: high
- **Finding**: Build the prefix in one function of `surface_round.rs` and call it from `next.rs`.
- **Details**: The text is a protocol between the row's writer and two readers: one takes the builder's round from it, the other that the change was minted. If one changes alone, the step stays at `change`.
- **Counter**: Wrong if the two were meant to accept different reasons; `next.rs` matches the prefix alone while `surface_round.rs` also parses the round, and both need the same prefix.
- **Instances**: `plan/surface_round.rs:rounds_opened_by`, `plan/next.rs:look_step`; swept `"look \{` in `src/plan`; complete. The matching `visual` pair is older code.
- **Impact on plan / report**: Touches `surface_round.rs` and `next.rs`.

8. **Blockers as the critique and the page name them**

- **Library/API or file**: `tomlctl/src/plan/critique.rs:1215` `place_of`; `tomlctl/src/plan/page.rs:910` `blocks`
- **Source**: `critique.rs:54-56`, `756`, `1215-1222`, `1240`; `page.rs:910-916`, `941`, `945`, `1271`
- **Evidence-grade**: high
- **Finding**: Make `place_of`, the kind constants, the break's detail and `entry_of` in `critique.rs` `pub(super)`, and use them in `page.rs`.
- **Details**: `page.rs` repeats the choice between locator and kind, the `kind: detail` text and the words `break`, `rule` and `must-have`. It drops a break it already lists by comparing the finished markup, so any difference in these copies would show one break twice. `entry_of`, an entry by its `name`, is written in both files.
- **Counter**: Wrong if the page had to read notes of an older format; it reads only what `plan critique read` wrote.
- **Instances**: `plan/page.rs:blocks`, `plan/page.rs:blocker_text`, `plan/page.rs:entry_of`; swept `locator.is_empty`, `"break"|"rule"|"must-have"` and `fn entry_of`; complete
- **Impact on plan / report**: Touches `critique.rs` and `page.rs`. The page's match on kinds has no arm for an unknown word, so constants also guard it.

9. **Judging the named blockers, and calling a candidate dull**

- **Library/API or file**: `tomlctl/src/plan/critique.rs:1461` `sort_build_blockers`; `tomlctl/src/plan/critique.rs:1729` the directions report
- **Source**: the `grounds.judge` arms at 1468 and 1734; the dull test at 1421 and 1747
- **Evidence-grade**: high
- **Finding**: Give `Sorted` one method that judges a named blocker and adds or refuses it, and use one function for "every reading that shows it calls it dull".
- **Details**: Both loops call `judge`, then `add` with `reading-<n>` or `refuse` with the reason. The two callers differ only in what they do with a blocker named on another candidate and with a reading that does not show the candidate.
- **Counter**: The dull test over the build demands that every whole reading shows it, while the directions skip readings that do not; if that difference matters, only the judging arm should be shared.
- **Instances**: `plan/critique.rs` at the four lines above; swept `grounds.judge\(` and `is_dull\(l\)`; complete
- **Impact on plan / report**: One file.

10. **The rows that build a surface**

- **Library/API or file**: `tomlctl/src/plan/run_look.rs:203` `attempts_building`; `tomlctl/src/plan/check/surfaces.rs:36` `surface_of`
- **Source**: both sites, and the existing `tomlctl/src/tasks/schema.rs:603` `Store::spec_for`
- **Evidence-grade**: high
- **Finding**: Move `surface_of` beside `spec_for` on the task store and use it in both.
- **Details**: `attempts_building` scans `tasks.specs` for the row's `ref`, which is `spec_for`, and then compares the surface, which is `surface_of`. `builders` in `check/surfaces.rs` asks the same and also leaves out rows minted for a change.
- **Counter**: Wrong if `attempts_building` should leave those rows out too; it takes them on purpose, so only the join is shared and not the filter.
- **Instances**: `plan/run_look.rs:attempts_building`, `plan/check/surfaces.rs:builders`, `plan/check/surfaces.rs:unknown_findings` (already through `surface_of`); found by reading; complete for the changed files
- **Impact on plan / report**: Touches `tasks/schema.rs`, `run_look.rs`, `check/surfaces.rs`.

11. **Texts compared without case or spacing**

- **Library/API or file**: `tomlctl/src/plan/critique.rs:1180` `must_have`; `tomlctl/src/plan/critique.rs:1248` `holds`; `tomlctl/src/plan/page.rs:1046`
- **Source**: the three sites
- **Evidence-grade**: high
- **Finding**: Add one function beside `one_line` in `convert.rs` for `one_line(text).to_lowercase()`.
- **Details**: The same rule decides whether a must-have is the user's, whether a blocker is known, and whether a table row is for a job. `passages::key` also strips Markdown marks, so it is a different rule.
- **Counter**: Wrong if one of the three should ignore marks as well; none says so.
- **Instances**: the three sites; swept `to_lowercase\(\)` in `src/design` and `src/plan`; complete for the changed files
- **Impact on plan / report**: Touches `convert.rs`, `critique.rs`, `page.rs`.

12. **Whole words in a text**

- **Library/API or file**: `tomlctl/src/plan/page.rs:1088` `names`; `tomlctl/src/design/passages.rs:316` `says`
- **Source**: both bodies
- **Evidence-grade**: medium
- **Finding**: Use `passages::says` in `page.rs` and delete `names`.
- **Details**: Both ask whether a text holds given words, ignoring case, with no letter or digit against either end. `says` also ignores Markdown marks and spacing, which suits a part's name written in backticks.
- **Counter**: They differ for a name that begins or ends with a mark, where `says` does not look at the neighbour; if such part names occur, the test for the page has to cover them first.
- **Instances**: `plan/page.rs:names`; swept `match_indices` and `is_alphanumeric` by reading the changed source; complete. `backlog/reconcile.rs:345` `names_id` has a rule of its own for hex ids and is older.
- **Impact on plan / report**: One file.

13. **A passage name that finds nothing, or several**

- **Library/API or file**: `tomlctl/src/design/mod.rs:268` and `:280` `passages`; `tomlctl/src/plan/surface_brief.rs:227` `find_all`; `tomlctl/src/plan/check/surfaces.rs:232`
- **Source**: the four sites
- **Evidence-grade**: high
- **Finding**: Give `Miss` in `design/passages.rs` one method that writes `<source> <name> <detail>; <hint>`.
- **Details**: All four put the name, `miss.detail()` and `miss.hint()` together in the same form. `design/mod.rs:567` uses the detail alone, for a problem row, and stays.
- **Counter**: Wrong if the sites should be worded differently; only the source in front of the name differs.
- **Instances**: the four sites; swept `miss\.detail\(\)`; complete
- **Impact on plan / report**: Touches `passages.rs`, `design/mod.rs`, `surface_brief.rs`, `check/surfaces.rs`.

14. **The one table of parts**

- **Library/API or file**: `tomlctl/src/design/mod.rs:587` `part_table`; `tomlctl/src/plan/surface_brief.rs:235` `shared_parts`
- **Source**: both bodies
- **Evidence-grade**: high
- **Finding**: Let `design/parts.rs` decide between no passage, one table, several passages and no table, and let both callers word the result.
- **Details**: Both match on none, one or several passages headed `parts::TITLE`, then call `PartTable::read` and refuse when it gives nothing. One reports problems of `design check` and the other refuses a critic's arguments.
- **Counter**: `shared_parts` also takes the table of a test pair's brief as plain text, so the shared function must take texts and not passages.
- **Instances**: `design/mod.rs:part_table`, `plan/surface_brief.rs:shared_parts`; found by reading; complete
- **Impact on plan / report**: Touches `design/parts.rs`, `design/mod.rs`, `surface_brief.rs`.

15. **A capture config that cannot be read**

- **Library/API or file**: `tomlctl/src/plan/critique.rs:94`; `tomlctl/src/plan/page.rs:84`; `tomlctl/src/plan/emit.rs:344`
- **Source**: the three sites
- **Evidence-grade**: high
- **Finding**: Put `load_command` with its refusal in one function that the three call, in `ui_capture.rs`.
- **Details**: Each maps the reason to `refuse(format!("{}: {reason}", ui_capture::CONFIG))`. `view.rs:1155` prints the reason instead of refusing, so `load_command` itself has to stay.
- **Counter**: Wrong if `ui_capture.rs` must stay free of typed errors; its callers then need the function in `plan/emit.rs`, beside `parse_round`.
- **Instances**: the three sites; swept `ui_capture::CONFIG`; complete
- **Impact on plan / report**: Touches `ui_capture.rs`, `critique.rs`, `page.rs`, `emit.rs`.

16. **The name rule in words, and a missing milestone**

- **Library/API or file**: `tomlctl/src/plan/surface.rs:257` and `:288` `check_shape`; `tomlctl/src/plan/surface.rs:138` `milestone_index`
- **Source**: older text at `tomlctl/src/plan/milestone.rs:456` and `:471`; older lookups at `milestone.rs:963`, `milestone.rs:1379` and `drop.rs:48`
- **Evidence-grade**: high
- **Finding**: Hold the sentence in one constant beside `ui_name_well_formed` (`milestone.rs:433`), and keep `milestone_index` in `milestone.rs`, where `patch_milestone` can use it too.
- **Details**: "lowercase letters, digits and `-`, starting with a letter or digit, at most 64 characters" is written twice more, away from the function that enforces it. `milestone_index` is the position lookup and refusal that `patch_milestone` already holds inline.
- **Counter**: No function for either existed to be called, so this is a wish for a home and not a missed helper.
- **Instances**: `plan/surface.rs:check_shape` (two), `plan/surface.rs:milestone_index`; swept `at most 64|letter or digit, at` and ``no milestone `{id}` in the store``; complete
- **Impact on plan / report**: Touches `milestone.rs` and `surface.rs`.

17. **Words listed twice**

- **Library/API or file**: `tomlctl/src/plan/surface_brief.rs:17` `BY_USER`; `tomlctl/src/plan/page.rs:43` `NEW`; `tomlctl/src/plan/critique_score.rs:25` `SIDES` and `:26` `NO_DIFFERENCE`; `tomlctl/src/plan/emit.rs:295` `parse_round`; `tomlctl/src/plan/page.rs:67`
- **Source**: `tomlctl/src/tasks/surfaces.rs:18-19`; `tomlctl/src/plan/critique.rs:49`; `tomlctl/src/plan/surface_round.rs:168`; `tomlctl/src/cli/types/plan.rs:1128` and `:1504`
- **Evidence-grade**: high
- **Finding**: Name each word once: `user` and `new` in `tasks/surfaces.rs`, `none` as `critique::NONE`, the sides and the round names in `surface_round.rs`, the page kinds from `KINDS`.
- **Details**: `MUST_HAVE_BY` and `PART_HOW` hold the first two as literals. `pair_sides` spells `one` and `two` four times beside `SIDES`. The round names stand in the refusal of `parse_round` and in two help texts, and `page.rs:67` lists the kinds that `KINDS` holds.
- **Counter**: The two help texts need a constant that the CLI types can reach; if that is not wanted, they stay and only the refusal moves.
- **Instances**: the sites above; swept `const (BY_USER|NEW|MUST_HAVE_BY|PART_HOW|NONE|NO_DIFFERENCE|SIDES)`, `directions or finished` and `change-<`; complete for source
- **Impact on plan / report**: Touches `tasks/surfaces.rs`, `surface_brief.rs`, `page.rs`, `critique_score.rs`, `surface_round.rs`, `emit.rs`, `cli/types/plan.rs`.

18. **Small helpers within the design module**

- **Library/API or file**: `tomlctl/src/design/mod.rs:534` and `tomlctl/src/design/looks.rs:44`; `tomlctl/src/design/looks.rs:174` `literal` and `tomlctl/src/design/passages.rs:27` `pattern`
- **Source**: the four sites
- **Evidence-grade**: high
- **Finding**: Keep one function for "the files git lists that are on the disk" and one for a literal regex, both in `design/mod.rs`.
- **Details**: The first pair carries the same comment, that git still lists a file deleted from the disk. The second pair has the same body and the same panic text.
- **Counter**: One copy tests `exists` and the other `is_file`; they differ only for a listed path that is now a folder, where `is_file` is the safer test.
- **Instances**: the four sites; swept `exists\(\)\);`, `is_file` and `Regex::new`; complete for `src/design`
- **Impact on plan / report**: Touches the three files.

19. **Test helpers**

- **Library/API or file**: `tomlctl/tests/plan_critique.rs:924` `PairRig::write`; `tomlctl/tests/plan_page.rs:627` `directions_stand_beside_todays_screen_with_the_critics_word`
- **Source**: `tomlctl/tests/plan_critique.rs:91` `Rig::write`; `tomlctl/tests/plan_page.rs:215` `Rig::judge`
- **Evidence-grade**: high
- **Finding**: Use one free `write(root, path, text)` in `plan_critique.rs`, and let `Rig::judge` take the note for a reading with fewer candidates so that the directions test can call it.
- **Details**: The two `write` methods have the same body. The directions test opens the round, reads `key.toml`, fills the letters, writes each note and reads the round, as `judge` does, because `judge` gives the smaller readings the fixed text `ALONE`.
- **Counter**: The directions test also checks what `open` printed, so `judge` would have to return it.
- **Instances**: the two pairs; read all changed test files in full; complete within each file
- **Impact on plan / report**: Tests only, lowest priority.

Coverage: read in full the diff of every tracked file named and every untracked one, except that long lines of the stored example page were cut. Checks run: `git diff HEAD`, `git status --porcelain`, `tomlctl owners list --touching` for each changed file, `tomlctl backlog list --grep`, and pattern searches over `tomlctl/src` and `tomlctl/tests`; no build, test or lint. Ruled out: `fixtures/drive/plan-page.html` (generated, and `finished_page_is_the_stored_example` holds it to the template); a file-writing helper and a refusal reader in each test file (the suite's existing convention, with no shared helper in `tests/common`); base64 and size parsing in source (no other copy); the block reader of `run_note.rs` and `capture::measure` (shared, not copied); `before_settled` in `next.rs` (its outcome rule differs from its neighbours'); `distinct` in `run_look.rs` (also trims and drops blanks, unlike the private `dedup_keep_order`); the cut in `squeezed` (`truncate_text` marks a cut differently); unknown-key checks over TOML tables and test pairs (different types and messages); the audited-store refusal (its wording names the action); the note path and look keys in two reference pages (each page documents its own verb).
