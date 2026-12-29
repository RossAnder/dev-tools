Verdict: Eight duplicates, six in shipped code, one in prose and one in tests; seven have a copy this change wrote, and the two to fix first already disagree: which words of a shell command a redirection names (`tomlctl/src/plan/check.rs:718`, `tomlctl/src/agents/audit.rs:869`) and when the reproduce check is skipped (`claude/skills/implement-engine/SKILL.md:61`, `claude/skills/implement-engine/references/apply-rows.md:63`).

```toml sources
read_at = "d7c3522e2da7e49744e545493733e98cfbace8d3"
dirty = ["claude/skills/implement-engine/SKILL.md", "claude/skills/implement-engine/references/apply-rows.md", "claude/skills/implement-engine/references/drain.md", "tomlctl/src/backlog/evidence_ops.rs", "tomlctl/src/cli/types/plan.rs", "tomlctl/src/plan/check.rs", "tomlctl/src/plan/checkpoint.rs", "tomlctl/src/review/recheck.rs", "tomlctl/src/tasks/schema.rs", "tomlctl/tests/plan_checkpoint.rs"]

[[source]]
path = "tomlctl/src/plan/check.rs"
line = 718
claim = "named_paths walks the lexed tokens of a check and drops comment words and every redirection target, a file read with `<` included."

[[source]]
path = "tomlctl/src/agents/audit.rs"
line = 869
claim = "simple_commands walks the same tokens, marks each redirection target as read or other, and untargeted at 1715 keeps the words no redirection names."

[[source]]
path = "claude/skills/implement-engine/references/apply-rows.md"
line = 63
claim = "The section that owns the reproduce check still skips it only when no row fixes a finding, and says the check asks about a cleanup too."

[[source]]
path = "claude/skills/implement-engine/SKILL.md"
line = 61
claim = "The step table now skips the check when no row fixes a defect; references/drain.md:197 says the same."

[[source]]
path = "claude/skills/tomlctl/references/plan-engine.md"
line = 349
claim = "A cleanup is never reproduced."

[[source]]
path = "tomlctl/src/review/recheck.rs"
line = 48
claim = "recheck-targets --milestone builds its set from milestone_digest and adds removed_surfaces over the digested plan runs."

[[source]]
path = "tomlctl/src/review/runs.rs"
line = 474
claim = "start_digest builds the same set for a run started with recheck_milestone."

[[source]]
path = "tomlctl/src/plan/checkpoint.rs"
line = 646
claim = "departs counts only Finished and Open runs, since an abandoned run's finish is when it was given up; lines 43 and 44 hold the state words done and empty."

[[source]]
path = "tomlctl/src/plan/duplicates.rs"
line = 215
claim = "fix_time counts the same two states, for the same stated reason."

[[source]]
path = "tomlctl/src/plan/progress.rs"
line = 211
claim = "implement_runs counts the same two states as the runs that ran or are running."

[[source]]
path = "tomlctl/src/backlog/evidence_ops.rs"
line = 438
claim = "ignored_set feeds NUL-separated paths to git check-ignore --stdin and reads exit 0, 1 and other; this change only made it pub(crate)."

[[source]]
path = "tomlctl/src/plan/worktree.rs"
line = 108
claim = "ignore_rules feeds the same command, with -v, and reads the same exits, returning git's failure as an error."

[[source]]
path = "tomlctl/src/gate/base.rs"
line = 367
claim = "ignored_under feeds the same command for a list of directories and reads the same exits."

[[source]]
path = "tomlctl/src/tasks/milestones.rs"
line = 22
claim = "The schedule's private constants for the state words empty and done."

[[source]]
path = "tomlctl/src/plan/next.rs"
line = 34
claim = "A third private constant for the state word done, compared with the schedule's state."

[[source]]
path = "tomlctl/src/cli/types/plan.rs"
line = 451
claim = "The --step help of plan run start; line 549 holds the same sentence for plan run skip."

[[source]]
path = "tomlctl/tests/plan_checkpoint.rs"
line = 754
claim = "A local closure builds a trail entry from its key, field, old and new, beside placed, taken_out and milestone_change at 633 to 646, which patch the change builder at 104."

[[source]]
path = "tomlctl/src/tasks/schema.rs"
line = 79
claim = "milestone_ref and MILESTONE_FIELD are the one home of a milestone's trail key and a moved row's trail field."
```

