Verdict: three duplicates: the audit sample's classes are decided in `tomlctl/src/review/digest.rs:414` and again in `stats.rs:355`, which count different authors; the tier stamp is written three times (old, backlog B-9203379d); the numbering of task checks twice (minor)

```toml sources
read_at = "2d5f3d5bf703e74757d17c5a05bd108d185e7b44"
dirty = ["claude/skills/review-engine/references/triage-and-close.md", "claude/skills/tomlctl/references/plan-milestone.md", "claude/skills/tomlctl/references/plan-probes.md", "claude/skills/tomlctl/references/plan-task-check.md", "claude/skills/tomlctl/references/review-apply.md", "claude/skills/tomlctl/references/review.md", "tomlctl/src/plan/gate/record.rs", "tomlctl/src/plan/milestone.rs", "tomlctl/src/plan/probes.rs", "tomlctl/src/plan/task_check.rs", "tomlctl/src/review/digest.rs", "tomlctl/src/review/resolve.rs", "tomlctl/src/review/select.rs", "tomlctl/src/review/triage.rs", "tomlctl/src/review/verdict.rs"]

[[source]]
path = "tomlctl/src/review/digest.rs"
line = 414
claim = "`judged` settles a finding with every author but the audit counted, and takes the last deciding verdict's author; the three filters below it sort findings into the sample's classes"

[[source]]
path = "tomlctl/src/review/stats.rs"
line = 355
claim = "`deciding_verifier` settles a finding with only VERIFYING authors counted, and takes the last deciding verdict"

[[source]]
path = "tomlctl/src/review/stats.rs"
line = 400
claim = "`AuditClass::of` sorts an audited finding into confirmed defect, refuted defect or checked cleanup"

[[source]]
path = "tomlctl/src/review/stats.rs"
line = 113
claim = "VERIFYING is verifier, panel and checker, so it leaves the orchestrator out"

[[source]]
path = "tomlctl/src/review/tier.rs"
line = 556
claim = "`cited` settles with verifier and panel counted and reads the latest deciding verdict by `max`"

[[source]]
path = "tomlctl/src/review/verdict.rs"
line = 321
claim = "an orchestrator verdict is refused only on a panel-routed finding, so one can be the latest on any other"

[[source]]
path = "tomlctl/src/review/verdict.rs"
line = 578
claim = "`verdicts_of` filters the stored list"

[[source]]
path = "tomlctl/src/review/verdict.rs"
line = 426
claim = "gathers the verdicts and stamps the tier in place"

[[source]]
path = "tomlctl/src/review/resolve.rs"
line = 519
claim = "`stamp_tier` does the same as a named function"

[[source]]
path = "tomlctl/src/review/triage.rs"
line = 812
claim = "stamps the tier in place on a reopen"

[[source]]
path = "tomlctl/src/plan/task_check.rs"
line = 298
claim = "`--list` counts the checks that are not deferred to number them"

[[source]]
path = "tomlctl/src/plan/task_check.rs"
line = 328
claim = "the run filters the deferred checks out and lets `run_dir::write` number the rest"

[[source]]
path = "tomlctl/src/plan/milestone.rs"
line = 421
claim = "`check_milestone_id` is the one Rust copy of the milestone id rule"
```

```toml duplicates
[[duplicate]]
what = "which class of the audit sample a finding belongs to (standing defect, refuted defect, checker-decided cleanup), from its settled verdict and who decided it"
copies = ["tomlctl/src/review/digest.rs:414", "tomlctl/src/review/digest.rs:427", "tomlctl/src/review/stats.rs:355", "tomlctl/src/review/stats.rs:400"]
home = "tomlctl/src/review/verdict.rs"
class = "differs"
shipped = true
older = true
own = true

[[duplicate]]
what = "stamping a finding's tier from its own verdicts as it opens"
copies = ["tomlctl/src/review/resolve.rs:519", "tomlctl/src/review/verdict.rs:426", "tomlctl/src/review/triage.rs:812"]
home = "tomlctl/src/review/tier.rs"
class = "passed-over"
shipped = true
older = true
own = false

[[duplicate]]
what = "numbering a task's checks: the ones left to the gate are skipped and the rest counted in order"
copies = ["tomlctl/src/plan/task_check.rs:298", "tomlctl/src/plan/task_check.rs:328"]
home = "tomlctl/src/plan/task_check.rs"
class = "other"
shipped = true
older = true
own = true
```

## Answer

