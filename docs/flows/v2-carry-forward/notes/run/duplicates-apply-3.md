Verdict: Five duplicates: the reproduce check's `run_dir` rule now reads two ways (claude/skills/implement-engine/references/apply-rows.md:77 against claude/skills/tomlctl/references/plan-engine.md:367), the query for ignored paths is written twice in shipped code (tomlctl/src/gate/run_list.rs:577), and three smaller copies sit in prose and tests.

```toml sources
read_at = "40965f5ec2485ff28681ac6880e945d500a9cc19"
dirty = ["claude/skills/implement-engine/references/apply-rows.md", "claude/skills/review-engine/SKILL.md", "claude/skills/review-engine/references/agent-waves.md", "claude/workflows/review-pipeline.js", "tomlctl/src/backlog/evidence_ops.rs", "tomlctl/src/gate/run_list.rs", "tomlctl/src/git_stdin.rs", "tomlctl/tests/plan_check.rs", "tomlctl/tests/review_digest.rs"]

[[source]]
path = "claude/skills/implement-engine/references/apply-rows.md"
line = 77
claim = "Says run_dir names the store when the milestone links more than one store"

[[source]]
path = "claude/skills/tomlctl/references/plan-engine.md"
line = 367
claim = "Says run_dir names the store when more than one store has units"

[[source]]
path = "tomlctl/src/plan/emit.rs"
line = 1169
claim = "several counts the stores left after those with no defect unit are dropped"

[[source]]
path = "tomlctl/src/gate/run_list.rs"
line = 577
claim = "The new ignored_paths runs check_ignore and splits its output"

[[source]]
path = "tomlctl/src/backlog/evidence_ops.rs"
line = 432
claim = "ignored_set runs check_ignore and splits its output, and is now private"

[[source]]
path = "tomlctl/src/gate/base.rs"
line = 369
claim = "A third caller splits check_ignore's output, through its private nul_split"

[[source]]
path = "tomlctl/src/git_stdin.rs"
line = 197
claim = "check_ignore returns raw bytes, so each caller parses them"

[[source]]
path = "claude/skills/review-engine/SKILL.md"
line = 224
claim = "States that a same_as row gets its own verifier, again at 225 and 230"

[[source]]
path = "claude/skills/review-engine/references/agent-waves.md"
line = 118
claim = "States the same_as rule for the fallback dispatch"

[[source]]
path = "claude/workflows/review-pipeline.js"
line = 397
claim = "The code that keeps a same_as row out of every batch"

[[source]]
path = "tomlctl/tests/plan_check.rs"
line = 1104
claim = "First of two identical link closures, with the same check loop after it"

[[source]]
path = "tomlctl/tests/plan_check.rs"
line = 1138
claim = "Second identical link closure"

[[source]]
path = "tomlctl/tests/review_digest.rs"
line = 465
claim = "The closure that turns a verdict row into a panel seat's"

[[source]]
path = "tomlctl/tests/review_digest.rs"
line = 529
claim = "The same seat replacement written inline"
```

```toml duplicates
[[duplicate]]
what = "when the reproduce check's run_dir carries the store's name"
copies = ["claude/skills/implement-engine/references/apply-rows.md:77", "claude/skills/tomlctl/references/plan-engine.md:367"]
home = "claude/skills/tomlctl/references/plan-engine.md"
class = "differs"
shipped = false
older = true
own = true

[[duplicate]]
what = "asking git which of a list of paths are ignored and reading its NUL-separated answer into a set"
copies = ["tomlctl/src/gate/run_list.rs:577", "tomlctl/src/backlog/evidence_ops.rs:446", "tomlctl/src/gate/base.rs:369"]
home = "tomlctl/src/git_stdin.rs"
class = "rule-twice"
shipped = true
older = true
own = true

[[duplicate]]
what = "the rule that a finding carrying same_as gets a verifier of its own"
copies = ["claude/skills/review-engine/SKILL.md:224", "claude/skills/review-engine/SKILL.md:225", "claude/skills/review-engine/SKILL.md:230", "claude/skills/review-engine/references/agent-waves.md:118"]
home = "claude/skills/review-engine/SKILL.md"
class = "other"
shipped = false
older = true
own = true

[[duplicate]]
what = "the test closure that makes a symbolic link in the flow's repository, and the loop that matches each finding to its path"
copies = ["tomlctl/tests/plan_check.rs:1104", "tomlctl/tests/plan_check.rs:1138"]
home = "tomlctl/tests/plan_check.rs"
class = "other"
shipped = false
older = false
own = true

[[duplicate]]
what = "turning a fixture verdict row into one panel seat's verdict"
copies = ["tomlctl/tests/review_digest.rs:465", "tomlctl/tests/review_digest.rs:529"]
home = "tomlctl/tests/review_digest.rs"
class = "other"
shipped = false
older = true
own = true
```

## Answer

1. **`run_dir` of a reproduce launch (`differs`).** `apply-rows.md:77` and `plan-engine.md:367` disagree, and `plan-engine.md` is right: the code counts only stores that still have a defect unit. Home: `plan-engine.md`.
2. **Which paths git ignores (`rule-twice`).** `ignored_paths` (`run_list.rs:577-588`) and `ignored_set` (`evidence_ops.rs:432-453`) both run `check_ignore` and split its bytes; `base.rs:369` does so through its own `nul_split` (389-395). Home: `git_stdin.rs`, beside `check_ignore`. The new copy handles more, since it retries path by path; the old one is right to report "no answer". Share the parsing and leave each failure rule with its caller.
3. **A `same_as` row gets its own verifier (`other`).** Written three times in the engine's `SKILL.md` and once in `agent-waves.md`. Best copy: `SKILL.md:230`, which gives the reason and covers every family.
4. **Link closure and match loop in `plan_check.rs` (`other`).** Lines 1104-1106 and 1138-1140 are identical, as are the loops at 1114-1117 and 1161-1164. Neither is better; make them helpers in that file.
5. **Panel seat verdict in `review_digest.rs` (`other`).** The older closure at 464-466 is better, since it takes any finding and verdict; lift it to a function and use it at 527-531.