```toml duplicates
[[duplicate]]
what = "which words of a shell command are its own arguments and which a redirection names, read from the lexed tokens"
copies = ["tomlctl/src/plan/check.rs:718", "tomlctl/src/agents/audit.rs:869"]
home = "tomlctl/src/gate/runner/mod.rs"
class = "differs"
shipped = true
older = true
own = true

[[duplicate]]
what = "when a milestone skips the reproduce check"
copies = ["claude/skills/implement-engine/references/apply-rows.md:63", "claude/skills/implement-engine/SKILL.md:61", "claude/skills/implement-engine/references/drain.md:197"]
home = "claude/skills/implement-engine/references/apply-rows.md"
class = "differs"
shipped = false
older = true
own = true

[[duplicate]]
what = "the plan targets a small review of one milestone covers: the milestone's digest and its removed last surface"
copies = ["tomlctl/src/review/recheck.rs:48", "tomlctl/src/review/runs.rs:474"]
home = "tomlctl/src/review/recheck.rs"
class = "rule-twice"
shipped = true
older = true
own = true

[[duplicate]]
what = "which runs count as having run: finished or still open, not skipped or abandoned"
copies = ["tomlctl/src/plan/checkpoint.rs:646", "tomlctl/src/plan/duplicates.rs:215", "tomlctl/src/plan/progress.rs:211"]
home = "tomlctl/src/plan/schema.rs"
class = "rule-twice"
shipped = true
older = true
own = true

[[duplicate]]
what = "asking git check-ignore which of a list of paths are ignored, and reading its exit status"
copies = ["tomlctl/src/backlog/evidence_ops.rs:438", "tomlctl/src/plan/worktree.rs:108", "tomlctl/src/gate/base.rs:367"]
home = "tomlctl/src/git_stdin.rs"
class = "rule-twice"
shipped = true
older = true
own = false

[[duplicate]]
what = "the words for a milestone's schedule state, done and empty, as private constants"
copies = ["tomlctl/src/tasks/milestones.rs:22", "tomlctl/src/plan/checkpoint.rs:43", "tomlctl/src/plan/next.rs:34"]
home = "tomlctl/src/tasks/milestones.rs"
class = "rule-twice"
shipped = true
older = true
own = true

[[duplicate]]
what = "the help sentence saying which --step names other plan verbs read"
copies = ["tomlctl/src/cli/types/plan.rs:451", "tomlctl/src/cli/types/plan.rs:549"]
home = "tomlctl/src/cli/types/plan.rs"
class = "rule-twice"
shipped = true
older = true
own = true

[[duplicate]]
what = "building a change-log entry with a chosen key, field, old and new in the checkpoint tests"
copies = ["tomlctl/tests/plan_checkpoint.rs:754", "tomlctl/tests/plan_checkpoint.rs:633", "tomlctl/tests/plan_checkpoint.rs:640", "tomlctl/tests/plan_checkpoint.rs:646"]
home = "tomlctl/tests/plan_checkpoint.rs"
class = "other"
shipped = false
older = true
own = true
```

## Answer

