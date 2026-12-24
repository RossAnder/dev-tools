Status: done — an agent that builds one direction in its own tree, and a Workflow that runs the builders and then the blind critic, are in place and tested with stubbed agents; no live direction has been built yet

```toml run-note
files_touched = [
  "claude/agents/direction-builder.md",
  "claude/workflows/ui-directions.js",
  "claude/workflows/tests/ui-directions.test.mjs",
  "pi/tests/workflow-host.test.mjs",
  "scripts/shared-blocks.toml",
]

[[deviations]]
what = "the prompt names the surface, and the builder reads its job, must-haves, states, passages and grade with `plan surface list`, `design show` and `design passages`"
why = "the draft record is in the store before the launch, so passing its content in the args would make a second copy that can differ"

[[deviations]]
what = "each direction in the result carries `judged` beside its builder's `status`"
why = "`plan critique open` takes every folder that holds a capture, so a builder that died after copying is still judged, and one that said done with an empty folder is not; the folder decides, and a mismatch is reported"

[[deviations]]
what = "the second `plan critique read` always passes `--partial`"
why = "with every note readable the flag changes nothing, so one run covers both cases and saves an agent"

[[deviations]]
what = "a tree that holds the repository, or that is, holds or lies under another direction's tree, is refused too, and so is a path with a `.` or `..` segment"
why = "each would let a builder write outside its own tree"

[[deviations]]
what = "a surface needs two or three directions in the args, and a name `plan critique` keeps for itself (`today`, `reading-...`) is refused"
why = "the critic takes four candidates at most, today's screen among them, and a direction of such a name would never be judged"

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 26"
result = "pass"

[[checks]]
command = "node --test claude/workflows/tests/ui-directions.test.mjs pi/tests/workflow-host.test.mjs"
result = "pass"
```

## What changed

- `claude/agents/direction-builder.md` (new): what each grade leaves open, how to build around the idea, how to capture and
  correct inside the tree, and the order its work is left in: patch, notes, then the captures with one `cp`, only once every
  state is there. Model and effort are those of `plan-worker-deep`. It carries no `agents guard` hook, since building outside
  the repository is its job.
- `claude/workflows/ui-directions.js` (new): checks the args, runs at most three builders at once, has one `verification`
  agent open every surface's round, starts one critic per reading, and has a second one read the rounds. An unread reading
  is asked for once more.
- `claude/workflows/tests/ui-directions.test.mjs` (new): the script under stubbed agents.
- `pi/tests/workflow-host.test.mjs`: the new Workflow is among those found by name.
- `scripts/shared-blocks.toml`: the new agent and script are carriers of the blocks they hold.

## The args and the result

```json
{"slug":"x","milestone":"B","root":"/abs/repo","surfaces":[{"id":"library","directions":[{"name":"shelf","idea":"one line","tree":"/abs/outside/shelf"}]}]}
```

The result is `{surfaces, errors, script_version, escalations}`. Each surface has a `status` (`read`, `partial`, `unread`,
`not-built`, `not-opened` or `not-read`), the `critique` path, its `directions` with their paths, `critic_notes` and `unread`.
A round that is read does not open again, so a second launch on it ends in `not-opened` until the planner has moved
`round-directions/` aside.

## What was tried by hand

- In a scratch repository, `plan critique open` and `read` with the exact output flags the script passes, for no readable
  note, one of two with `--partial`, and both. The script parses those shapes.
- The two `git diff` forms of the patch, with a changed, a new and a binary file: nothing was staged, and
  `git apply --check -R` accepted the result.

## Not checked

- No live run: neither a builder nor the `verification` agent was started from this script. Whether an agent's edits in a
  tree outside the session's folder ask for permission depends on the user's permission mode and was not tested.
- The path check compares text only. It cannot see that a tree's path leads into the repository through a link; the
  builder's own first step, which asks git for the tree's top folder, is the second check.
- The new agent and Workflow are not linked into the Claude config dir. `scripts/link-claude.sh` does that, and a new
  session is needed before the agent type is found.
