Status: done — review schedule takes a repeatable path-scoped --constraint '<glob>=<rule>'

```toml run-note
files_touched = ["tomlctl/src/review/schedule.rs", "tomlctl/tests/review_schedule.rs", "claude/skills/tomlctl/references/review-apply.md"]

[[deviations]]
what = "Scoped rules also reach a minted settle row whose note path the glob matches, not only fix rows"
why = "D11 says each minted row; a settle row is minted by the same call, and a rule whose glob matches its note path is as binding there. Alternative weighed: fix rows only, which would drop a rule scoped to docs/flows/** silently"
means = ""

[[deviations]]
what = "Globs compile with literal_separator(true), so `*` stays within one path segment and `**` crosses them"
why = "Matches review query --in and review cells' glob handling; the alternative (globset default) lets `*.rs` match nested paths, which differs from the git pathspec reading the other review verbs use"
means = ""

[[deviations]]
what = "A rule already present on the row (a second flag with the same rule text) is appended once"
why = "Two globs naming one rule should not double it in the spec; easy to unwind and invisible otherwise"
means = ""

[[checks]]
command = "rustfmt --edition 2024 --check tomlctl/src/review/schedule.rs tomlctl/tests/review_schedule.rs"
result = "pass"

[[checks]]
command = "cargo clippy --manifest-path tomlctl/Cargo.toml --all-targets"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^review_schedule::.*constraint/)'"
result = "not-run"
```

## What changed

- `tomlctl/src/review/schedule.rs`: `ReviewScheduleArgs` gains `--constraint <GLOB=RULE>` (repeatable). Each value is parsed into a `ScopedRule` before anything is read or written: split at the first `=`, refused (`kind=validation`, naming `--constraint` and the value) when there is no `=`, either side is empty or whitespace, or the glob does not compile. The rule text is kept verbatim. `Request` carries the rules to `Compose`, and `append_scoped` appends each matching rule after the constraints the schedule already builds (base two, decisions, upstream-ordering lines), in flag order, so the existing order is unchanged. Linked rows are never rewritten, so they keep their spec. The dry-run `tasks` entries now include `constraints`.
- `tomlctl/tests/review_schedule.rs`: three cases whose names match the accept filter: a `src/**` rule reaches only the `src/a.rs` row, in both the dry run and the real run, while a `lib/d.rs` row and an unmatched `docs/**` rule are left out; a linked row's spec is byte-equal after a rerun with a rule, while the newly minted row gets the rule; malformed values (`src/**`, `=a rule`, `src/**=`, whitespace-only rule, bad glob `src/[`) are each refused and neither store is written.
- `claude/skills/tomlctl/references/review-apply.md`: a `--constraint` row in the schedule flag table, a usage example, and `constraints` added to the dry-run `tasks` shape.

The accept check is the gate's (`Run by: gate`), so I did not run it.
