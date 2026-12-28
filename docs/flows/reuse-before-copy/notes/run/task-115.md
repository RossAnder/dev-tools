Status: done — flow.md now says which verbs refuse a non-object line with `arg` `ndjson` and which leave it `null`

```toml run-note
files_touched = ["claude/skills/tomlctl/references/flow.md"]

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 115"
result = "pass"
```

## What changed

`claude/skills/tomlctl/references/flow.md`: the sentence in the paragraph on `arg` about a line that is not a JSON object now says it is refused with `arg` `ndjson`, and names the verbs that leave it `null`: `review add`, `review cover --ruled-out`, `review escalation record`, `review escalation fix`, `review reproduce`, `review triage --convert` and `plan run duplicates`.

`review escalation fix` and `review triage --convert` are the two callers of `one_object`. `tomlctl/src/review/escalation.rs` calls it as well as `triage.rs`.

The file already held an uncommitted edit to the `not_found` row of the kind table when this task began; it was left as it was.
