Verdict: Three duplicates: the path-glob rule is retold in four reference pages without the exception `claude/skills/tomlctl/references/owners.md:52` gives, the "Seen by mistake" search at `tomlctl/src/plan/critique.rs:1055` passes over the heading reader in `tomlctl/src/plan/check.rs:295`, and the `not_blind` row is built twice.

```toml sources
read_at = "e0393695193c098673a443daf41d542214079d12"
dirty = ["claude/skills/tomlctl/references/design.md", "claude/skills/tomlctl/references/gates-config.md", "claude/skills/tomlctl/references/generated.md", "claude/skills/tomlctl/references/plan-critique.md", "claude/skills/ui-capture/SKILL.md", "tomlctl/src/plan/critique.rs", "tomlctl/src/plan/critique_score.rs"]

[[source]]
path = "claude/skills/tomlctl/references/owners.md"
line = 52
claim = "The older wording of the path-glob rule, which says when an escape is needed"

[[source]]
path = "claude/skills/tomlctl/references/gates-config.md"
line = 44
claim = "New shorter wording, without the exception"

[[source]]
path = "claude/skills/tomlctl/references/generated.md"
line = 21
claim = "New shorter wording, without the exception"

[[source]]
path = "claude/skills/tomlctl/references/design.md"
line = 58
claim = "New shorter wording, without the exception"

[[source]]
path = "claude/skills/ui-capture/SKILL.md"
line = 31
claim = "New shorter wording, without the exception"

[[source]]
path = "tomlctl/src/generated.rs"
line = 40
claim = "One matcher behind all five keys: the text must parse as a glob, and the literal match is on the whole entry"

[[source]]
path = "tomlctl/src/plan/critique.rs"
line = 1055
claim = "The new search for the section, a prefix test on every line"

[[source]]
path = "tomlctl/src/plan/check.rs"
line = 295
claim = "The existing reader of a section by its heading, which skips fenced lines"

[[source]]
path = "tomlctl/src/plan/critique.rs"
line = 1527
claim = "The `not_blind` row as `read` builds it"

[[source]]
path = "tomlctl/src/plan/critique_score.rs"
line = 157
claim = "The `not_blind` row as `score` builds it"

[[source]]
path = "claude/skills/tomlctl/references/plan-critique.md"
line = 180
claim = "The two rows are documented as one shape"
```

```toml duplicates
[[duplicate]]
what = "The rule for writing a path with brackets in a config's path glob, and when it must be escaped"
copies = ["claude/skills/tomlctl/references/owners.md:52", "claude/skills/tomlctl/references/gates-config.md:44", "claude/skills/tomlctl/references/generated.md:21", "claude/skills/tomlctl/references/design.md:58", "claude/skills/ui-capture/SKILL.md:31"]
home = "claude/skills/tomlctl/references/owners.md"
class = "differs"
shipped = false
older = true
own = true

[[duplicate]]
what = "Finding whether a markdown note has a section under a given heading"
copies = ["tomlctl/src/plan/critique.rs:1055", "tomlctl/src/plan/check.rs:295"]
home = "tomlctl/src/plan/check.rs"
class = "passed-over"
shipped = true
older = true
own = true

[[duplicate]]
what = "The `{reading, note}` row that lists a reading whose critic was not blind"
copies = ["tomlctl/src/plan/critique.rs:1527", "tomlctl/src/plan/critique_score.rs:157"]
home = "tomlctl/src/plan/critique.rs"
class = "other"
shipped = true
older = false
own = true
```

## Answer

1. **Path-glob rule, `differs`.** All five keys use one matcher, but only `owners.md:52` says an escape is needed for a literal bracket beside a wildcard, or for a path that does not parse as a glob. The four new copies say a path may be written as it is and stop there. `owners.md` has the better text. Keep the full rule there and have the other four link to it, or give all five the same words.
2. **Section search, `passed-over`.** `read_note` tests each line for the prefix `## Seen by mistake`. `check::design_section_in` already finds a section by heading and skips fenced code, so it is the better one, with one trade-off given below.
3. **`not_blind` row, `other`.** `read` and `score` each build the same two-key object. `not_blind_in` in `critique_score.rs` is the clearer form, but one builder belongs beside `Note` in `critique.rs`. It is small and could be dropped.

The change also removes copies: the `grep` for the section in four pages, the walk back from `stands` in `surface-loop.md`, and the second id-clash rule in `surface.rs`.

