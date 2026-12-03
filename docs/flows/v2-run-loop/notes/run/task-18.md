Status: done — wrote the v2-dialogue skill and added it to both link scripts

```toml run-note
files_touched = ["claude/skills/v2-dialogue/SKILL.md", "scripts/link-v2-review.ps1", "scripts/link-v2-review.sh"]

[[checks]]
command = "grep -q '^name: v2-dialogue' claude/skills/v2-dialogue/SKILL.md"
result = "pass"

[[checks]]
command = "grep -q 'v2-dialogue' scripts/link-v2-review.ps1 && grep -q 'v2-dialogue' scripts/link-v2-review.sh"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"
```

## What changed

- `claude/skills/v2-dialogue/SKILL.md` (new, 58 lines): frontmatter `name: v2-dialogue` and a description saying the v2 carriers' pre-flight loads it and it is not for direct use. The body states the design's eight question rules, the report shape (opener, skeleton, for the record) and the per-kind mapping table, as written in `docs/flows/v2-run-loop/design/dialogue.md`, in the imperative and addressed to the orchestrator. Rules 1 and 7 are split into short lists for readability and say nothing the design does not. Rule 7 is labelled as the one exception to rules 1 and 2, which is what D21's "explicit relay exception" asks for. In the report rules, "the stored report's `needs_person = false` entries" became "the stored report's entries that need no person", because the same rule says no store field name appears in prose.
- `scripts/link-v2-review.ps1`, `scripts/link-v2-review.sh`: added the `v2-dialogue` skill entry right after `ui-capture`.

The row was marked in-progress after the first edits rather than before them. That is only an ordering slip, and the status is correct now.
