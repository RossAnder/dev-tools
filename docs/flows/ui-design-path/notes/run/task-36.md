Status: done — the answer page asks the twelve pairs by key with no label of ours and ends in one line, and the self-test drives it

```toml run-note
files_touched = [
  "claude/skills/ui-critique/pairs/answers.html",
  "claude/skills/ui-capture/fixtures/drive/answers.js",
  "claude/skills/ui-capture/fixtures/self-test.sh",
]

[[deviations]]
what = "The sides are called left and right and picked with the arrow keys, not 1 and 2 as on the specimen page"
why = "The folders are called one and two, and no side name may show. The two therefore stay beside each other in a narrow window too, where they get smaller instead of stacking"

[[deviations]]
what = "The pairs are asked in a fixed order that is not the folders' order, and the line names each by a word from its job"
why = "In folder order the count '3 of 12' would be the pair number, and the line itself stands on the page. The cost is that saving the line needs the PAIRS list in the page's script"

[[deviations]]
what = "A terminal grid is shown in a frame that holds the stored text file, scaled to its side"
why = "A page opened from disk may not read a text file in Firefox. A copy of the grid inside the page would load nothing from beside it and could drift from the capture"

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 36"
result = "pass"
```

## What changed

- `claude/skills/ui-critique/pairs/answers.html`: one pair at a time, with its job and what both screens show. The arrow keys pick the better side and 0 says there is no real difference. 1 and 2 mark the left as dull or as using a wrong part, 3 and 4 the right. `n` opens a note and Enter goes on. A picture opens at its full size on a click. The last screen gives the line and says how many pairs were skipped.
- `claude/skills/ui-capture/fixtures/drive/answers.js`: answers all twelve by key. For each pair it reports the job, the state and the two files loaded, and any label, any answer already marked, any picture that did not load and any two sides of unequal size.
- `claude/skills/ui-capture/fixtures/self-test.sh`: `test_answers` compares that with the twelve briefs and the stored captures, and the last line with the one expected. The planted breaks would show up as extra pairs.

## Saving the pasted line

Each entry reads like `batteries: left, right is dull, right uses a wrong part, note "..."`.

- The name maps to its folder through `PAIRS` in the page's script.
- Left is always `one` and right is always `two`.
- `no difference` is `none`, and `skipped` is no answer yet.
- `answers.toml` has no field for a note.

The comment at the top of the page says the same, but for the note. The test set's reference page could point there.

## Checked by hand

- Firefox Nightly, headless and with the page opened from disk, drew a picture pair, both terminal pairs and the last screen. One terminal pair was seen in its dark setting. The keys were pressed only in Chromium, by the self-test.
- With the word "one" planted in a picture's description, the drive script reported the label.
- The drive cannot see inside a terminal frame, since the browser keeps it closed to the page. The self-test checks that the file exists, and the drawn text was looked at.
