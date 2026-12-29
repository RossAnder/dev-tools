Status: done — the cited tier's rule names every kind of path a citation may point at

```toml run-note
files_touched = ["claude/skills/review-method/references/plan-records.md"]

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 73"
result = "pass"
```

## What changed

`claude/skills/review-method/references/plan-records.md`, under "How a fix is applied": the `cited` entry now also names a path in the finding's `new`, any file under `docs/flows/<slug>/`, and says that one holding citation among several joined by `;` is enough. It matches `citation_holds` and `named_paths` in `tomlctl/src/review/tier.rs` and the Tiers list in `claude/skills/tomlctl/references/review-dispositions.md`.

The finding's closing "Checked against" sentence records how the replacement was verified, so it is not part of the page text.

The accept check `review reproduce-status` is run by the gate, not by this task.
