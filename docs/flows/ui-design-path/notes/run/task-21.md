Status: done — specimens.html shows pairs to choose between and ends with one line to paste, specimens.md says how to fill it, and the self-test drives it

```toml run-note
files_touched = [
  "claude/skills/design-language/assets/specimens.html",
  "claude/skills/design-language/references/specimens.md",
  "claude/skills/ui-capture/fixtures/drive/specimens.js",
  "claude/skills/ui-capture/fixtures/self-test.sh",
]

[[deviations]]
what = "The data block is a run of template elements, not a script holding a list"
why = "Pasted markup and styles then need no escaping. A JSON list would need every quote escaped, and a script string breaks on backslashes and backticks."

[[deviations]]
what = "Each HTML specimen is drawn in an iframe of its own"
why = "The project's :root, body and class names then work as pasted and cannot leak into the page or the other specimen. A shadow root would need :root rewritten. The cost is that the geometry probe does not see inside the frames, so the drive script checks the example specimens for cut content and specimens.md tells the session to look at its own."

[[deviations]]
what = "A key marks the choice and Enter goes on, rather than the key moving straight to the next pair"
why = "The task answers a pair first and writes its note second, which leaves no room for the note if the key moves on."

[[deviations]]
what = "A pair too wide to stand side by side is put one below the other, and a pair can be skipped"
why = "A wide terminal grid would otherwise be cut, and a skipped pair is a different answer from neither."

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 21"
result = "pass"
```

## What changed

`specimens.html` (new): the pairs stand at the top between two comments, with a `shared` template for token values and one template per pair. The page shows one pair at a time in frames of equal size, takes 1, 2, 0 and `n` for the note, and ends with a line such as `Specimens | next tide: 2 (next tide marked by size), note "..." | row height: neither`. The specimens' names appear only in that line. A specimen that is one picture opens at full size on a click. Its two example pairs are of the invented tide app that document.md uses. It fetches and stores nothing; the Copy button writes to the clipboard only when pressed.

`specimens.md` (new): what makes a pair fair, how to put the question, how to fill the page, what a QML or terminal project shows, looking before the user does, and reading the answer line.

`drive/specimens.js` (new) and `self-test.sh`: the drive answers the first pair with 2 from inside a specimen, types a note containing a digit key press that must not count, answers the second with 0, and reads the line. It also checks that both example pairs stand whole and at one size.

## Checked by hand

- Opened from disk in headless Firefox Nightly 164.0a1: both example pairs, the picked state, the answer line reached by key, and a wide text grid that stacks. In the Firefox run of the drive the second pair was not measured, because the page was read before its frames had loaded; the second pair was looked at in a separate render.
- In Chromium: a picture opens at its full size and closes on a click.
- Not checked: the Copy button and moving on with a real Enter key press, since both need a real user action.

## For the session's skill

`SKILL.md` can point at `references/specimens.md`. It says that a filled page lives in the session's scratchpad directory and is never committed.
