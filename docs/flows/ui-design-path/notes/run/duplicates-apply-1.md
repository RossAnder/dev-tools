Verdict: seven duplicates remain: four in shipped Rust, of which three already behave differently (config globs `tomlctl/src/design/mod.rs:172`, `url(` test `tomlctl/src/design/looks.rs:336`, quote comparison `tomlctl/src/plan/critique.rs:1232`) and one is a rule written twice (`tomlctl/src/plan/surface.rs:274`), and three in prose; the copies F218 to F227 name are gone.

```toml sources
read_at = "ddf8a0a520548c7c36bcb2e1d8750895efb44589"
dirty = ["tomlctl/src/design/mod.rs", "tomlctl/src/generated.rs", "tomlctl/src/design/looks.rs", "tomlctl/src/plan/critique.rs", "tomlctl/src/design/passages.rs", "tomlctl/src/plan/surface.rs", "tomlctl/src/plan/surface_round.rs", "claude/skills/tomlctl/references/plan-surface.md", "claude/skills/design-language/references/grades.md", "claude/skills/plan-engine/references/ui-directions.md", "claude/skills/tomlctl/references/plan-critique.md", "claude/skills/implement-engine/references/finished-look.md", "claude/skills/plan-engine/references/open-and-challenge.md", "claude/skills/plan-engine/scripts/fanout-check.sh"]

[[source]]
path = "tomlctl/src/design/mod.rs"
line = 172
claim = "PathGlob::matches also takes the path an entry spells out"

[[source]]
path = "tomlctl/src/generated.rs"
line = 66
claim = "PathGlobs::is_match and touches_when match by the glob alone"

[[source]]
path = "tomlctl/src/generated.rs"
line = 95
claim = "path_glob says it reads a glob as every config does"

[[source]]
path = "claude/skills/tomlctl/references/owners.md"
line = 52
claim = "in owners.toml a literal bracket has to be escaped"

[[source]]
path = "tomlctl/src/design/looks.rs"
line = 336
claim = "the new test for standing inside url(, any case, space allowed, no quotes"

[[source]]
path = "tomlctl/src/design/looks.rs"
line = 651
claim = "the older test for the same, lower case only, quotes allowed, no space"

[[source]]
path = "tomlctl/src/plan/critique.rs"
line = 1232
claim = "two quotes are compared by a raw word count and says in either direction"

[[source]]
path = "tomlctl/src/design/passages.rs"
line = 329
claim = "says compares by a key without Markdown and blockquote marks"

[[source]]
path = "tomlctl/src/plan/surface.rs"
line = 274
claim = "check_shape refuses an id ending in a numbered round's word"

[[source]]
path = "tomlctl/src/plan/surface_round.rs"
line = 161
claim = "share_a_note finds the same clash between any two stored surfaces"

[[source]]
path = "claude/skills/tomlctl/references/plan-surface.md"
line = 24
claim = "the reference states both rules"

[[source]]
path = "claude/skills/design-language/references/grades.md"
line = 3
claim = "which grade holds for a surface reached by a passage alone"

[[source]]
path = "claude/skills/plan-engine/references/ui-directions.md"
line = 71
claim = "the same rule, added by this change"

[[source]]
path = "claude/agents/direction-builder.md"
line = 32
claim = "the same rule, there before"

[[source]]
path = "claude/skills/tomlctl/references/plan-critique.md"
line = 130
claim = "when the word on the whole build is carried and when it is new"

[[source]]
path = "claude/skills/implement-engine/references/finished-look.md"
line = 127
claim = "the same rule, retold"

[[source]]
path = "claude/skills/plan-engine/references/open-and-challenge.md"
line = 187
claim = "what the fan-out check leaves out and when HEAD may move"

[[source]]
path = "claude/skills/plan-engine/scripts/fanout-check.sh"
line = 3
claim = "the same list, shorter, in the script's header"
```

