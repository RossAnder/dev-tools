Status: done — review triage --picks records apply_picks on a run; run show and run list print it

```toml run-note
files_touched = ["tomlctl/src/review/triage.rs", "tomlctl/src/review/runs.rs", "tomlctl/src/review/run_show.rs", "tomlctl/src/review/fields.rs", "tomlctl/tests/review_triage.rs", "claude/skills/tomlctl/references/review-dispositions.md", "claude/skills/tomlctl/references/review-runs.md", "claude/skills/tomlctl/references/review.md"]

[[deviations]]
what = "A finding belongs to its own run and to each run in its seen_in. Without --run, the picks go to the newest run (in store order) that every pick belongs to"
why = "the run report that triage presents lists a finding under its own run and under every run that saw it again (digest report_rows). Matching on `run` alone would refuse picks taken from one report. Narrowing to `run` only is a one-line change in picks_run"
means = "detail: every picked finding must belong to one run"

[[deviations]]
what = "--picks refuses --expect-status, and --run is now shared by --convert and --picks through a new NOT_RUN conflict list; --ndjson, --trigger and --targets conflict with --picks"
why = "picks change no status, so a status compare-and-set has nothing to compare"
means = ""

[[deviations]]
what = "run show's report is built in run_show.rs, not runs.rs; the file was granted by request Q3"
why = "runs.rs holds start, update, finish and list; its module header says run show lives in run_show"
means = "files: tomlctl/src/review/runs.rs for run show"

[[checks]]
command = "cargo clippy --manifest-path tomlctl/Cargo.toml --all-targets"
result = "pass"

[[checks]]
command = "rustfmt --edition 2024 --check (triage.rs, runs.rs, run_show.rs, tests/review_triage.rs; fields.rs through stdin)"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- review::fields review::triage"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-tests=fail -E 'test(/^review_triage::picks_/)'"
result = "not-run"
```

## What changed

- `tomlctl/src/review/triage.rs`: added `--picks`, a bool, to the disposition mode group. `run()` sends it to `record_picks` before any other disposition is read. The ids are deduplicated by a new `distinct_ids` helper, which the other modes now share. `picks_run` chooses the run. With `--run`, that run must exist and every pick must belong to it, and a refusal names each outside id with its run. Without `--run`, it takes the newest run that every pick belongs to, and when no run holds them all it refuses, naming the runs and `--run`. An unknown id is refused by name. The ids replace `apply_picks` on the run's `rest` table, and the run is checked again under the lock. A replay of the stored list writes nothing and prints `unchanged: true`. Output: `{ok, mode: "picks", run, apply_picks, unchanged}`. No finding status is touched.
- `tomlctl/src/review/fields.rs`: registered `apply_picks` on the Run record as computed StrList with RECORD_STATE visibility, so `run update --set` refuses it.
- `tomlctl/src/review/runs.rs`: `run list` rows carry `apply_picks`, null when the run has none.
- `tomlctl/src/review/run_show.rs` (granted by request Q3): `run show` prints `apply_picks`, null when the run has none.
- `tomlctl/tests/review_triage.rs`: six `picks_` tests:
  - picks are recorded, no status changes, and a replay is a no-op;
  - a second call replaces the first;
  - `--run` selects the run, and the shared-run default goes through `seen_in`;
  - picks spanning runs without `--run` are refused;
  - an unknown id is refused, and so are `--expect-status` and a second mode;
  - `run show` and `run list` print the field.
  The new helper `run_with_f9` reuses the existing `second_run` helper.
- References:
  - `review-dispositions.md` gets the `--picks` row, the `--run` row widened to cover it, an example, and a paragraph on the mode.
  - `review-runs.md` names the field in the `run list` and `run show` outputs.
  - `review.md` gets a store-shape line and an entry in the computed record fields paragraph under the field catalogue.

Request Q3: p1 (`tomlctl/src/review/run_show.rs`) granted; c1 (files change) granted.

The accept check is the gate's, so I did not run it. The first clippy run failed in `tomlctl/src/plan/lane.rs`, the in-flight edit of another task, and was clean once that landed.