1. **Words a redirection names** (differs). `named_paths` drops the target of `<`, so a premise that reads an ignored file that way raises no warning. The audit's walk is the better one: it tells a file read from one written. It lacks the comment skip, which `named_paths` has. Home: `gate/runner/mod.rs`, beside `lex`.
2. **When the reproduce check is skipped** (differs). `SKILL.md` and `drain.md` now say "defect"; the owning section in `apply-rows.md` still says "finding" and "failure or cleanup". The new wording is right.
3. **Targets of a one-milestone review.** `recheck.rs` and `runs.rs` must agree and build the set separately. Home: one function in `recheck.rs`, which `runs.rs` already calls for `recheck_targets`.
4. **Runs that ran.** The new filter in `departs` is the third copy. All are equal; `departs` and `fix_time` state the reason. Home: a method on `Run` in `plan/schema.rs`.
5. **Asking git what is ignored.** Three copies, all older; this change only gave `ignored_set` a second user. `ignore_rules` is the better core, since it reports why git failed. Home: `git_stdin.rs`.
6. **State words.** `EMPTY` in `checkpoint.rs` is new, a second copy of a private constant. Home: `tasks/milestones.rs`, made `pub(crate)`.
7. **`--step` help.** One sentence, written twice by this change. Home: one constant in `cli/types/plan.rs`.
8. **Trail entries in tests.** The new closure is the general form the three helpers above it could use.

The milestone trail key and field are folded: no private copy of either is left in the five named files.

- **Library/API or file**: `tomlctl/src/plan/check.rs:718` `named_paths`
- **Source**: `tomlctl/src/agents/audit.rs:869` and `:1715`; `target/debug/tomlctl plan check` over a scratch flow with three premises
- **Evidence-grade**: high
- **Finding**: `named_paths` repeats the audit's reading of redirections and loses the file a `<` reads
- **Details**: In a scratch repository ignoring `node_modules/`, `grep -q x node_modules/a.js` raised `plan/premise-untracked-path` and `grep -q x < node_modules/a.js` raised nothing. `simple_commands` marks the target of `<` and `<>` as `Redirect::Read`, so a shared walk could keep it. `simple_commands` keeps comment words as words, so the shared version needs the comment skip of `named_paths`.
- **Counter**: The doc comment of `named_paths` says it drops redirection targets; if that was meant to cover `<` too, the copies differ by choice, though no test states it (the clean case tests only `>` and `2>`).
- **Impact on plan / report**: a fix touches `tomlctl/src/gate/runner/mod.rs`, `tomlctl/src/agents/audit.rs`, `tomlctl/src/plan/check.rs` and `tomlctl/tests/plan_check.rs`. The smallest fix is to keep the `<` target in `named_paths` alone.

- **Library/API or file**: `claude/skills/implement-engine/references/apply-rows.md:63`
- **Source**: `claude/skills/implement-engine/SKILL.md:61`, `claude/skills/implement-engine/references/drain.md:197`, `claude/skills/tomlctl/references/plan-engine.md:349`
- **Evidence-grade**: high
- **Finding**: the section that owns the reproduce check still gives the skip rule this change corrected in two other files
- **Details**: Line 63 says a milestone where no row fixes a finding skips the check, and that the check asks whether a "failure or cleanup" can still occur. A cleanup is never reproduced, so a milestone of cleanups alone is told to run it here and to skip it in `SKILL.md`. Lines 132 and 183 of the same file also say "finding" where `reproduce-status --milestone` covers defects alone.
- **Counter**: `plan next` decides the step from the store, so an engine that follows it never reaches line 63 for such a milestone.
- **Impact on plan / report**: a wording fix in `apply-rows.md` only.

- **Library/API or file**: `tomlctl/src/review/recheck.rs:48` `ReviewRecheckTargetsArgs::run`
- **Source**: `tomlctl/src/review/runs.rs:474` `start_digest`
- **Evidence-grade**: high
- **Finding**: the targets of a one-milestone review are assembled twice from the same two calls
- **Details**: Both call `milestone_digest` and extend it with `removed_surfaces` over `digested_plan_runs()`. `review.md` promises that a `recheck_milestone` run digests the same targets, and `tests/review_runs.rs` compares the two. This change had to add the second step to `recheck.rs` because `runs.rs` already had it.
- **Counter**: `recheck.rs` must also work with no review store and passes the caller's integrity flags, so a shared function has to take the digested runs, or none, and the flags.
- **Impact on plan / report**: one function in `recheck.rs`, called from `runs.rs`.

