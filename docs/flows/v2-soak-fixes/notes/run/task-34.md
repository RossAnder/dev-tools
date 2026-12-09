Status: done — `review run start --flow-bounds` computes a flow review's bounds and scope; `review escalation record --index` takes the Workflow index as written

```toml run-note
files_touched = [
  "tomlctl/src/review/bounds.rs",
  "tomlctl/src/review/runs.rs",
  "tomlctl/src/review/escalation.rs",
  "tomlctl/src/review/mod.rs",
  "claude/skills/tomlctl/references/review-runs.md",
  "claude/skills/tomlctl/references/review.md",
]

[[deviations]]
what = "Computed scope entries are glob-escaped: `[`, `*` and `?` each wrapped in a bracket class (`src/[[]slug]/page.svelte`)"
why = "Run scope entries are read as git `:(glob)` pathspecs by changed_lines and the survey, so a literal `[slug]` route directory would act as a character class and miss its own file. Alternatives: store raw paths (wrong under git glob for bracketed paths) or `:(literal)` pathspecs (would change how every existing scope entry is read). The PathSet matcher in cells treats the entry as a glob too, so the escaped form matches there."
means = "none stated; choice of encoding"

[[deviations]]
what = "--flow-bounds is refused for the plan family, with --scope, and with a `scope` supplied through --set-json; the output adds `scope`, `stamps` and `follow_ups`"
why = "The rule covers flow-bound code runs only; the plan family's base is HEAD. The added output keys let the orchestrator write the run's opening scope line naming each follow-up by sha and subject without another git call."
means = "none stated"

[[deviations]]
what = "Follow-up commits' files join the scope in full, flow-record paths included, as the rule reads; an index with an empty `escalations` array succeeds and records nothing rather than being refused like an empty NDJSON batch"
why = "The rule in review-v2-engine SKILL.md says the files a follow-up touches join the scope; a wave with no escalations is the normal case, and refusing it would bring back the glue the flag removes."
means = "none stated"

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 34"
result = "pass"
```

## What changed

- `tomlctl/src/review/bounds.rs` (new): `flow_stamps` reads the distinct non-empty `commit` stamps from the flow's task store. `compute` resolves them to full shas, refuses any pair not on one ancestry line (`merge-base --is-ancestor`), orders them oldest first, takes `base` as the oldest stamp's first parent (refused for a root commit), gets the scope as the union of the files the stamps touch (`git show --no-renames --name-only`), then lists `<newest>..HEAD` with each commit's files and keeps as follow-ups those touching a stamped file and anything besides `.claude/flows/<slug>/`, `docs/flows/<slug>/` or `.claude/backlog.toml`. With any follow-up, `head` is `None` (measures to HEAD) and their files join the scope. `is_ancestor` moved here, and `require_descendant` in runs.rs now calls it. There are unit tests `flow_bounds_*` on temp git repos covering the follow-up extension, a bracketed path, flow-record-only commits being dropped, an unrelated commit, off-line stamps and no stamps.
- `tomlctl/src/review/runs.rs`: `--base` is now `Option`, required unless `--flow-bounds`, and conflicts with it, as does `--head`. The new `--flow-bounds` flag needs `--slug`. Explicit `--base`/`--head` behave as before. `git`, `git_output` and `resolve_rev` are now `pub(super)` for bounds.rs.
- `tomlctl/src/review/escalation.rs`: `record` has a new `--index <path>` (`-`, path or `@path`), which conflicts with `--ndjson`. It reads the Workflow index JSON, refuses an index whose `run` names another run or that has no `escalations` array, and validates each entry with the same row rules. `record` now takes parsed rows. There are unit tests `escalation_index_*`.
- `tomlctl/src/review/mod.rs`: adds `mod bounds;`.
- `claude/skills/tomlctl/references/review-runs.md` and `review.md`: describe the new behaviour, add the flag rows and give an example of each.

The `review-v2-engine` skill's Bounds and scope text and `references/compose.md`'s escalation step still describe the manual procedure and the NDJSON glue. They are outside this task's files, so a later task should point them at `--flow-bounds` and `--index`.