```toml duplicates
[[duplicate]]
what = "What an entry of a project config matches: the design home's PathGlob now also takes the path an entry spells out, such as web/[slug]/a.css, while PathGlobs, which reads the other configs, still takes the brackets as a class"
copies = ["tomlctl/src/design/mod.rs:172", "tomlctl/src/generated.rs:66", "tomlctl/src/generated.rs:82"]
home = "tomlctl/src/generated.rs"
class = "differs"
shipped = true
older = true
own = true

[[duplicate]]
what = "Whether a position stands just inside url(: one test ignores letter case and space but not quotes, the other ignores quotes but not letter case or space"
copies = ["tomlctl/src/design/looks.rs:336", "tomlctl/src/design/looks.rs:651"]
home = "tomlctl/src/design/looks.rs"
class = "differs"
shipped = true
older = true
own = true

[[duplicate]]
what = "What makes two quotes of a design rule the same words: critique.rs counts raw words, marks included, where passages.rs compares by a key without the marks"
copies = ["tomlctl/src/plan/critique.rs:1232", "tomlctl/src/design/passages.rs:329"]
home = "tomlctl/src/design/passages.rs"
class = "differs"
shipped = true
older = true
own = true

[[duplicate]]
what = "That two surfaces may not have one path for their critic's notes: refused by how an id ends, and again by comparing the note names of all stored surfaces, which covers the first"
copies = ["tomlctl/src/plan/surface.rs:274", "tomlctl/src/plan/surface_round.rs:161"]
home = "tomlctl/src/plan/surface_round.rs"
class = "rule-twice"
shipped = true
older = true
own = true

[[duplicate]]
what = "Which grade holds for a surface whose files are in no area but which is held to a passage an area names"
copies = ["claude/skills/design-language/references/grades.md:3", "claude/skills/plan-engine/references/ui-directions.md:71", "claude/agents/direction-builder.md:32"]
home = "claude/skills/design-language/references/grades.md"
class = "other"
shipped = false
older = true
own = true

[[duplicate]]
what = "When a critique's word on the whole build is carried from the round before, and when it is new and speaks of the states in judged_on"
copies = ["claude/skills/tomlctl/references/plan-critique.md:130", "claude/skills/implement-engine/references/finished-look.md:127"]
home = "claude/skills/tomlctl/references/plan-critique.md"
class = "other"
shipped = false
older = false
own = true

[[duplicate]]
what = "What the fan-out check leaves out and which commits may move HEAD"
copies = ["claude/skills/plan-engine/references/open-and-challenge.md:187", "claude/skills/plan-engine/scripts/fanout-check.sh:3"]
home = "claude/skills/plan-engine/references/open-and-challenge.md"
class = "other"
shipped = false
older = true
own = true
```

## Answer

1. **Config globs** (`differs`): the design copy is the better matcher, since it takes `[slug]` as written. Its home is `generated.rs`, the recorded owner of glob matching.
2. **Inside `url(`** (`differs`): neither copy is whole. One helper in `looks.rs` should ignore case, space and quotes.
3. **Same quote** (`differs`): the key in `passages.rs` is the better. `critique.rs` should call a comparison kept there.
4. **Shared note names** (`rule-twice`): `share_a_note` is the better, since it covers the id-ending rule and more.
5. **Grade by passage** (`other`): `grades.md` is the better; it is the recorded owner of what a grade changes.
6. **Word on the whole** (`other`): `plan-critique.md` is the better, since it gives every round.
7. **Fan-out exclusions** (`other`): `open-and-challenge.md` is the better, since it is complete and gives reasons.

F218 to F227: the helpers now exist once and the named sites call them. No old copy was found at those sites.

## Findings

- **Library/API or file**: `tomlctl/src/design/mod.rs:172` `PathGlob::matches`; `tomlctl/src/generated.rs:66` `PathGlobs::is_match`, `:82` `touches_when`
- **Source**: the two files; `claude/skills/tomlctl/references/owners.md:52`; `tomlctl owners list`, O105 and O259
- **Evidence-grade**: high
- **Finding**: `needs-plan` The rule for what a config entry matches was improved in the design copy only, so one spelling means two things across the project's configs.
- **Details**: `PathGlob` now adds `path_key(path) == self.literal`. `PathGlobs` serves `generated.toml`, `gates.toml`, `owners.toml` and the `paths` of `ui-capture.toml`, and has no such step; nor has the bare matcher of `[[shapes]]` in `tomlctl/src/ui_capture.rs`. An entry `web/[theme]/tokens.css` therefore works in `design.toml` and matches nothing in the others, though `path_glob` says it reads a glob "as every config reads one".
- **Counter**: `owners.toml` documents escaping a bracket, so keeping the stricter rule there may be deliberate; an escaped entry must go on matching, and `touches` for folders needs its own look.
- **Instances**: `design/mod.rs:PathGlob::matches`, `generated.rs:PathGlobs::is_match`, `generated.rs:PathGlobs::touches_when`, `ui_capture.rs:load_shapes`; swept `PathGlob|path_glob|GlobMatcher` over `tomlctl/src`; complete for config globs. The review modules' matchers were not compared.
- **Impact on plan / report**: one matching rule in `generated.rs`, used by `PathGlob` and `PathGlobs`.

- **Library/API or file**: `tomlctl/src/design/looks.rs:336` `Page::drop_comments`; `:651` `hex`
- **Source**: both sites read; task 68 to 81 run notes list the older one as `followed`, not called
- **Evidence-grade**: high
- **Finding**: The change wrote a second test for "just inside `url(`", and the two disagree.
- **Details**: The new one trims space and ignores letter case, but does not look past a quote. The older one looks past quotes, but needs lower-case `url(` with no space, so by reading `URL(#abc)` and `url( #abc )` still count as colours.
- **Counter**: a quoted address may not need the comment test, if strings are handled before `drop_comments` runs; that would excuse the quote difference, not the case and space ones.
- **Instances**: `looks.rs:drop_comments`, `looks.rs:hex`; swept `url\(` in `looks.rs`; complete
- **Impact on plan / report**: one private helper in `looks.rs`.

