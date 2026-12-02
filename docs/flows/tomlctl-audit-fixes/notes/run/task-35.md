Status: done — lane-check now reads the flow's review store as a TOML document, so a plan-family run there counts as a plan session

```toml run-note
files_touched = ["tomlctl/src/plan/lane.rs"]

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-tests=fail -E 'test(/^plan_emit::lane_flow_doc_/)' (before the edit)"
result = "fail"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-tests=fail -E 'test(/^plan_emit::lane_flow_doc_/)'"
result = "pass"

[[checks]]
command = "rustfmt --edition 2024 --check tomlctl/src/plan/lane.rs"
result = "pass"

[[checks]]
command = "cargo clippy --manifest-path tomlctl/Cargo.toml"
result = "pass"
```

## What changed

`tomlctl/src/plan/lane.rs`, `plan_sessions`: the review store's text was parsed with `text.parse::<toml::Value>()`. Under toml 1.x (`tomlctl/Cargo.toml` pins `^1.1`), `FromStr` for `Value` parses a single TOML value rather than a document. Every real review store therefore failed to parse, was read as unreadable, and held no sessions. The reader now parses with `text.parse::<toml::Table>()`, which reads a whole document, and looks up `runs` from that table. The rest is unchanged: the `[[runs]]` rows, the string `family`, `started` and `finished` keys, and the empty `finished` for an open run.

The fixture was not the problem. The test's `review-store` case writes `[[runs]]` with string `family`, `started` and `finished`, the shape `review::store::run_from_toml` reads and real stores hold (for example `.claude/flows/glimpse-v2-visibility/review-v2.toml`). So `tomlctl/tests/plan_emit.rs` was left untouched.

An unreadable or absent review store still yields no sessions, because a parse or read error drops through `.ok()` as before.

Reproducer: before the edit, `lane_flow_doc_edit_is_elaborating_while_a_plan_session_overlaps` failed on its `review-store` case with `elaborating: []`, and the brief was reported out of lane. After the edit, all three `lane_flow_doc_` tests pass.
