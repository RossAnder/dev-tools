Status: done — a Workflow that shows the critic each test pair in both orders, and the page that says when to run it and what passes, are in place and tested with stubbed critics; no live critic has been run

```toml run-note
files_touched = [
  "claude/workflows/ui-judge.js",
  "claude/workflows/tests/ui-judge.test.mjs",
  "claude/skills/ui-critique/references/test-set.md",
  "pi/tests/workflow-host.test.mjs",
  "scripts/shared-blocks.toml",
]

[[deviations]]
what = "the args hold one flat list of folders, `pairs`, instead of the pairs and the breaks apart"
why = "the script then cannot tell which folder is a planted break, and it refuses an entry that is anything but a plain path. Two lists would have let it check the counts of twelve and three; test-set.md states them instead"

[[deviations]]
what = "a critic that dies is not started again by the script; the page says to launch its pair once more into the same run directory"
why = "the outcome asks that it be named, and a retry inside the script would hide how often it happens"

[[deviations]]
what = "test-set.md says what the mark is when the user marks other than four pairs as dull or wrong: three quarters, rounded up, and not tested when there are none"
why = "the pass mark says 3 of 4, and the counts follow the user's answers, which are not in yet"

[[tangential]]
kind = "debt"
area = "claude/skills/ui-critique/pairs/breaks"
summary = "The folder's name tells the critic that a pair is a planted break"
why = "`--pair .../pairs/breaks/2` is in its prompt, and `surface-args` prints the same path for each candidate. It does not say which side is broken, but the count of named breaks is a little easier to reach than it should be"
proposal = "Move the three folders to neutral numbers, such as pairs/13 to pairs/15. The `[[break]]` entries in answers.toml already tell them apart by themselves; draw.sh, self-test.sh, test-set.md and the plan's record of a test pair name the present folder"

[[tangential]]
kind = "debt"
area = "claude/agents/ui-critic.md"
summary = "Nothing points an editor of the critic or of judging.md to references/test-set.md"
why = "the page says to run the set after such an edit, and somebody who does not know the page will not"
proposal = "Name the page in CLAUDE.md or in the engine text that covers UI work, not in the skill's own text, which the critic reads"

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 25"
result = "pass"

[[checks]]
command = "node --test claude/workflows/tests/ui-judge.test.mjs pi/tests/workflow-host.test.mjs"
result = "pass"
```

## What changed

- `claude/workflows/ui-judge.js` (new): args `{run_dir, pairs}`. One `ui-critic` per folder and reading, 30 for the whole
  set, each given the `--pair`, `--reading` and `--out` flags and one text that is the same for all. It returns `notes`,
  the paths, and `died`, each reading that left none with its reason.
- `claude/workflows/tests/ui-judge.test.mjs` (new): the script under stubbed critics.
- `claude/skills/ui-critique/references/test-set.md` (new): when to run the set, the launch, the score command, the pass
  mark, how to read the kind of a miss from the score, and what never to do about a failure. It describes no pair.
- `pi/tests/workflow-host.test.mjs`: the new Workflow is among those found by name.
- `scripts/shared-blocks.toml`: the new script is a carrier of the four helper blocks it holds.

## The constraint on kinds

The script itself passes no answer and no kind, and the tests hold it to that: apart from the flags, all 30 prompts are
the same. The path in the flags does hold the folder name `breaks`, which the plan's record of a test pair lays down.
test-set.md says what that costs, and the first tangential entry how to end it.

## Not checked

- No live critic was started, so there is no score yet. The stored answers are still the drafter's; the user's come first.
- `plan critique score` was run on an empty run directory only. It printed the counts and named all 30 notes as unread.
- The new Workflow is not linked into the Claude config dir. `scripts/link-claude.sh` does that.
