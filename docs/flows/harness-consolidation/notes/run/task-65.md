Status: done — tomlctl skill and its flow, write, query, output, capabilities references no longer name any cut verb.

```toml run-note
files_touched = [
  "claude/skills/tomlctl/SKILL.md",
  "claude/skills/tomlctl/references/flow.md",
  "claude/skills/tomlctl/references/write.md",
  "claude/skills/tomlctl/references/query.md",
  "claude/skills/tomlctl/references/output-options.md",
  "claude/skills/tomlctl/references/capabilities.md",
]

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 65"
result = "pass"
```

## What changed

- SKILL.md: removed the quick-reference rows, canon lines, reference blurbs and gotchas for the cut items writers, ledger verbs, array-append, integrity refresh, cut flow verbs, tasks import-plan/render/batches/train and review sync-v1/export-v1. Rewrote the "one entry" canon line, since the generic field flags went with the writers.
- flow.md: dropped the init, record, render-progress-log and envelope sections, the cut matrix rows, and the integrity refresh recovery advice (now: next write or `flow doctor --fix`).
- write.md: rewritten around `set` and `set-json` only (auto-create, stamping, payloads, record files, owned stores, dry-run). The DATE_KEYS sentence is kept byte for byte. The field-flags and dedup-fingerprint sections are gone with their only verbs.
- query.md: removed find-duplicates, orphans, items sweep, items clusters and the next-id strict-read text; top-level `sweep` stays.
- output-options.md and capabilities.md: removed cut rows, examples and feature entries.
- gate.md had no match and is unchanged.

Judgement calls: write.md's auto-create seed list now names only backlog, tasks and agents stores; the dedup fingerprint section was dropped entirely; flow.md still mentions the execution record in the doctor and snapshot lines because no cut of that store is named in this task.