- **Library/API or file**: `tomlctl/src/plan/critique.rs:1232` `quotes_the_same`; `tomlctl/src/design/passages.rs:329` `says`, `:42` `QUOTE_MARKS`
- **Source**: both sites read; the run note of task 63 says a comparison by the key needed a new function in `passages.rs`, which that task did not hold
- **Evidence-grade**: medium
- **Finding**: Two quotes of one rule are compared by a word count that includes the marks `says` was changed to ignore.
- **Details**: `judge` folds a quote to one line, so `> Nothing scrolls\n> sideways` becomes five words with a `>` in the middle. `Nothing scrolls sideways` is three. The document check accepts both quotes, but by reading `quotes_the_same` calls them different, so one blocker would be listed twice.
- **Counter**: a test in which two readings quote one blockquoted rule, one with its marks, and `blockers` holds one entry. It was not run.
- **Impact on plan / report**: a `same_quote` beside `says`, built on `key` without the closing mark, and given the quote before it is folded to one line.

- **Library/API or file**: `tomlctl/src/plan/surface.rs:274` `check_shape`; `tomlctl/src/plan/surface_round.rs:161` `share_a_note`, called at `surface.rs:148`
- **Source**: both sites read; `tomlctl/tests/plan_surface.rs`, `id_ending_like_a_round_is_refused_with_the_reason`
- **Evidence-grade**: high
- **Finding**: The rule that two surfaces may not share a note path is written twice, and the new form covers the old.
- **Details**: `share_a_note` compares `<milestone>-<surface>` stems and tests for a `NUMBERED` word after the shorter one, in either order of writing. `x-change` beside `x` is one of its cases. `plan-surface.md:24` states both rules too.
- **Counter**: the id-ending refusal comes before any clash exists and has its own test, so the user may want to keep it as an early, simpler refusal. Dropping it lets `cart-change` in until a `cart` is written.
- **Impact on plan / report**: drop the ending check with its test and its sentence in `plan-surface.md`, or keep it on purpose with a comment saying so.

- **Library/API or file**: `claude/skills/design-language/references/grades.md:3`; `claude/skills/plan-engine/references/ui-directions.md:71`; `claude/agents/direction-builder.md:32`
- **Source**: the three passages; `tomlctl owners list`, O41
- **Evidence-grade**: high
- **Finding**: This change wrote the grade-by-passage rule in two files, and a third held it already.
- **Details**: All three agree today. `ui-directions.md` links to `grades.md` in the next paragraph, so it can point there. The agent body may need its own copy, since it is given no link to `grades.md` at that step.
- **Counter**: a reader at that step who does not open `grades.md` would take the project's grade.
- **Impact on plan / report**: prose only.

- **Library/API or file**: `claude/skills/tomlctl/references/plan-critique.md:130`; `claude/skills/implement-engine/references/finished-look.md:127`
- **Source**: both passages
- **Evidence-grade**: high
- **Finding**: Both say when the word on the whole is carried and when it is new.
- **Details**: They agree. `finished-look.md` also holds an instruction of its own, to tell the carried word and never one from the new notes, which stays there.
- **Counter**: the orchestrator may need the rule at that step without a second file.
- **Impact on plan / report**: prose only.

- **Library/API or file**: `claude/skills/plan-engine/references/open-and-challenge.md:187`; `claude/skills/plan-engine/scripts/fanout-check.sh:3`
- **Source**: both passages; `tomlctl owners list`, "what the fan-out check leaves out"
- **Evidence-grade**: high
- **Finding**: This change added `.implement-runs/` to two lists of the same exclusions.
- **Details**: The script's header leaves out that the flow's own store is always excluded, which the reference says. The header could name the reference instead.
- **Counter**: a script's header is the usual place to say what it skips.
- **Impact on plan / report**: prose only.

Coverage: read the whole diff of the listed files (documentation lines cut at 2,500 to 3,500 characters) and the eight untracked fixture pages in full, the surrounding code of each candidate, the worker run notes 60 to 65 in full and the reuse and tangential entries of 66 to 81, F218 to F227, and the owner record for every listed path; no test or build was run. Swept `tomlctl/src` for file deletion, unknown-key refusals, JSON-object refusals, the critique's and the capture check's words, captured names, milestone filters and same-text checks. Ruled out: `keep_log` in `gate/run_list.rs`, a rename; `parse_new` in `concern_owners.rs`, which sorts keys one by one; the top-level key check of `gates_config.rs`, which F222 leaves out; the `--opens` loop of `design passages`, which F221 leaves out; `run_look.rs`'s own "holds no surface" text, which lists what is held; the "not dropped, not committed" filter in `plan/check.rs` and `check/surfaces.rs`, which would change for different reasons; `WORD` beside the keys `word_of` writes, one unit pinned by a test; `coverOf` and `raisedCoverOf`, which walk different things; the path tests of `ui-judge.js` and `ui-directions.js`, which take different kinds of path; `plan-page.html`, generated from `page.html`; the probe versions, a deliberate pair; the plan-next key list in `reentry.md`, which links its owner; setup repeated between tests in `plan_page.rs`.
