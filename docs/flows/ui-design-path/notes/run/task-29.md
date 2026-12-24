Status: done — both workers send a row that builds a surface to a critic loop of its own, and only that row may capture and run git apply; the loop has not been run live

```toml run-note
files_touched = [
  "claude/agents/plan-worker-deep.md",
  "claude/agents/plan-worker-lite.md",
  "claude/skills/implement-engine/references/surface-loop.md",
]

[[deviations]]
what = "after the last round the builder changes nothing on the surface: a remark worth taking after a `done` in round 1 is taken as round 2, and after round 2 it is only named in the note"
why = "the spec lets a remark be taken but not when; a later edit would land a screen no critic saw and make the after-gate step open a further round"

[[deviations]]
what = "changes.patch is saved with `--binary`, covers untracked files an earlier row created as well as the builder's own, and is proved at once with `git apply -R --check`"
why = "a changed image has no usable text diff, and a patch that misses a file cannot be taken back"

[[deviations]]
what = "the answer to each part the critic calls other than right goes in `[[deviations]]`, under the critic's own name for it; declined remarks and standing blockers go in the prose"
why = "the finished page finds the builder's answer by looking for the part's name in the deviations, and the block has no key for the others"

[[deviations]]
what = "a capture that still fails for a reason outside the task is tried once more at the end; the task then returns the status its other checks earned, with no critic run"
why = "the spec says it is noted and not repaired, and leaves the status open"

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 29"
result = "pass"
```

## What changed

- `claude/skills/implement-engine/references/surface-loop.md` (new): what the builder may change, its rounds, the steps
  from reading the surface to landing the kept round, what the note holds, how a restarted worker finds its place, and
  what to do when a capture, a verb or the harness fails.
- `claude/agents/plan-worker-deep.md` and `claude/agents/plan-worker-lite.md`, the same text in both:
  - a short section, "A task that builds a surface", that names the loop's file and what it changes for such a task;
  - in Checks, one sentence that keeps captures to that task and the visual fix task;
  - in the forbidden operations, the `git apply` exception, the two `plan critique` verbs and the round directories.

## Tried by hand

In a throwaway repository, with git 2.98.0:

- Saving two rounds as the file says, then taking round 2 back and applying round 1, restored round 1 exactly. It
  covered a changed file, a deleted one and a created one.
- `--include` takes a pattern: `web/[slug]/p.txt` matched nothing until its brackets were escaped, and git still exited 0.
  The file warns of both.

## Not checked

- No builder has run the loop, and no critic was started. Edited agent bodies load only in a new session.
- `implement-engine/SKILL.md`, held by another task, has to list `surface-loop.md` among its references.
