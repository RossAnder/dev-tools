Verdict: Five duplicates: `claude/skills/implement-engine/references/area-cleanup.md:155-172` rewrites the existing `save-patch.sh` less safely; the home rule, the copy classes and the second-timeout rule each stand in places that disagree; one path test in `implement-milestone.js:390` repeats a one-liner and has no shared home.

```toml sources
read_at = "caa40c5581f3fa009a970328d8276b63a19351f1"
dirty = [
  "claude/skills/implement-engine/references/area-cleanup.md",
  "claude/skills/implement-engine/references/shared-code.md",
  "claude/skills/implement-engine/references/duplicate-check.md",
  "claude/skills/implement-engine/references/finish.md",
  "claude/skills/review-lenses/lenses/duplication.md",
  "claude/workflows/implement-milestone.js",
]

[[source]]
path = "claude/skills/implement-engine/references/area-cleanup.md"
line = 155
claim = "New hand-written commands save a task's edits as a patch and prove it; line 144 takes rows out after a second timeout"

[[source]]
path = "claude/skills/ui-capture/scripts/save-patch.sh"
line = 72
claim = "The existing script saves tracked, deleted and new files in one patch, pins the diff settings and proves the patch before keeping it"

[[source]]
path = "claude/skills/implement-engine/references/surface-loop.md"
line = 99
claim = "The implement engine already calls save-patch.sh from another reference"

[[source]]
path = "claude/skills/implement-engine/references/shared-code.md"
line = 66
claim = "The rules for choosing the home, and at line 53 the table of classes"

[[source]]
path = "claude/skills/review-lenses/lenses/duplication.md"
line = 43
claim = "The lens states the home rule again; lines 48 and 63 state it two other ways, and lines 39 to 41 restate three classes"

[[source]]
path = "claude/skills/implement-engine/references/duplicate-check.md"
line = 31
claim = "The dispatch prompt defines the classes again"

[[source]]
path = "claude/skills/tomlctl/references/plan-duplicates.md"
line = 34
claim = "The committed reference defines the classes more narrowly"

[[source]]
path = "claude/skills/implement-engine/references/gate.md"
line = 109
claim = "A second timeout ends the invocation, with no exception for a cleanup milestone"

[[source]]
path = "claude/skills/implement-engine/references/finish.md"
line = 152
claim = "A cleanup milestone never ends the invocation for a gate that timed out twice"

[[source]]
path = "claude/workflows/implement-milestone.js"
line = 390
claim = "New inline test for a path equal to or under a folder"

[[source]]
path = "claude/workflows/ui-directions.js"
line = 98
claim = "isWithin is the same test, in another workflow script"
```

## Answer

In order of the trouble they can cause:

1. **Saving a task's edits as a patch.** `area-cleanup.md:155-172` repeats `claude/skills/ui-capture/scripts/save-patch.sh:1-80`. Home: the script, which is also the better version.
2. **What a second gate timeout does.** `area-cleanup.md:144` and `finish.md:152` take rows out of a cleanup milestone; `gate.md:109` still ends the invocation. Home: `area-cleanup.md`, section 6, with a pointer in `gate.md`.
3. **Where the one home of a copy is.** `shared-code.md:66-73`, and three wordings in `duplication.md:43`, `:48` and `:63`. Home: `shared-code.md`, "Choosing the home".
4. **What each class of copy means.** `shared-code.md:53-58`, `duplicate-check.md:31`, `duplication.md:39-41`, and the older `plan-duplicates.md:34`. Home: `shared-code.md`, "Which copies are worth a fix".
5. **Is this path the folder or under it.** `implement-milestone.js:390` and `ui-directions.js:98`. No home fits: the scripts share code only as parity-checked blocks, and one line does not earn one.

No entry of the owner record that touches these files names any of the five concerns.

## Findings

- **Library/API or file**: `claude/skills/implement-engine/references/area-cleanup.md:155-172`, section 6, "Save the edits"
- **Source**: `claude/skills/ui-capture/scripts/save-patch.sh:33-80`; both run in a scratch repository with `diff.noprefix = true`: the page's commands ended `error: a.txt: No such file or directory`, exit 1; the script exited 0 and `git apply --check --reverse` on its patch exited 0
- **Evidence-grade**: high
- **Finding**: Replace the hand-written `git diff`, `--no-index` and `git apply --check` commands with one call to `save-patch.sh <patch> <file>...`, naming the files the status list printed.
- **Details**: The script does the same job: changed, deleted and new files against `HEAD`, literal names, nothing staged, proved to come off the tree. It also pins the diff settings, which the page does not, so under some git configurations the page's proof fails, and it then leaves the row in place and ends the invocation (line 174). `surface-loop.md:99-102` already calls the script from this engine and says where to find it. Its refusal of a folder or of a file that neither `HEAD` nor the tree has does not matter here, since the list comes from `git status -uall`.
- **Counter**: Wrong if the engine must work where the `ui-capture` skill is not linked; `surface-loop.md` already relies on it, with a fallback path in the repository.
- **Impact on plan / report**: Shipped procedure passes over a helper it could call. One file to edit; the restore commands at lines 176-181 have no existing helper and stay.

