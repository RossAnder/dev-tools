Status: done — `tomlctl plan page --kind directions|finished` writes one local HTML file with its pictures inside it, and self-test.sh drives a stored example of it

```toml run-note
files_touched = [
  "tomlctl/src/plan/page.rs",
  "tomlctl/src/plan/page.html",
  "tomlctl/src/plan/mod.rs",
  "tomlctl/src/plan/dispatch.rs",
  "tomlctl/src/plan/critique.rs",
  "tomlctl/src/plan/run_look.rs",
  "tomlctl/src/cli/types/plan.rs",
  "tomlctl/src/cli/types/mod.rs",
  "tomlctl/README.md",
  "tomlctl/tests/plan_page.rs",
  "tomlctl/tests/it.rs",
  "tomlctl/tests/output_options.rs",
  "tomlctl/tests/capabilities.rs",
  "claude/skills/tomlctl/references/plan-surface.md",
  "claude/skills/tomlctl/references/plan.md",
  "claude/skills/tomlctl/references/capabilities.md",
  "claude/skills/tomlctl/SKILL.md",
  "claude/skills/ui-capture/fixtures/drive/plan-page.js",
  "claude/skills/ui-capture/fixtures/drive/plan-page.html",
  "claude/skills/ui-capture/fixtures/self-test.sh",
]

[[deviations]]
what = "a picture stands at its real size only up to the width of its column, and a click opens it at its full size"
why = "two or more wide screens at their real size do not fit side by side, and a click that opens a picture larger needs one shown smaller"

[[deviations]]
what = "when no row of the document's table names a new part's job in the same words, the page shows up to two rows that share the most words and says they are only the closest"
why = "both texts are free prose, so an exact match alone would often hide the shared part the user has to see"

[[deviations]]
what = "the builder's answer on a part is each recorded deviation that names the part, and the page says when there is none"
why = "the run note has no key of its own for such an answer"

[[deviations]]
what = "the page names each state whose picture changed since the critic read it, and lists the breaks measured in such a picture under what blocks"
why = "the critic's word would otherwise be read as a word on a picture it never saw"

[[deviations]]
what = "a surface whose old screen the user kept is one line, and one answered `land` or `change` before says so"
why = "a second page after a change would ask again about something already settled"

[[deviations]]
what = "files that could not be read for looks are told by ending and count, as `1 file ending in .ts`, and by name only where the search names them"
why = "that is what the search in design/looks.rs reports"

[[deviations]]
what = "a word of the critic is given with its round and reading, and a folded list says what each letter stood for"
why = "the critic knows the candidates by letters alone, and the letters change places between readings"

[[deviations]]
what = "the light and dark check sets `color-scheme` on the page in place of the reader's setting"
why = "render.sh --drive cannot change the setting; the page takes every colour from light-dark(), which follows color-scheme, and the check also reads that the page declares both"

[[tangential]]
kind = "debt"
area = "tomlctl/src/plan/page.rs"
summary = "base64 encoding is now written twice in the workspace, here and in glimpse/src/clipboard.rs"
why = "glimpse links tomlctl as a library, so one of the two could serve both"
proposal = "export the encoder from tomlctl's library and drop glimpse's copy"

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 18"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-fail-fast -E 'test(/^plan_page::/) + test(/^plan_critique::/) + test(/^output_options::/) + test(/^capabilities::/) + test(/critique/) + test(/every_test_file/) + test(/command_lint/)'"
result = "pass"

[[checks]]
command = "cargo clippy --manifest-path tomlctl/Cargo.toml --all-targets"
result = "pass"
```

## What changed

- `page.rs`, `page.html` (new): the verb and its template. Every text from a note, a store or a capture is escaped
  where it enters the page. The file goes to `.implement-runs/<slug>/pages/<milestone>-<kind>.html`.
- `critique.rs`: the reader of `critique.json`, the walk back to the round that landed, the count of changes asked and
  the listing of drawn directions are now functions the page calls too, and the round's key can be read by it. What
  `plan critique` does is unchanged.
- `run_look.rs`: `attempts_building` is open to the page, so both name the same departures and patterns.
- `drive/plan-page.html` (new) is the page the verb writes from the invented library of `tests/plan_page.rs`. After a
  wanted change to the page, run the test `plan_page::finished_page_is_the_stored_example` once with
  `PLAN_PAGE_WRITE_EXAMPLE=1` to write it again.
- `drive/plan-page.js` (new) and `self-test.sh`: the click, the second click and the two colour settings.
- `plan-surface.md` holds the verb's reference. Its sentence on a state's captured name was wrong for a project's first
  theme and is corrected. `plan.md` now also points to the references of `plan surface` and `plan critique`.

Request Q3 asked for `critique.rs`, `run_look.rs` and `references/capabilities.md`; all three were granted. It was
posted before the last edits in this task's own files, not after them.

The hand-run selection ran 144 tests, all passing. The whole suite was not run. The finished page was looked at in
both colour settings in Chromium. The directions page was checked by its tests only and not looked at, and neither
page was opened in Firefox. Clippy warns of the unused import in `tomlctl/src/capture/compare.rs`, already reported.

## For the rows that build on this

- `finished` is refused while a surface has no capture in `final/`, and `directions` while no surface has a direction
  with a capture. A surface with none beside one that has some gets a line saying so.
- Run `plan run notes` before the finished page, or it says that no note of the builder is recorded.
- A builder who declines a critic's part has to name that part in a deviation, or the page says the note gives no
  answer.
- The looks are searched in the surface's `paths`; with none set the page says it did not search.
