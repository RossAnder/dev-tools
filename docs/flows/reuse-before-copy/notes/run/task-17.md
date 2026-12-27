Status: done — shared-code.md holds the rules on which version is kept, what may change and which copies are worth a fix

```toml run-note
files_touched = ["claude/skills/implement-engine/references/shared-code.md"]

[[deviations]]
what = "a copy that fits several classes takes the first that fits, in the order differs, rule-twice, passed-over, other"
why = "the detail gives no order and the classes overlap; leaving it open would let two readers class one copy differently"
means = ""

[[deviations]]
what = "a copy in a file no running task holds, and that was not granted, is named in the note and left alone"
why = "the detail covers only held, granted and sibling-held files, and a worker may not edit any other"
means = ""

[[deviations]]
what = "an other copy is worth having once when one version is shorter, as easy to read, and has a home its users can reach"
why = "the detail says 'when it is worth having once' with no test; leaving it to each reader was the alternative"
means = ""

[[deviations]]
what = "prose that disagrees is classed differs"
why = "the detail says only that copies in tests and prose that agree stay"
means = ""

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 17"
result = "pass"
```

## What changed

- `claude/skills/implement-engine/references/shared-code.md` is new, with one section for each of the seven points of the task's detail. Its layout follows `requests.md`.

Four points the detail left open, settled in the page:

- A copy that fits more than one class takes the first that fits, in the order `differs`, `rule-twice`, `passed-over`, `other`.
- A copy in a file that no running task holds, and that was not granted, is named in the note and left alone, like one a running task holds.
- An `other` copy is worth having once when one version would be shorter and as easy to read, with a home its users can already reach.
- Prose that disagrees is `differs`, since only copies in tests and prose that agree are said to stay.

The page links to `plan-duplicates.md` for the block's keys. Nothing links to the page yet: the tasks that change the worker bodies and the engine's pages add those links.
