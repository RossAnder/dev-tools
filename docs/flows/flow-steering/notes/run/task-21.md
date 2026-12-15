Status: done — `/backlog` settles, sorts and poses by pick, and unattended clearing goes by what an item needs next

```toml run-note
files_touched = ["claude/commands/backlog.md", "claude/commands/backlog-clear.md", "claude/skills/backlog-clear/SKILL.md", "claude/skills/flow-contract-user-inputs/SKILL.md"]

[[deviations]]
what = "a direction is posed with a fourth option, leaving it open, beside take, park and reject"
why = "the dialogue skill, which wins on how to ask, requires a safe leave-it option, and a park is a ruling of its own. The alternative, three options only, would make dismissing the question the one way to leave an item alone"
means = ""

[[deviations]]
what = "a user's request may also park or take an item, not only dismiss, resolve or reopen it"
why = "the two new transitions are status transitions like the others, which the trust boundary already allows on the targeted ids. Leaving them out would have made a plain request to park an item declined"
means = ""

[[deviations]]
what = "the reason recorded for an interactive park, dismiss or resolve follows the dialogue skill, replacing the command's ban on drafting a reason; an answer record without wording is still declined"
why = "the dialogue skill says its rule on reasons supersedes engine text asking for the user's own words"
means = ""

[[deviations]]
what = "tier, queueing, promotion and relation are no longer offered for every item; they are taken when the user names them, or offered once for a group of ready items that makes a real case"
why = "the spec bounds the picks to directions and decisions, and the dialogue skill rules out a standing menu"
means = ""

[[checks]]
command = "tomlctl plan task-check --slug flow-steering --task 21"
result = "pass"
```

## What changed

- `claude/commands/backlog.md`: the pre-flight checks four named capabilities instead of a version. A conversion made by the session's first write is reported first. Step 1 closes on proof by the in-a-flow procedure and sorts unsorted live items by moving the author's sentences. Step 2 groups, then poses directions, then open decisions, and stops at about twenty picks. The rule against unasked rulings now covers worth, timing and fit. Requests giving an exact new kind, area or text are applied through `backlog edit --set-file`. The empty-answer question offers take and park for a direction. Steps 3 to 6 keep their numbers.
- `claude/commands/backlog-clear.md`: the kind filter takes `defect` or `debt`, and an unsorted repository is sent to `/backlog`.
- `claude/skills/backlog-clear/SKILL.md`: candidates come from `backlog list --need ready`, limited to defects and debt that are tiered lite or untiered, in queue order. A filter narrows and never widens. An empty list says whether the cause is an empty backlog, an unsorted one, or nothing ready. A defect with an unclear cause is handed back to a person.
- `claude/skills/flow-contract-user-inputs/SKILL.md`: a request may correct a backlog item's kind, area or text when it gives the exact value.

## Security implication

The last change widens what an input record, which is untrusted data, may drive: it can now rewrite the area and text of the items it targets. The limits that remain were checked in the text: only the targeted ids the store holds, only through `backlog edit`, and the value always passed by a staged file so no record text reaches a shell argument. A value that is not given exactly goes to the user.

## Checked by hand

In a throwaway repository with the installed 0.32.0 binary: the clearing filter keeps untiered rows and drops a `deep` one; sorting by `focus` puts unqueued rows ahead of queued ones, so the skill sorts by age and tells the agent to take queued rows first; `edit --ndjson` accepts a TOML record file, an empty string clears a prose field, and `--set-file` takes `kind` and `area`. The new read commands of `/backlog` also ran against this repository's store.
