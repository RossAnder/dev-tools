Status: done — the tomlctl README names only verbs, flags and stores the binary has, and the stale line-ending pins are deleted

```toml run-note
files_touched = ["tomlctl/README.md", "tomlctl/.gitattributes"]

[[tangential]]
kind = "debt"
area = "claude/skills/tomlctl/references/query.md"
summary = "The strict-reads section says every read subcommand errors on a missing file, and its examples name review-ledger.toml"
why = "backlog list, inputs list and agents list return an empty result on a missing file unless --strict-read is given, and no verb writes a review-ledger.toml"

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 85"
result = "pass"
```

## What changed

`tomlctl/README.md`:

- The opening names the live stores. The quick tour drops the cut `items`, `array-append`, `flow`, `tasks train` and `review` v1 verbs, uses the `--milestone` forms, and adds `flow tracking`, `plan task-check`, `progress`, `drain` and `close`, `plan emit schedule`, `gate run-list` and `gate extract`.
- The settings example uses `tomlctl.flowStoresTracked`.
- The fingerprint contract now describes only the backlog's `dedup_id`, read from `tomlctl/src/backlog/ids.rs`.
- The file state contract lists the reads that default on a missing file: the `backlog` reads, `inputs list` and `agents list`. The `inputs list` behaviour was confirmed by running it in an empty scratch repository.
- The capabilities sample's `subcommands` list matches the binary; its version and feature list are unchanged.
- Feature meanings were reworded where they named cut verbs, old store names, checkpoint flags or schema stamps. No feature was added, dropped or renamed.
- `sweep` is described as skipping `docs/flows/**`, which holds once the sweep default changes in this milestone; the installed binary still excluded `docs/plans/**` when this was written.

`tomlctl/.gitattributes` is deleted; the fixtures it pinned are gone.

Every command in the quick tour and the feature table was compared with the flag tree `tomlctl capabilities` prints. No README verb or flag was missing from it.