- **Library/API or file**: `claude/skills/implement-engine/references/gate.md:109`, "A `timeout`"
- **Source**: `gate.md:109`, `finish.md:152`, `area-cleanup.md:144`
- **Evidence-grade**: high
- **Finding**: The change writes a cleanup-milestone exception in two pages and leaves the rule it changes without it, so the pages disagree.
- **Details**: `gate.md` says a second `timeout` mints nothing, leaves the milestone uncommitted and is reported in `needs_human`. `finish.md` and `area-cleanup.md` say a cleanup milestone never ends that way and has every remaining row taken out. `gate-fix.md:11-12` got a clause for failures, but it is entered for a `fail`, not a `timeout`.
- **Counter**: `gate.md` sends the reader to `finish.md` step 8, and the exception stands later in that page, so a reader who goes on to its end still meets it.
- **Instances**: `gate.md:109`, `finish.md:152`, `area-cleanup.md:144`; searched `timed out (twice|a second)` and `timeout` in the engine's references; complete for those spellings
- **Impact on plan / report**: Add one clause to `gate.md` pointing at `area-cleanup.md`, section 6. `gate.md` is outside the listed files. The run note of task 23 already reports this one.

- **Library/API or file**: `claude/skills/review-lenses/lenses/duplication.md:43`, `:48`, `:63`
- **Source**: the three lines, against `claude/skills/implement-engine/references/shared-code.md:66-73`
- **Evidence-grade**: high
- **Finding**: The rule for the home is written four times with different answers; keep it in `shared-code.md` and have the lens refer to it.
- **Details**: `shared-code.md` says the recorded owner first, then where the common caller or data lives, never a module a later milestone removes, and that the home does not follow from which version is kept. Line 48, as changed, calls the home "the home of the version it keeps", which contradicts that last point. Line 43 leaves out the later-milestone limit. Line 63 leaves out the recorded owner; that half of the line is older, and the change added its second sentence.
- **Counter**: Wrong if the lens text has to stand alone, because a finder cannot open the page. Then the fix is one wording inside the lens that agrees with `shared-code.md`.
- **Instances**: the four sites above; `codebase-review.md:54` and `in-a-flow.md:84` point to the page and are not copies; searched `shared-code`, `common caller`; complete for `claude/`
- **Impact on plan / report**: Line 48 matters most: its `owner` is what `review reconcile` records.

- **Library/API or file**: `claude/skills/tomlctl/references/plan-duplicates.md:34`, key `class`
- **Source**: that line, `shared-code.md:53-64`, `duplicate-check.md:31`, `duplication.md:39-41`
- **Evidence-grade**: high
- **Finding**: The meaning of the classes is written four times and the older reference is now narrower; keep the meanings in `shared-code.md` and leave the reference the allowed words and a link.
- **Details**: `shared-code.md` and the prompt count copies that tell a reader different things as `differs`, and a helper that needs a small improvement as `passed-over`. `plan-duplicates.md` says only "already behave differently" and "a helper it could have called", and does not say that the first class that fits is taken. `shared-code.md:51` sends the reader to that page for the class names, so both are read together.
- **Counter**: The prompt has to spell the classes out, since the agent it starts is not sent to the page; that copy agrees with `shared-code.md` and can stay.
- **Instances**: the four sites above; searched `rule-twice`, `passed-over`, `passes over a helper`; complete for `claude/`
- **Impact on plan / report**: `plan-duplicates.md` was committed with milestone A and is outside the listed files, so the fix needs that file.

- **Library/API or file**: `claude/workflows/implement-milestone.js:390`, `isOwn` in `siblingFiles`
- **Source**: `claude/workflows/ui-directions.js:98`, `isWithin`
- **Evidence-grade**: high
- **Finding**: The same equal-or-under test is written again; no change is recommended.
- **Details**: Both ask whether a folded path equals another or starts with it and a slash. Each script folds paths its own way: `ui-directions.js` also folds drive spellings for absolute paths. Workflow scripts share code here through blocks kept byte-identical by `scripts/shared-blocks.toml`, which would leave two copies anyway.
- **Counter**: Worth sharing if a third script needs the test, or if the two foldings are meant to agree.
- **Impact on plan / report**: no change

Coverage: read in full `area-cleanup.md`, `shared-code.md`, `duplicate-check.md`, `cleanup.md`, `save-patch.sh` and `plan-duplicates.md`; read the diff of every listed file, and the parts of other files each candidate touches. Checks run: `tomlctl owners list` with one `--touching` per listed file, the patch commands in a scratch repository, and text searches under `claude/`. Ruled out: the edits made alike in `plan-worker-lite.md` and `plan-worker-deep.md` (nearly all in blocks a gate keeps identical, the rest agreeing); the repeated exception for a reuse item (a choice task 19's note records); the wording shared by the two dispatch prompts, the list of runs `/plan` must leave alone (`plan-engine/SKILL.md:115`, `open-and-challenge.md:319`), the meanings of `call`, `extend` and `follow`, the end-of-flow order and the rule that a cleanup row is not replanned (prose copies that agree, most of them pointing to one page); `waitsOn` beside `cycleMembers` and `settleBlocked` in `implement-milestone.js` (different questions); the new `siblingsOf` test helper (it builds on the existing ones).
