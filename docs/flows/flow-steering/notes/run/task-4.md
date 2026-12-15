Status: done — `backlog check` calls an item known only on identical wording, lists the closest rows to read otherwise, and shows why a decided row was decided

```toml run-note
files_touched = [
    "tomlctl/src/backlog/check.rs",
    "tomlctl/src/backlog/normalise.rs",
    "tomlctl/src/backlog/dispatch.rs",
    "tomlctl/src/cli/types/backlog.rs",
    "tomlctl/tests/backlog_check_batch.rs",
    "tomlctl/tests/backlog_read.rs",
    "claude/skills/tomlctl/references/backlog.md",
]

[[deviations]]
what = "A candidate's `reason` is now one of `fingerprint`, `summary`, `duplicate-id` and `trigram`; `in-flight` and `compacted` are gone as reasons"
why = "The verdict and status already say what became of the row. The reason has to tell a fingerprint match, which `add` folds onto, from a match on summary alone, which it does not. Keeping the two old names would have hidden that on promoted and compacted rows."

[[deviations]]
what = "When identical wordings sit on several rows, the verdict follows the order duplicate, in-flight, parked, rejected, previously-resolved, whichever rule matched"
why = "The design does not say. A live item then always wins over a decided one. Ranking fingerprint matches first was the alternative, and could answer `rejected` while the same item is open under another area."

[[deviations]]
what = "An area is shared when one path is the other or contains it, not on two shared leading components"
why = "It is the design's own rule for ground, so `shares` and `directions` use one test. Two leading components matched a median of 46 rows per capture."

[[deviations]]
what = "A direction probe's ground is its area and the files its evidence names"
why = "The design defines ground for paths in hand, and those are the paths a probe carries. Area alone would leave a probe without an area with no directions."

[[deviations]]
what = "The header keeps `thresholds`, now `{read_first: 0.15}`"
why = "The output-options reference lists that key, and without it a batch report would have no header line under `--lines`."

[[deviations]]
what = "The stderr note is written even when stderr is not a terminal, and never under `--error-format json`"
why = "Its readers are agents, whose stderr is captured; the crate's usual advisory is silent there. Under json, stderr is kept for the error envelope, as the output warnings do."

[[tangential]]
kind = "debt"
area = "claude/skills/implement-engine/references/finish-reentry.md"
summary = "The tangential-discovery step tells the orchestrator what to do on `likely-duplicate` and `related`, which `backlog check` no longer returns"
why = "Nothing there covers `read-first`, `parked` or `rejected`; the stderr note is the only guidance until the text changes."

[[checks]]
command = "tomlctl plan task-check --slug flow-steering --task 4"
result = "pass"

[[checks]]
command = "cargo clippy --manifest-path tomlctl/Cargo.toml --all-targets"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-fail-fast -E 'test(/^backlog::(check|normalise|ids)::/) | test(/^(backlog_check_batch|backlog_read|output_options|output_nesting|capabilities)::/)'"
result = "pass"
```

## What changed

- `check.rs`: the likely-duplicate and related rungs are replaced by the verdict table. The single and batch forms build their answer in one function. Candidates carry `shares` and the decision under its stored field name; a direction probe adds `directions`, uncapped, closest wording first. `say_what_verdicts_ask` and `Verdict::asks` hold the whole stderr note, so both can be deleted together.
- `normalise.rs`: one constant, `SIMILARITY_READ`, replaces the two thresholds. The word-set helper lost its last caller and is gone.
- `cli/types/backlog.rs`, `dispatch.rs`: `--similarity-strong` and `--similarity-related` are gone, and `--evidence` is new.
- `backlog.md`: the `backlog check` section and the verdict table. The rest of the page is unchanged.
- Tests: `backlog_check_batch.rs` runs each new probe through both forms and requires the same answer.

## Notes for later tasks

- `components`, `evidence_path` and `nested` in `check.rs` already hold the ground test that `backlog list --touching` needs; they are private to that module.
- A summary that matches only under another area is reported as known, but `backlog add` would still mint a second row for it, since `add` looks up fingerprints alone.
- The parked row in the direction test is written into the store by hand, so the test does not depend on the parking verb.
- `backlog.md` is at 599 of the 600 lines the skills gate allows, so an addition there needs a cut or a split. Its Id derivation section still says `kind` is hashed, which is no longer true.

## Checks

The first task check failed on `backlog.md` at 601 lines; after a trim the second passed every check. The wider test run passed 183 of 183.