- **Library/API or file**: `tomlctl/src/plan/checkpoint.rs:646` `departs`
- **Source**: `tomlctl/src/plan/duplicates.rs:215` `fix_time`; `tomlctl/src/plan/progress.rs:211` `implement_runs`
- **Evidence-grade**: high
- **Finding**: the rule for which runs count as having run is written three times
- **Details**: Each matches `RunState::Finished | RunState::Open`. `Run::state` and `is_open` live in `tomlctl/src/plan/schema.rs`, where a third method fits.
- **Counter**: `checkpoint.rs:199`, `checkpoint.rs:237`, `lane.rs:451`, `run_report.rs:205` and `emit.rs:1063` exclude only skipped runs, because an abandoned run did launch; they are a different rule and must not move.
- **Instances**: `checkpoint.rs:departs`, `duplicates.rs:fix_time`, `progress.rs:implement_runs`; sweep `RunState::(Finished|Open|Skipped|Abandoned)` over `tomlctl/src`; complete
- **Impact on plan / report**: touches `schema.rs` and the three callers.

- **Library/API or file**: `tomlctl/src/backlog/evidence_ops.rs:438` `ignored_set`
- **Source**: `tomlctl/src/plan/worktree.rs:108` `ignore_rules`; `tomlctl/src/gate/base.rs:367` `ignored_under`
- **Evidence-grade**: high
- **Finding**: three functions feed a path list to `git check-ignore --stdin` and read its exits
- **Details**: `ignored_set` answers `None` on any failure and refuses a path outside the root; the other two return git's error. The new caller at `check.rs:681` reads `None` as "nothing is ignored", so a git failure there is silent. `ignored_set` and `ignored_under` need only the set of paths, and `ignore_rules` the matching rule as well.
- **Counter**: The callers want different failure handling, so only the git call and exit reading should move to `git_stdin.rs`; each caller keeps its own mapping.
- **Instances**: the three above; sweep `check-ignore` over `tomlctl/src`, `xtask` and `glimpse/src`; complete. `gates_config.rs:243` asks about one file with `-q` and is not a list read.
- **Impact on plan / report**: no copy was written by this change, so it can wait.

- **Library/API or file**: `tomlctl/src/plan/checkpoint.rs:44` `EMPTY`
- **Source**: `tomlctl/src/tasks/milestones.rs:22`; `tomlctl/src/plan/next.rs:34`
- **Evidence-grade**: high
- **Finding**: the schedule's state words are private there and written again by each reader
- **Details**: `MilestoneState.state` is a plain string, so a renamed word would make a reader's comparison silently false. `DONE` has three copies and `EMPTY` two; `next.rs:35` repeats `UNSTAMPED`, and `UNELABORATED` in `checkpoint.rs` repeats two more.
- **Counter**: The words are printed output and unlikely to change.
- **Impact on plan / report**: make the constants `pub(crate)` in `milestones.rs` and import them in `checkpoint.rs` and `next.rs`.

Coverage: read the whole diff of the 38 files, plus the cited parts of `audit.rs`, `runner/mod.rs`, `worktree.rs`, `gate/base.rs`, `duplicates.rs`, `progress.rs`, `runs.rs`, `milestones.rs`, `next.rs`, `claims.rs`, `flow/tracking.rs` and `git_stdin.rs`; none of the listed files is untracked; ran `owners list` with every path, and one scratch `plan check`, on a debug binary that holds the new class. Ruled out: the three functions named `brief_section` (`check.rs`, `view.rs`, `review/target.rs`), which share `Outline` and differ on purpose over a repeated heading and the heading line; `named_path` against `claims::escapes`, since one must keep a path outside the repository and the other refuses it; the digest's exclusions against `left_out`, since both call `tracking::excluded`; `milestone:<id>.` in `plan/target.rs`, which is the form of a plan target and not the trail key; `"milestone"` in `tasks/update.rs`, a row field name; `is_ancestor` in `checkpoint.rs`, older than this change and documented as reading a missing commit as no ancestor; the digest facts in `plan-check.md`, `plan-next.md` and `run-milestone.md`, which point to or agree with `plan-probes.md`.
