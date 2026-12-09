Status: done — gates.toml proposal now covers every key; preview instructions removed

```toml run-note
files_touched = ["claude/skills/plan-v2-engine/references/write-and-prove.md"]

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 46"
result = "pass"
```

## What changed

`write-and-prove.md`: the gates.toml proposal now lists runner/runners, files/fix/paths, needs, transient, retry, rerun_max_s and expected_s with one example each. The four `preview` instructions in this file (directions, read-back, CI parity, gates proposal) now put differing content in option descriptions or the chat text before the question.

Tangential: `open-and-challenge.md` line ~236 still mentions `preview`; outside this task's files.