## Findings

- **Library/API or file**: claude/skills/implement-engine/references/apply-rows.md:77, the paragraph on `plan emit reproduce-units`
- **Source**: tomlctl/src/plan/emit.rs:1169 `let several = by_store.len() > 1;`, after `units.retain(|unit| !unit.findings.is_empty())` and `if !units.is_empty()`; claude/skills/tomlctl/references/plan-engine.md:367
- **Evidence-grade**: high
- **Finding**: `apply-rows.md` says `run_dir` names the store "when the milestone links more than one store"; make it "when more than one store has units", or drop the clause and point to `plan-engine.md`.
- **Details**: With two linked stores of which one holds only cleanups, the code adds no store name, as `plan-engine.md` says. This change rewrote the start of the same paragraph to count only stores holding a defect and left this clause on the old rule. The fix touches `apply-rows.md` alone.
- **Counter**: Wrong if `by_store` also held stores with no unit; the lines before the count show it does not.
- **Impact on plan / report**: a one-clause wording fix. The orchestrator uses the printed `run_dir` as it stands, so no run goes wrong today.

- **Library/API or file**: tomlctl/src/gate/run_list.rs:577 `ignored_paths`
- **Source**: tomlctl/src/backlog/evidence_ops.rs:432 `ignored_set`; tomlctl/src/gate/base.rs:369 and 389 `nul_split`; tomlctl/src/git_stdin.rs:197 `check_ignore`
- **Evidence-grade**: high
- **Finding**: Give `git_stdin.rs` one function that returns the ignored paths as a set of strings, and have the three callers use it.
- **Details**: `check_ignore` is the recorded owner of the question but returns raw bytes, so each caller splits them. Before this change `plan/check.rs` called `ignored_set`; the change moved it to the new `ignored_paths` and made `ignored_set` private. The two treat a refusal differently on purpose: `ignored_set` answers `None`, which the evidence audit reports, while `ignored_paths` asks for each path alone. That part should stay apart. The fix touches `git_stdin.rs`, `run_list.rs`, `evidence_ops.rs` and `base.rs`.
- **Counter**: Weaker if the few lines of splitting are judged too small to share; the failure rules alone would not make this a duplicate.
- **Instances**: `run_list.rs:ignored_paths`, `evidence_ops.rs:ignored_set`, `base.rs:ignored_under`. Swept `check_ignore\(|ignored_set|nul_split` over `tomlctl/src`; complete. `gates_config.rs:ignored` asks only whether the answer is empty, and `worktree.rs:ignore_rules` reads the verbose records, so neither is a copy.
- **Impact on plan / report**: one small shipped-code fix across four files.

- **Library/API or file**: claude/skills/review-engine/SKILL.md:224, the depth table, with lines 225 and 230
- **Source**: claude/skills/review-engine/references/agent-waves.md:118; claude/workflows/review-pipeline.js:397
- **Evidence-grade**: high
- **Finding**: State the rule once in `SKILL.md`, at line 230 for all families, and take it out of the two table cells.
- **Details**: All copies agree with the code, so nothing is wrong yet. The row in `agent-waves.md` is the dispatch table the fallback follows and can stay as the working form of the rule. The two reverify sentences (`SKILL.md:230`, `agent-waves.md:130`) also repeat each other and were there before this change.
- **Counter**: Dropped if the depth table is meant to be read alone, without the paragraph under it.
- **Impact on plan / report**: optional tidy-up.

- **Library/API or file**: tomlctl/tests/plan_check.rs:1104, closure `link`; tomlctl/tests/review_digest.rs:529
- **Source**: tomlctl/tests/plan_check.rs:1138; tomlctl/tests/review_digest.rs:465
- **Evidence-grade**: high
- **Finding**: Lift the link closure, the match loop and the seat closure into helper functions of their own test files.
- **Details**: Both link closures and both loops came with this change. The seat closure was there before, inside one test, so the new test could not call it and wrote the replacement again.
- **Counter**: Not worth a fix if the project accepts repeated set-up inside one test file.
- **Impact on plan / report**: optional tidy-up, tests only.

Coverage: read the whole diff of the named files; `tomlctl/src/review/select.rs` is unchanged and none of the files is untracked. Beyond the diff I read only the parts of files each candidate led to, and ran the owner list for the changed files and `rg` sweeps, with no build or test. Ruled out: the milestone id pattern in five workflow scripts (documented, and now pinned by a test); `ReadIntegrityArgs` literals left in tests (each sets `strict_read` to true or from an argument); `"elaboration"` literals left in `milestone.rs` and `schema.rs` (review field and stored key names, not the trail field); the test for a clear item (now stated once in `in-a-flow.md`, the others point to it); the `finished_by_drop` filters (each calls the one helper); the disposition list in `measurement.md` (a short index of `review.md`, and they agree); the `--after` limits in `rest-of-flow.md` (a reminder of the verb's reference at the point of use); verdict row fixtures in separate test files (each file builds its own).
