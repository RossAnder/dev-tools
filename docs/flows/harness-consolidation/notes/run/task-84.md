Status: done — root CLAUDE.md rewritten for the plain harness, one section per command family

```toml run-note
files_touched = ["CLAUDE.md"]

[[deviations]]
what = "Added a 'Flow data layout' section (layout stamp, the unmigrated-repo refusal, the layout module, the registry) and a `cargo xtask migrate` line under Build & test, replacing the 'Flow registry & plansDirectory' section"
why = "The survey keeps one registry sentence there; the stamp and the migration are what a session after the cutover meets first, and nothing else in the root file named them"
means = "survey-5 section 3.1 rows 133-137"

[[deviations]]
what = "Rewrote the rust-lld transient gotcha to name .claude/gates.toml's transient list rather than passing the signature to the verification agent"
why = "The survey marks that line KEEP, but the verification agent no longer runs gates; .claude/gates.toml carries `transient = [\"rust-lld: failed to write output.*[Pp]ermission denied\"]`"
means = "survey-5 section 3.1 row 94 (KEEP)"

[[deviations]]
what = "Split the sub-agents bullet into a plan-worker bullet, an ad hoc implement-*/research-* bullet and a shared transient-failure bullet"
why = "The old bullet interleaved worker and non-worker rules ('the rest of this bullet is for the other sub-agents'); implement-* and research-* stay for ad hoc use by settled decision 7, so their rules stay, separated"
means = "survey-5 section 3.1 row 81"

[[deviations]]
what = "Dropped the docs/ideas plan-probes citation from the Planning section and kept only the fact it recorded (a symlinked Workflow script is found)"
why = "The file name contains '-v2', which the accept check forbids, and F prunes docs/ideas"
means = "survey-5 section 3.1 rows 51-56 (rename)"

[[tangential]]
kind = "debt"
area = "tomlctl/src/plan/gate/run_dir.rs"
summary = "task-check still writes its run dir under .implement-v2-runs/ (the installed binary predates the layout flip), so the cutover install changes where check records land"
why = "Expected until the cutover handover installs the new binary; worth confirming the first post-cutover task check writes .implement-runs/"

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 84"
result = "pass"
```

## What changed

`CLAUDE.md`, paragraph by paragraph per survey-5 section 3.1:

- Hook paragraph: cut the story-blocks verifier; the dispatch-tests gate list is unchanged and still matches the hook's own comment. Gate-stamp paragraph: "A plan" and "for the engines"; added that `.claude/gates.toml` carries the `transient` patterns.
- Deploy paragraph: now names `scripts/link-claude.sh` (prune dangling repo links, then link; `--dry-run`) and the `themes/claude/` source, replacing the two old link scripts.
- Gotcha on `--no-verify`: example is now `plan-worker-forbidden-ops` across the lite and deep plan workers.
- Agent tiers: recast around `plan-worker-lite`/`-deep`; `implement-*`/`research-*` kept as ad hoc agents; `flow-bootstrap` gone; `verification` described by its real users (review baselines, visual-pass capture). One-shot rule kept, pool exceptions cut.
- Review / Planning / Implement / Apply: plain command, skill, Workflow (`review-pipeline`, `plan-review`, `plan-investigate`, `plan-prove`, `implement-milestone`, `implement-visual`) and store names (`review.toml`, `.claude/review/`, `.review-runs/`, `.implement-runs/`); cut every v1 clause; plan mode is records-only; `.review-runs/` described as ignored by the `.gitignore` tomlctl writes at its root (the old "git-ignored" claim is corrected; tomlctl/src/review/runs.rs writes it); `/implement` now notes the `plan close` offer.
- Build discipline: flow list is `/implement` and `/apply`; no SPA or second target dir; orchestrator bullet replaced by the gate model (`tomlctl gate run-list`, `siblings:` in each dispatch).
- Build tuning: cut the profile corollary, the `--profile quick` bullet and the uncacheable-crate clause.
- Build & test: cut render-progress-log, the drift/render text of `tasks check`, the second verifier; `command_lint` and `carrier_invokes_required_skills` described as they now are (carriers.rs maps carriers to tomlctl, dialogue, engine and backlog-capture skills); added `cargo xtask migrate`.
- Sibling crates: the deleted crate's bullet cut. Testing discipline: `/test-bootstrap` and `test-author` only. Task store: restated store-only. Registry section replaced by Flow data layout. Integrity: ledger wording and `backfill-dedup-id` cut. Backlog: `TANGENTIAL:` kept, attributed to `implement-*`/`research-*`, which still carry it.

The `cargo xtask migrate` line describes the contract in tasks 73 and 74's specs (`<folder>`, `--apply`, `--apply --abandon-open-runs`, backup, stamp); those tasks are still in flight, so the line could not be checked against their code.
