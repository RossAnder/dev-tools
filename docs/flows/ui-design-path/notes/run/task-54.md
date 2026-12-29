Status: done — the finished look offers the other version, and versions go in and out by their saved patches

```toml run-note
files_touched = [
  "claude/skills/implement-engine/references/finished-look.md",
  "claude/skills/implement-engine/references/surface-loop.md",
  "claude/agents/plan-worker-deep.md",
  "claude/agents/plan-worker-lite.md",
]

[[deviations]]
what = "the row that keeps the old screen also leaves out of the patch each file a fix row of the surface's own has changed since the patch was saved"
why = "the patch no longer comes off such a file; it still goes back whole, by hand, and the proof by git status is unchanged"
means = ""

[[deviations]]
what = "the rules both rows share stand once, in a section of their own under Act on the answer"
why = "the swap and the old screen use the same commands, exclusions and proof, and two copies would drift"
means = ""

[[deviations]]
what = "the pointer to the capture before the commit stands at the start of New patterns, before the commit"
why = "finish.md, gate.md and reentry.md all send the reader to that section, so none of them had to change"
means = ""

[[deviations]]
what = "a surface with no saved patch still has its old screen put back by hand"
why = "a builder that could not capture saves no patch, and plan next then does not list the surface"
means = ""

[[provides]]
symbol = "Putting a version in or out by its patch"
path = "claude/skills/implement-engine/references/finished-look.md"
use = "how a row swaps two versions of a surface or takes one out, what it leaves out, and how it is proved"
changed = "the old screen comes back by the patch, pictures and fonts included, and no longer by hand edits alone"

[[provides]]
symbol = "Before the commit that follows a pick"
path = "claude/skills/implement-engine/references/finished-look.md"
use = "the capture that shows whether the picked version still looks as the user saw it"
changed = ""

[[provides]]
symbol = "## The other version"
path = "claude/skills/implement-engine/references/surface-loop.md"
use = "the heading of a builder's note that tells the patterns and departures of the version not in the tree"
changed = ""

[[reuse]]
need = "the commands that swap two versions"
found = "claude/skills/implement-engine/references/surface-loop.md, section 7"
did = "followed"

[[reuse]]
need = "which version landed, the other one and the round to compare with"
found = "claude/skills/tomlctl/references/plan-next.md, The version that landed"
did = "called"

[[reuse]]
need = "saving a patch again"
found = "claude/skills/ui-capture/scripts/save-patch.sh"
did = "called"

[[tangential]]
kind = "question"
area = "claude/skills/implement-engine/references/finished-look.md"
summary = "nothing says what to do when the user wants the other version and a change to it"
why = "a look records one answer for a surface, and a change is built on the version in the tree, so the words would be built on the wrong one"
proposal = "let the row for the change first swap the two patches, named before the answer is recorded, and give the lists of patterns and departures by hand at the next look"

[[tangential]]
kind = "debt"
area = "claude/skills/implement-engine/references/gate.md"
summary = "the paragraph on a finished look that asks for a change or keeps an old screen does not name one that takes the other version"
why = "its rows come back to the gate in the same way, and a reader may think they do not"
proposal = "add the third case to that sentence"

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 54"
result = "pass"
```

## What changed

- `finished-look.md`: step 2 compares with the round printed as `judged`. Step 5 tells which version the critic prefers and why, tells the other one's patterns and departures, and has the recommendation rest on the job and the design document. Step 6 has the fourth option. The record takes `other-version` with both lists. Act on the answer has the row that swaps, the row that keeps the old screen by its patch, and the capture before the commit. New patterns takes a picked version too.
- `surface-loop.md`: section 6 says that the user sees both versions, section 7 has the landed patch saved again after the task check changed a file, and section 8 gives the other version its heading.
- The two agents' shared block: `git apply` for a row that takes a version out or puts one in, on the patches its means name and nothing else, and the one write that saves the patch of the version put in again.

The swap commands were tried in a small throwaway git repository, now deleted, with a text file, a binary file and new files. With a file changed since the patch was saved, the plain `-R --check` failed. With that file left out by `--exclude`, taking one version out, putting the other in and the proof all passed.

## Still open

The defect the note of task 52 names in `surface-loop.md`, step 5, stands: a second build that looks the same as round 1 leaves its patch saved and unread, so `plan next` prints round 2 as `landed`. It matters more now, because the row that keeps the old screen would take out round 2's patch from a tree that holds round 1, and fail. The fix has the builder delete that patch, which the shared block does not allow today, so it was left for a decision.
