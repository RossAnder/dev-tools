Verdict: One minor duplicate, in test code only: `tail_after` (`tomlctl/src/cli/dispatch/tests/finding_classes.rs:215`) rewrites the whole-word match of `anchor::symbol_regex` (`tomlctl/src/anchor.rs:10`); the shipped code of the change adds no copy and removes one.

```toml sources
read_at = "d2b1c6fd0b6759f5eaf189cc7fc7d93ffbe2a506"
dirty = ["claude/skills/tomlctl/references/plan-duplicates.md", "tomlctl/src/cli/dispatch/tests/finding_classes.rs", "tomlctl/src/plan/checkpoint.rs", "tomlctl/src/plan/emit.rs", "tomlctl/src/plan/next.rs"]

[[source]]
path = "tomlctl/src/cli/dispatch/tests/finding_classes.rs"
line = 215
claim = "tail_after finds a text whose start is no tail of a longer identifier, and returns what follows it"

[[source]]
path = "tomlctl/src/anchor.rs"
line = 10
claim = "symbol_regex matches a symbol as a whole word, with a boundary only at an end that is a word character"

[[source]]
path = "tomlctl/src/plan/checkpoint.rs"
line = 211
claim = "last_reproduce is the one home of the latest finished reproduce run"

[[source]]
path = "tomlctl/src/plan/emit.rs"
line = 1059
claim = "dispatched_files calls last_reproduce"

[[source]]
path = "tomlctl/src/plan/next.rs"
line = 274
claim = "step calls last_reproduce"

[[source]]
path = "tomlctl/src/plan/emit.rs"
line = 1062
claim = "the test for which implement runs count as launches, on a line this change did not write"

[[source]]
path = "tomlctl/src/plan/checkpoint.rs"
line = 203
claim = "the same launch test inside first_launch, also there before this change"

[[source]]
path = "tomlctl/src/plan/run_duplicates.rs"
line = 123
claim = "folder_of does what the new --folder text says"

[[source]]
path = "claude/skills/implement-engine/references/shared-code.md"
claim = "the classes of copy, and that agreeing copies in tests and prose stay"
```

```toml duplicates
[[duplicate]]
what = "finding a text in a line only where it starts a whole identifier"
copies = ["tomlctl/src/cli/dispatch/tests/finding_classes.rs:215", "tomlctl/src/anchor.rs:10"]
home = "tomlctl/src/anchor.rs"
class = "other"
shipped = true
older = true
```

## Answer

One duplicate, of class `other`. `tail_after` (`finding_classes.rs:215-229`), which this change widened from `call_tail`, applies by hand the boundary rule `symbol_regex` (`anchor.rs:10-25`) holds: no ASCII letter, digit or `_` before the match, and none asked for after a bracket.

- **Home and better copy**: `tomlctl/src/anchor.rs`. `symbol_regex` bounds both ends and has its own tests.
- **Worth**: low. The copy is in a test, the two agree today, and `symbol_regex` compiles a pattern per call, so the caller would have to build each pattern once outside its line loop.
- **`shipped`** is true only because the older copy is shipped code; the repeating side is a test.

The change itself folds the reproduce-run query of `emit.rs` and `next.rs` into `last_reproduce` (`checkpoint.rs:211`), and uses `implement_step` in `emit.rs`.

Not in the block, because this change did not write it: which `implement:<id>` runs count as launches (same step, not skipped) stands in both `first_launch` (`checkpoint.rs:203`) and `dispatched_files` (`emit.rs:1062`), with like tests in `run_notes.rs:80`, `run_report.rs:175` and `:212`, and `lane.rs:384`.

## Findings

- **Library/API or file**: `tomlctl/src/cli/dispatch/tests/finding_classes.rs:215` `tail_after`
- **Source**: `tomlctl/src/anchor.rs:10-25`; `git diff HEAD` over the five files
- **Evidence-grade**: high that the two rules agree for the texts passed; medium that joining them is worth it
- **Finding**: `tail_after` rewrites the whole-word match `anchor::symbol_regex` already gives; call that, or drop this as a small test helper.
- **Details**: The two callers pass `Finding {` (line 136) and `<helper>(` (line 191). Both start with a word character and end in a bracket, so `symbol_regex` asks for a boundary at the front only, as `tail_after` does. The tail is the line from the match's end. `symbol_regex` is `pub(crate)`, so the test module can reach it.
- **Counter**: Building the pattern once per helper may make the test longer than the 15 lines it saves, in which case the copy should stay; no build was run to try it.
- **Instances**: `finding_classes.rs:tail_after`, `anchor.rs:symbol_regex`; searched `next_back\(\)|is_ascii_alphanumeric\(\)` over `tomlctl/src`, `tomlctl/tests`, `xtask` and `glimpse/src`; complete for that spelling
- **Impact on plan / report**: no change to shipped behaviour; a candidate to drop

Coverage: read the whole diff, `plan-duplicates.md`, `finding_classes.rs`, `shared-code.md` and `run_duplicates.rs` to line 330; in `checkpoint.rs`, `next.rs` and `emit.rs`, the changed functions and those around them, not every line. No file of the five is untracked. Checks run: `tomlctl owners list` over the five paths (by concern; O51 and O56 bear on the change, and it calls their helpers), searches for reproduce and implement run queries, `RunState::Skipped`, and the folder rule. Ruled out: `visual_ok_since`, `visual_passed` and `duplicates_settled` in `next.rs` (each accepts different outcomes for its own reason); the time comparisons in `next.rs:274` and `emit.rs` (one dates a fix, the other a launch); the new `--folder` text (agrees with `folder_of`, `escapes` and `canonical_path`, and no other page repeats it); the class-and-severity listing repeated in two tests, and the `Finding` fixtures (tests spelling out their own setup); `carries_marker` in `backlog/add.rs`, `names_id` in `backlog/reconcile.rs` and `mentions` in `review/schedule.rs` (different boundary rules for credentials, ids and paths).
