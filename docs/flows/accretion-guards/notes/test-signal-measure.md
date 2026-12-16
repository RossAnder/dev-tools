Verdict: Both signals are literal-marker counts in `Repo::count_at_head` / `count_in_window` (tomlctl/src/review/survey.rs:766, :811), measured per 1000 lines of *all* matched `.rs` lines, tests included. A line measure needs a test-line classifier that includes Rust's inline `#[cfg(test)] mod` blocks, a source-only denominator and a new threshold form. On this repo the count reads 16.6/kloc at HEAD (25 needed) and 8.8/kloc over 90 days (40 needed), so neither fires, while test code is 1.14× production code (53% of all Rust lines).

```toml sources
read_at = "76465e0182cb1294b5fc4b540be6ea4a6997d39a"
dirty = ["docs/flows/accretion-guards/brief.md"]

[[source]]
path = "tomlctl/src/review/survey.rs"
line = 721
claim = "health() dispatches a count detector to count_at_head (no window) or count_in_window (window)"

[[source]]
path = "tomlctl/src/review/survey.rs"
line = 766
claim = "count_at_head reads every tracked file the entry globs match from the working tree; denominator is line_count of all of them (line 791)"

[[source]]
path = "tomlctl/src/review/survey.rs"
line = 811
claim = "count_in_window runs one repo-wide `git log --no-merges -p -U0 --no-renames --max-age` per signal; numerator net marker occurrences, denominator added lines (line 858)"

[[source]]
path = "tomlctl/src/review/survey.rs"
line = 227
claim = "Threshold::reached: PerKloc is measure*1000 >= n*lines; integer thresholds only"

[[source]]
path = "tomlctl/src/review/survey.rs"
line = 363
claim = "a count entry accepts only `files` and `patterns`; any other key is refused"

[[source]]
path = "tomlctl/src/review/catalogue.rs"
line = 134
claim = "DETECT_KEYS is the closed list of detect keys the catalogue gate accepts"

[[source]]
path = "claude/skills/review-lenses/vocabulary.toml"
line = 171
claim = "test-growth (window 90, per_kloc 40) and test-ratio-high (per_kloc 25) declarations, with the per-stack marker literals"

[[source]]
path = "claude/skills/review-lenses/vocabulary.toml"
line = 160
claim = "tests-touched diff signal already holds per-stack test path globs a line measure could reuse"

[[source]]
path = "claude/skills/review-lenses/SKILL.md"
line = 164
claim = "documented threshold semantics: per_kloc over lines of the entry's files at HEAD, or lines added in the window"

[[source]]
path = "claude/skills/review-lenses/lenses/test-pruning.md"
line = 9
claim = "test-pruning activates only on test-growth or test-ratio-high"

[[source]]
path = "tomlctl/tests/review_survey.rs"
line = 380
claim = "existing fixture health_count_uses_per_stack_pattern_and_threshold pins the count semantics both signals use"

[[source]]
path = "docs/flows/accretion-guards/brief.md"
claim = "B-9120b043 problem and proposal, S8"
```

## Answer

**Path.** `review survey` (Survey step of the review engine) → `evaluate` runs stack detectors first, then `Repo::health` (survey.rs:721). A `count` entry runs only if its stack signal is true (`live_entries`). `test-ratio-high` → `count_at_head` (survey.rs:766): it reads every tracked file the entry's `files` glob matches (`**/*.rs` for Rust) from the **working tree**, counts literal markers (`#[test]`, `#[tokio::test`, …) per line, and sums `line_count` of **all** those files. `test-growth` → `count_in_window` (survey.rs:811): one repo-wide `git log --no-merges -p -U0 --no-renames --max-age=<now−90d>`, net marker occurrences (added minus removed) over the lines added. `Threshold::PerKloc` (survey.rs:227) passes when `measure*1000 >= n*lines`. Neither detector applies the run's scope or pathspecs, roots are the stack's roots, and no evidence (the numbers) is recorded.

