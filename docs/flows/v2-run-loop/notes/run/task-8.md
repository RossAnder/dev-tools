Status: done — converted findings carry converted_from, shown to the verifier

```toml run-note
files_touched = ["tomlctl/src/review/triage.rs", "tomlctl/src/review/fields.rs", "tomlctl/tests/review_triage.rs", "claude/skills/tomlctl/references/review.md"]

[[checks]]
command = "cargo clippy --manifest-path tomlctl/Cargo.toml --all-targets"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-tests=fail -E 'test(/^review_triage::converted_from_/)'"
result = "pass"
```

## What changed
- triage.rs: finish_row sets converted_from on a row minted from an advisory; converted_to untouched.
- fields.rs: new converted_from field (verifier and orchestrator and report read), matrix row added.
- review_triage.rs: two converted_from_ tests.
- review.md: documents the field beside converted_to.
