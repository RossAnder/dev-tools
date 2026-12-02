Status: done — `review resolve` settles an advisory duplicate from its target's status alone, with no verdict

```toml run-note
files_touched = ["tomlctl/src/review/resolve.rs", "tomlctl/tests/review_resolve.rs", "claude/skills/tomlctl/references/review.md"]

[[deviations]]
what = "An advisory against a refuted or resolved target merges as a repeat and leaves the target's status alone, rather than taking the confirmed column (reopened / regression)"
why = "The detail's 'as resolve does for a confirmed identity' read literally lets an unverified advisory reopen a refuted defect, which no plausible verdict can do; asked the user (question I4), who picked repeat"
means = "detail: classify by the target as resolve does for a confirmed identity"

[[deviations]]
what = "An advisory repeat does not copy its line or evidence onto the target"
why = "The same rule already keeps a refuted row's anchor off the target: an advisory's anchor was never verified. Easy to unwind, visible only in the target's line"
means = "detail (unstated)"

[[checks]]
command = "rustfmt --edition 2024 --check tomlctl/src/review/resolve.rs tomlctl/tests/review_resolve.rs"
result = "pass"

[[checks]]
command = "cargo clippy --manifest-path tomlctl/Cargo.toml --all-targets"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^review_resolve::advisory_duplicate_/)'"
result = "not-run"
```

## What changed

- `tomlctl/src/review/resolve.rs`: `classify` gives an advisory row a `Call::Advisory` decision with no deciding verdicts instead of waiting on `decide`, so it is no longer pending with "verdicts incomplete". `Outcome::for_target` maps `Call::Advisory` to suppressed on a suppressing target and to repeat on open, exported, scheduled, refuted and resolved targets; an unverified target or one awaiting its own `same_as` still keeps it pending. The repeat branch copies line and evidence only for confirmed or plausible calls, which is unchanged for every non-advisory row. Module header updated.
- `tomlctl/tests/review_resolve.rs`: `advisory_row` helper and four `advisory_duplicate_*` cases: an open target (repeat, target line and verdicts untouched), a dismissed target (suppressed), refuted and resolved targets (repeat, status untouched), and an unverified target (pending until it is verified).
- `claude/skills/tomlctl/references/review.md`: one sentence in the `resolve` section.

Question I4 was answered with the first option: "Merge it as a repeat: the advisory merges into the target, the target's seen_in gains the run, the target's status is untouched."

The accept check is `Run by: gate` and was not run here.
