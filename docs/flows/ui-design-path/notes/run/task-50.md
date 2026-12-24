Status: done — each of the shared UI facts has one home that the other places link to, and both gaps are written

```toml run-note
files_touched = [
  "claude/skills/flow-preflight/SKILL.md",
  "claude/skills/implement-engine/references/run-milestone.md",
  "claude/skills/implement-engine/references/finished-look.md",
  "claude/skills/plan-engine/references/ui-directions.md",
  "claude/skills/plan-engine/references/approve.md",
  "claude/skills/ui-critique/SKILL.md",
  "claude/skills/ui-capture/SKILL.md",
]

[[tangential]]
kind = "question"
area = "claude/skills/plan-engine/references/approve.md"
summary = "In a clone whose flow tracking mode is local, approval commits nothing, so design files a design session wrote for the plan stay uncommitted and nothing tells the user"
why = "The design document is an ordinary project file, not an ignored store. The implement pre-flight may later stop on it as someone else's edit."
proposal = "In local mode, name the design files in the approval report as the user's to commit, or commit those files alone"

[[tangential]]
kind = "debt"
area = "claude/skills/plan-engine/references/approve.md"
summary = "The secret scan before the gate reads only docs/flows/<slug>/, while the first commit now also carries the design document and the other design files"
why = "Those files usually lie outside that folder, so they are committed unscanned"
proposal = "Add the design files that changed for the plan to the paths of the scan in Approve, step 2"

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 50"
result = "pass"
```

## What changed

- **flow-preflight/SKILL.md**, check 6: the planner's sentence names `direction-builder`, `ui-critic` and `verification`, says that the `ui-directions` Workflow starts all three, places the check before any tree is made, and stops with the same message as the other lists.
- **run-milestone.md**: the two commands that tell the UI path stay. What each path needs is now read from check 6, with `ui-critic` still naming the list for a milestone with surfaces.
- **ui-directions.md**, step 7: runs check 6 for the planner's agents before any tree is made, and keeps that the surfaces are in the store. Step 8 sends the reader to finished-look.md, "Before the first launch", and keeps the three differences: where it runs and why, the output folder, and what a second failure means. It also says that the run row, the skip and the question there belong to `/implement`, since a reader following the link would otherwise record them in the plan.
- **finished-look.md**: "Before the first launch" already held every rule that step 8 gave up. It gains one sentence saying that planning uses the same rules, with a link back.
- **ui-critique/SKILL.md**: the four steps and the closing paragraph became one short paragraph. What they said stands in the critic's agent body: the assignment, a missing line or failed command, reading judging.md whole, looking at every candidate, and the note as the whole result. The agent body and judging.md are unchanged.
- **approve.md**, step 4: the first commit also takes the files a design session wrote for the plan, when they changed for it. They are checked beside the shared files, an edit the plan did not make gets the same two options, and they are in the ignored-path check. It links to write-and-prove.md, section 1.
- **ui-capture/SKILL.md**, Outputs: a run into a folder that already holds other states adds to it, with the reason.