1. **Audit class.** `digest.rs:414-451` picks the sample by the same three classes that `stats.rs:355-407` later counts the audits under. They part when an `orchestrator` verdict is a finding's latest: the digest counts it, stats does not. Better copy: stats, which has a name for each class and counts only the calls an audit can overturn. Home: `verdict.rs`, beside `settle`.
2. **Tier stamp.** `verdict.rs:426-432` and `triage.rs:812-816` write out what `stamp_tier` in `resolve.rs:519-524` does. Better copy: `stamp_tier`. Home: `tier.rs`. This change only swapped the filter line in each; backlog item B-9203379d already holds it.
3. **Check numbers.** `--list` and the run each skip the deferred checks and count the rest. Better copy: the run's, since its ids name the logs. Both call `deferral` and `entry_id`, and a new test compares them, so this is minor.

The two `verdicts_of` are no duplicate: the one in `verdict.rs` filters a list, the one in `stats.rs:336` looks up an index built once for the whole view.
The milestone id rule now has one Rust copy, besides the scripts' pattern left on purpose.

## Findings

- **Library/API or file**: `tomlctl/src/review/digest.rs:414` `audit_sample`; `tomlctl/src/review/stats.rs:355` `deciding_verifier`, `:400` `AuditClass::of`
- **Source**: both functions read in full; `stats.rs:113`; `verdict.rs:321-327`
- **Evidence-grade**: high for the two copies, medium for how often they part
- **Finding**: move `VERIFYING`, `deciding_verifier` and `AuditClass` to `verdict.rs`, and have `audit_sample` filter by class
- **Details**: Take a verifier-routed defect the verifier confirmed and the orchestrator then refuted, by `review settle --refute` or a hand-written verdict. The digest offers it as a refuted defect, and stats would count its audit under `confirmed_defect`. The usual sample is drawn before triage, when no such verdict is the latest, so the two mostly agree. `tier.rs:556-565` also reads the latest deciding verdict, by `max` where the others use `last`; it gives the same row, for another question and with checkers left out, so its author set should stay apart.
- **Counter**: `review.md:410` says only the audit's own verdicts are left out, so counting the orchestrator may be meant. The author set would then stay a parameter, both callers passing their own, and only the three classes would be shared.
- **Impact on plan / report**: a fix touches `digest.rs`, `stats.rs`, `verdict.rs` and the sentence at `review.md:410`. A sample drawn again after a settle refute would change, which the fix's note should say.

- **Library/API or file**: `tomlctl/src/review/resolve.rs:519` `stamp_tier`
- **Source**: the three sites, found with `rg 'tier::stamp\('` over `tomlctl/src/review`; `tomlctl backlog list`, B-9203379d
- **Evidence-grade**: high
- **Finding**: move `stamp_tier` to `tier.rs` and call it from all three
- **Details**: Each site gathers the finding's verdicts, calls `tier::stamp` and drops the error so that the write still lands. `verdict.rs` has the index `stamp_tier` takes. `triage.rs` holds a mutable borrow of the finding at that point, so it needs the position instead, and the call after that borrow ends.
- **Counter**: it falls if one caller should report a stamp error; all three comments say the opposite.
- **Instances**: `resolve.rs:stamp_tier`, `verdict.rs:apply_one`, `triage.rs:dispose_all`; complete
- **Impact on plan / report**: known work, recorded before this change

- **Library/API or file**: `tomlctl/src/plan/task_check.rs:298` and `:328`, both in `run`
- **Source**: the function read; `tomlctl/tests/plan_task_check.rs` `a_listed_check_has_the_id_its_run_gives_it`
- **Evidence-grade**: high
- **Finding**: optional: give each check its id once, before the `list` branch, for both to read
- **Details**: The rule for what is deferred and the form of an id each have one home already. What is left twice is the walk that skips and counts.
- **Counter**: the new test fails when the two part, so the copy can cause little trouble.
- **Impact on plan / report**: no change needed

Coverage: read the whole diff of the 18 files (none is untracked), `verdict.rs` from `settle_refute` to the end of `settle`, the parts of `stats.rs`, `digest.rs`, `resolve.rs`, `tier.rs`, `store.rs`, `settle.rs`, `fields.rs`, `run_dir.rs`, `emit.rs` and `task_check.rs` that read verdicts or give ids, the notes of tasks 90 to 92, and the owner entries of 14 of the files, not of `plan-milestone.md`, `plan-probes.md`, `plan-task-check.md` or `review-apply.md`. No test was run. Ruled out: `resolve.rs:399` `decide`, which filters the same verdicts but needs their places in the store; `settle.rs:249`, which looks for one verdict and settles nothing; `latest_verdict` in `fields.rs:1362`, documented as the latest row and not the standing one; `ui_name_well_formed` beside `check_milestone_id`, another rule (lowercase, 64 characters) for another thing; the id rule in `plan-milestone.md` and `plan-probes.md`, and the standing verdict in `review.md`, `triage-and-close.md` and `review-apply.md`, prose that agrees; the panel seats built in `review_digest.rs`, test setup.