**Inputs/cost on this repo.** HEAD: 418 tracked `.rs` files, 291,733 lines, read in ≈0.3 s. Window: the `git log -p` emits 104 MB over 945 commits, ≈1.7 s. That patch is not cached on `Repo`, so `doc-growth` runs a second identical `git log -p`.

**Correction to B-9120b043's wording.** The denominator is not "source lines". It is all lines of the matched files, test files included.

**A line measure needs, beside the count:** (1) a test-line classifier: path globs (reuse `tests-touched`'s list, vocabulary.toml:160) **plus** Rust inline `#[cfg(test)] mod` blocks, which hold 68,258 of the 155,474 Rust test lines here (44%); a path-only measure reads 0.43 here and would not fire; (2) a source-only denominator (matched lines minus test lines); (3) schema: a new key in the count entry (survey.rs:363 refuses anything but `files`/`patterns`) and/or `DETECT_KEYS` (catalogue.rs:134), plus a new `Threshold` variant, integer-only today (survey.rs:321-329), e.g. test lines per 1000 source lines; (4) for the window form, a `-U0` hunk cannot tell whether an added line sits inside a `cfg(test)` module, so compare snapshots instead: classify the tree at the window-start commit (`rev-list --before` + `ls-tree` + `cat-file --batch`, 0.06 s here) against HEAD; (5) either-measure-fires semantics, and recording the measured values as `evidence`; (6) a fixture beside review_survey.rs:380, doc updates in review-lenses SKILL.md:164 and review-system.md:381, and, if the verb changes, a capability name for the engine's `--require` list.

**Today on this repo (Rust only; no tsconfig, so `lang:ts` is false):**

| measure | value | threshold | fires |
|---|---|---|---|
| test-ratio-high count, HEAD | 4,844 decl / 291,733 lines = 16.6/kloc | 25 | no |
| test-growth count, 90 d | net 2,802 decl / 317,866 added = 8.8/kloc | 40 | no |
| test:prod lines, HEAD | 155,474 : 136,259 = 1.14 (tomlctl 1.25, statusline 1.23, glimpse 0.76, xtask 0.76) | — | — |
| test:prod net growth, 90 d (snapshot) | +69,007 : +61,650 = 1.12 | — | — |

## Findings

- **Library/API or file**: tomlctl/src/review/survey.rs:766 `Repo::count_at_head`, :811 `Repo::count_in_window`
- **Source**: file read at HEAD 76465e01; vocabulary.toml:171-191
- **Evidence-grade**: high
- **Finding**: Both signals divide marker occurrences by every line of the matched files (tests included), so they measure declaration density, not test volume.
- **Details**: `lines += line_count(&bytes)` (survey.rs:791) runs for every `**/*.rs` file. The window form's `tally.1 += 1` (survey.rs:858) counts every added `.rs` line. The patterns are literal and per-line, with `\n` prepended (survey.rs:386).
- **Counter**: A preprocessing step that excludes test paths from `lines`. Searched survey.rs and catalogue.rs; none exists.
- **Impact on plan / report**: The line measure changes the denominator as well as adding a numerator. The plan should not describe the current denominator as source lines.

- **Library/API or file**: tomlctl/src/review/survey.rs:363 (`CountEntry::parse`), :321 (`Threshold` parse), tomlctl/src/review/catalogue.rs:134 (`DETECT_KEYS`)
- **Source**: file read at HEAD
- **Evidence-grade**: high
- **Finding**: The detect schema is closed. A line measure needs new keys (e.g. test-path globs per entry) and a new threshold form, both accepted by the parser and the catalogue gate.
- **Details**: Count entries reject any key other than `files`/`patterns`. Thresholds are `Integer` or `{ per_kloc = <integer> }` only. The catalogue refuses detect keys outside `DETECT_KEYS`. The semantics are documented in claude/skills/review-lenses/SKILL.md:136-164 and docs/design/review-system.md:381, and both need the new form. Files touched: survey.rs, catalogue.rs, vocabulary.toml, review-lenses SKILL.md, review-system.md, tomlctl/tests/review_survey.rs.
- **Counter**: An existing detect key that already carries a second glob set. None found; `files` on a count signal is not read by `count_at_head`.
- **Impact on plan / report**: One milestone in tomlctl plus a vocabulary edit. `needs-plan`, because the schema choice, the inline-module rule and the window method are separate decisions.

- **Library/API or file**: Rust inline test modules across tomlctl/src, glimpse/src, statusline/src, xtask/src
- **Source**: scratch script, regex `^#\[cfg\(test\)\]\n(#\[..\]\n)*(pub(..) )?mod `, counted from that line to EOF. 236 files match; 6 more carry an indented `#[cfg(test)]`.
- **Evidence-grade**: medium (assumes the test module runs to end of file, the Rust convention; a file with code after its test module is over-counted)
- **Finding**: Path-based test classification misses 44% of this repo's Rust test lines. A Rust line measure must recognise `#[cfg(test)] mod` blocks.
- **Details**: The path globs used were `(^|/)(tests|test|benches)/`, `tests.rs` and `_test(s).rs`. They give 87,216 test-file lines. Inline modules add 68,258. Production is 136,259. Path-only gives 87,216 / 204,517 = 0.43; with inline modules the ratio is 1.14.
- **Counter**: Brace-matched parsing that finds the inline modules end well before EOF in many files. I did not run that check; it would lower the inline figure.
- **Impact on plan / report**: Decide the inline-module rule (marker line to EOF, or brace matching) during planning. Without it, a ratio threshold near 1.0 would not fire on this repo.

- **Library/API or file**: tomlctl/src/review/survey.rs:811 `count_in_window`
- **Source**: `git log --no-merges -p -U0 --no-renames --max-age=<now−90d>` gave 104,368,721 bytes in 1.68 s. `git rev-list -1 --before=<cutoff> HEAD` returned 2a8b6152, and its ls-tree plus `cat-file --batch` over 275 `.rs` blobs took 0.06 s.
- **Evidence-grade**: high (the timings are from one run each)
- **Finding**: Growth in test lines inside inline modules cannot be read from a `-U0` patch. A HEAD-versus-window-start snapshot comparison gives it more cheaply than the log does.
- **Details**: The snapshot gives test lines 86,467 → 155,474 (+69,007) and production 74,609 →136,259 (+61,650). The log's net `#[test]` count (2,802) and the snapshot's (≈3,359) differ, probably because `--no-merges` drops merge-resolved changes; the log also runs once per windowed health signal (`doc-growth` too) with no cache.
- **Counter**: A window semantics that must count lines added (gross churn) rather than net growth. The snapshot cannot give that, and SKILL.md:164 documents the window denominator as "lines added".
- **Impact on plan / report**: Choose net-snapshot or gross-patch for the window line measure. Snapshot is cheaper and sees inline modules.

Coverage: read in full tomlctl/src/review/survey.rs (lines 1-1000), vocabulary.toml (signals section), review-lenses SKILL.md Detectors, the brief and the B-9120b043 row and note. Read in part: catalogue.rs DETECT_KEYS and test-pruning.md frontmatter. Ran measurement scripts in /tmp/plan-scratch/test-signal-measure/ (HEAD count, window log, per-crate line split, window-start snapshot) and `git log -S 'per_kloc = 25'`, which shows only the rename commit ab1160f4, so no rationale for the thresholds is recorded. Ruled out: `lang:ts` and `lang:csharp` entries (no tsconfig or .csproj tracked, so their stacks are false); the threshold values as a deliberate documented choice (no ADR or comment found); scope filtering (health counts ignore run scope by design per survey.md:24, noted only).