- **Library/API or file**: `claude/skills/tomlctl/references/gates-config.md:44`, `paths`
- **Source**: `tomlctl/src/generated.rs:40` (`PathGlob::new`, `matches`); `claude/skills/tomlctl/references/owners.md:52`
- **Evidence-grade**: high
- **Finding**: Four pages give the path-glob rule without its exception, so a reader of them can write an entry that silently matches nothing.
- **Details**: `matches` accepts the glob or the whole entry spelled out. So `web/[slug]/*.css` does not match `web/[slug]/a.css`: the brackets are read as a character class, and the literal comparison fails on the `*`. An entry that does not parse as a glob is refused by `PathGlob::new`, although the four pages say a path may be written as it is.
- **Counter**: This falls if the short wording is meant only for whole paths and a reader is expected to know glob escapes; no comment or page found says so.
- **Instances**: `owners.md:52`, `gates-config.md:44`, `generated.md:21`, `design.md:58`, `ui-capture/SKILL.md:31`; searched `claude/` for `written as it is`, `An escape still works`, `[[]slug` and `is folded`; complete for those strings. The `report` glob at `gates-config.md:86` uses another matcher and is no copy.
- **Impact on plan / report**: A prose fix in four files, with `owners.md` as the source of the words.

- **Library/API or file**: `tomlctl/src/plan/critique.rs:1055`, `read_note`
- **Source**: `tomlctl/src/plan/check.rs:295` (`design_section_in`), `:428` (`titles`), `:443` (`atx_heading`); `tomlctl owners list` names `check.rs` for "finding a brief or design section by its heading" and `tomlctl/src/tasks/markdown.rs` for "which markdown lines are fenced code"
- **Evidence-grade**: medium
- **Finding**: The section search is a weaker second version of an owned helper; call `check::design_section_in` on the note's text, read lossily, with the anchor `seen-by-mistake`.
- **Details**: The prefix test counts a heading quoted inside a fenced block as the section, and misses one at another level or in other capitals. The helper handles both. Reading with `String::from_utf8_lossy`, as `run_notes::read_note` does, would keep the case the byte search exists for, a note that is not valid UTF-8.
- **Counter**: The prefix test also catches `## Seen by mistake: <text>` and a heading after an unclosed fence, which the helper would miss; if critics write either, the byte search is the safer one. Not run: the tests `read_lists_the_notes_whose_critic_was_not_blind` and `read_lists_a_note_that_was_not_blind_and_cannot_be_read` against the replacement.
- **Impact on plan / report**: A few lines in `critique.rs`; no change to `check.rs`, since the function is already `pub(crate)`.

- **Library/API or file**: `tomlctl/src/plan/critique_score.rs:157`, `not_blind_in`
- **Source**: `tomlctl/src/plan/critique.rs:1527`; `claude/skills/tomlctl/references/plan-critique.md:180`, "as `read` lists them"
- **Evidence-grade**: high
- **Finding**: The row of a reading that was not blind is built in two places that are documented as one shape.
- **Details**: Both build `{"reading", "note"}` from a reading's number and note path when `Note::not_blind` is set. A key added to one would have to be added to the other.
- **Counter**: Each copy is a single `json!` line, so a shared builder may save nothing.
- **Impact on plan / report**: Optional.

Coverage: read in full the diff of every listed file except the two long capability rows of `flow-preflight/SKILL.md`, which were cut in the output, and `host.html`; read `surface_round.rs` and `tasks/markdown.rs` to their tests, and the changed functions of the other Rust files; ran the `owners list --touching` listing and searches for run steps, blindness wording, round names, glob wording, note readers and heading readers. No build or test was run. Ruled out: the list of runs that belong to an elaboration, told in `stage.rs` and several pages, which agree; the printed "relaunch or abandon" hint beside "never relaunched" for `directions:<id>`, since that page's rule quotes the hint and then refines it for each step; the "Was the critic blind?" paragraphs, which ask different things of different readers; the heading text in `ui-critic.md` and `critique.rs`, the two ends of one contract; `critique::read_note` and `run_notes::read_note`, which read under different path rules; `version` in `open` and `landed` in `plan next`, both taken from `Versions`; the repeated `plan run start` and `finish` commands, and test setup, which agree and serve their reader there; `host.html`, whose file name is what it tests.
