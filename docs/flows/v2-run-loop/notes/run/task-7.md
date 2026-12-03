Status: done — review apply now refreshes the applying run's plan_digest entry for each record it writes

```toml run-note
files_touched = [
  "tomlctl/src/plan/target.rs",
  "tomlctl/src/review/apply.rs",
  "tomlctl/tests/plan_approve.rs",
  "claude/skills/tomlctl/references/review-dispositions.md",
]

[[deviations]]
what = "The digest refresh is written inside apply.rs's existing stamp mutation, not through a helper in review/runs.rs; runs.rs and tests/review_plan_records.rs are unedited"
why = "Putting the refresh in the same review-store write as the finding's stamp makes the two atomic, so no run can hold a stamped apply without its digest entry or the reverse. runs.rs only stamps the digest at run start, so it had nothing to change. The alternative, a runs.rs helper called after the stamp, would mean a second store write and a window where the two disagree"
means = "task files list runs.rs and review_plan_records.rs as edit"

[[deviations]]
what = "No existing plan_approve.rs test was rewritten; the three new apply_refreshes_digest_ tests sit next to only_a_delta_scoped_recheck_clears_a_hand_edit, which still holds"
why = "None of the existing digest tests runs review apply. Their fixtures either change a record by hand or use a hand-written run with no plan_digest, so under the new rule they assert the same things they did before"
means = "detail: update the tests that pin the old semantics"

[[deviations]]
what = "Only an `applied` outcome refreshes the digest. A record `already` equal to new (recovered) is left unrefreshed"
why = "The design says an apply that changes nothing changes no digest. As a result, an edit that landed but lost its stamp, and was then recovered, stays in the delta until a re-check runs. That is the cautious side"
means = "design/verbs.md#review-digest-refresh"

[[tangential]]
kind = "question"
area = "tomlctl/src/review/apply.rs"
summary = "The refresh goes to the finding's own run. When a later run already digests the same key, review_delta takes the latest run holding the key, so applying an older run's finding after a newer run started still leaves the record in the delta"
why = "As the design specifies, this is correct. The case is rare: fixes are normally applied before the next re-check starts. It may surprise someone who applies a stale finding late"

[[checks]]
command = "cargo clippy --manifest-path tomlctl/Cargo.toml --all-targets"
result = "pass"

[[checks]]
command = "rustfmt --edition 2024 --check tomlctl/src/review/apply.rs tomlctl/src/plan/target.rs tomlctl/tests/plan_approve.rs"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- plan::target::tests review::apply::tests"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-tests=fail -E 'test(/apply_refreshes_digest_/)'"
result = "not-run"
```

## What changed

- `tomlctl/src/plan/target.rs`: new `pub(crate) fn record_digest(slug, key) -> Result<Option<String>>`. It returns the digest entry `plan_digest` would give one target, hashed the same way: `hash_json` of the store value for task, spec, milestone, decision, contract and handover targets, and the section-body hash for brief and design targets. An entry target is normalised through `digest_key`. It returns `None` when the record or section is absent. The brief and design hashing in `digest_of` now goes through the shared helpers `brief_text`, `design_text` and `section_digest`, so the per-record hash and the whole-plan digest cannot drift apart. The behaviour of `digest_of` is unchanged; the existing target unit tests pass.
- `tomlctl/src/review/apply.rs`: on an `Applied` outcome, apply computes `record_digest(slug, digest_key(target))` after the write. It passes the result to `stamp`, which sets that entry in the finding's run's `plan_digest` inside the same review-store mutation as the stamp, and only when the run holds a digest. The `Already`, stale and dry-run paths leave every digest untouched.
- `tomlctl/tests/plan_approve.rs`: new `Reviewed` helpers: `confirmed_files_fix` (a run started through `review run start`, with one appended cell and a confirmed, cited finding that adds `src/c.rs` to `task:add-guard.files`), `apply`, `digest_entry` and `retype_files`. The new tests are:
  - `apply_refreshes_digest_so_an_applied_record_leaves_review_delta`
  - `apply_refreshes_digest_but_a_hand_edit_after_the_apply_is_listed_again`
  - `apply_refreshes_digest_never_when_the_apply_changes_nothing`, where a hand edit makes the value equal `new`, the apply reports `already`, the digest entry is unchanged and the record stays in the delta.
- `claude/skills/tomlctl/references/review-dispositions.md`: a **Review digest** bullet under `review apply` states the rule.

The accept check is `Run by: gate` and writes a build, so it was not run here. The new tests compile under clippy `--all-targets`, but their runtime behaviour has not been exercised: the fixture's hand-appended cell, `--incomplete` finish and cited tier follow the existing `review_ran_is_refused_after_review_apply_rewrites_an_accept_entry` test's pattern.

Security: this touches no input validation or authentication. The digest entry is written only for a record the apply has just written itself, and the delta still compares against the current stores, so a later hand edit cannot hide behind it. The third test covers that case.
