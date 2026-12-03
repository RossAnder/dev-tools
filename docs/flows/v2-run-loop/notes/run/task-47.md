Status: done — plan next routes a done visual fix round to visual and only then to one closing full gate

```toml run-note
files_touched = ["tomlctl/src/plan/next.rs", "tomlctl/tests/plan_next.rs", "claude/skills/tomlctl/references/plan-engine.md"]

[[deviations]]
what = "A visual fix row is recognised by its add entry's reason opening `visual <id> round `, and a recapture counts when a `visual:<id>` run that finished ok started after the latest such add entry"
why = "The spec names no record for 'rows of a visual fix round'; visual.md already writes that reason prefix on every visual fix and capture-fix row, the same way gate and reproduce rounds are told apart. Alternatives weighed: a new row field (schema change for one reader) or keying on the latest gate run (which is what made the old rule pick gate)."
means = ""

[[deviations]]
what = "After the closing gate passes, the bottom visual rule is skipped when an ok visual run started after the milestone's latest row add entry of any kind"
why = "Without this the old rule (a visual pass after the latest gate run) would demand a second capture after the closing gate. Keying on any row add keeps the old behaviour when the closing gate fails and gate-fix rows change the code after the recapture: the states are captured again then."
means = ""

[[tangential]]
kind = "debt"
area = "docs/flows/v2-run-loop/design/verbs.md"
summary = "The step table under 'Where a run stands' has no rule for a done visual fix round; plan next and plan-engine.md now route it to visual before gate."
why = "D35 names that table as plan next's rule source, so it now disagrees with the verb by one row."

[[checks]]
command = "cargo clippy --manifest-path tomlctl/Cargo.toml --all-targets"
result = "pass"

[[checks]]
command = "rustfmt --edition 2024 --check tomlctl/src/plan/next.rs"
result = "pass"

[[checks]]
command = "rustfmt --edition 2024 --check < tomlctl/tests/plan_next.rs"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-tests=fail -E 'test(/^plan_next::/)'"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"
```

## What changed

- `tomlctl/src/plan/next.rs`: a new step rule sits after `settle` and before the gate rules. It names `visual` when the milestone has rows added with a `visual <id> round ` reason, has no `[[visual_accept]]`, and no `visual:<id>` run that finished `ok` started after the latest such add. So a done visual fix round is re-captured before any gate. Once that recapture passes, the existing `added_after` gate rule names `gate` for the one closing full gate. The bottom `visual` rule now also stands satisfied when, after a visual fix round, an ok visual run started after the milestone's latest row add, so a passing closing gate leads to `commit` rather than a second capture. Helpers `visual_ok_since` and `latest_added` were added. Every other step rule is unchanged.
- `tomlctl/tests/plan_next.rs`: `a_done_visual_fix_round_gives_visual_then_one_closing_gate` walks one milestone through the sequence: fix round done gives visual, a recapture passes and gives gate, and the closing full gate passes and gives commit.
- `claude/skills/tomlctl/references/plan-engine.md`: the step rules table gains the visual fix round row before `gate`, and the `visual` row says how a recapture after a fix round stands once the closing gate passes.

The new test and the 15 existing `plan_next` tests pass (16 in all). gate.md's matching edit belongs to another task under D36 and was not touched.
