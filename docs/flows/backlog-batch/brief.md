# backlog-batch

## Request

- The user, 2026-12-29: "yes, commit my answers and run both fixes", in answer to the offer to run
  `/apply --backlog` over these items.
- The folder name breaks tells the critic that a test pair holds a planted fault (B-e71e0008).
- The critic round after the gate drops what the earlier round said of the parts, so the finished page
  can miss a part called forced (B-f06dca7f).

## Intent

- B-e71e0008: The folder name breaks tells the critic that a test pair holds a planted fault
- B-f06dca7f: The critic round after the gate drops what the earlier round said of the parts, so the finished page can miss a part called forced

## Non-goals

- No change the two items do not name.
- The rule on which session may run the test set, and what a critic is handed by the harness (B-bcbb04d9):
  the user picked two fixes, and this one stays in the backlog.
- A new run of the critic over the test set. It needs a session whose messages hold no answer.

## Scope budget

One milestone of two tasks, one for each item.

## Success criteria

- S1: B-e71e0008 is resolved by the commit of its task, after the milestone's gates pass.
- S2: B-f06dca7f is resolved by the commit of its task, after the milestone's gates pass.

## Background

**B-e71e0008.**

Problem: The path pairs/breaks/2 stands in the flags a critic is given. It does not say which side is broken, but the count of named breaks is a little easier to reach than it should be.

Proposal: Move the three folders to pairs/13 to pairs/15. The [[break]] entries of answers.toml already tell them apart. draw.sh, self-test.sh, test-set.md and the flow's design/records.md name the present folder.

Value: The test set then measures what it claims to.

Evidence: `notes/backlog-B-e71e0008.md`

**B-f06dca7f.**

Problem: When a screen changed between the builder's last round and the gate, the critic reads only the changed states. read_build carries the earlier round's blockers and state verdicts over, but not its parts, and the finished page shows the newest critique alone. Workaround: finished-look.md has the orchestrator read the earlier critique for what it says in chat.

Proposal: Carry the earlier round's parts over as carry_blockers does for blockers, for a part no new reading names, and leave the choice of the next step as it is.

Value: The user judges the finished screen from that page, and a wrong part is one of the faults they named.

Evidence: `notes/backlog-B-f06dca7f.md`

## Unknowns
