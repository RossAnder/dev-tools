Verdict: Today a handover finding is always advisory (tomlctl/src/review/tier.rs:97) and `review apply` refuses it, even with `--user-accepted` (tomlctl/src/review/apply.rs:411, :594). Routing it through `upsert_handover` takes about four code edits: a match arm in records.rs:470 and :506, removing the tier.rs:97 arm, and replacing the two apply.rs refusals. It also means rewriting the docs and tests that say "checked, never applied", plus one open decision: which tier a handover edit should get.

```toml sources
read_at = "1da5f601e6ce5efe1ae63213cc75671b1ef408d5"
dirty = []

[[source]]
path = "tomlctl/src/plan/records.rs"
line = 470
claim = "record_edit refuses RecordKind::Handover: 'a handover has no review write path'"

[[source]]
path = "tomlctl/src/plan/records.rs"
line = 506
claim = "write_key has an unreachable! arm for Handover; decision and contract go through upsert_decision/upsert_contract with a one-key row"

[[source]]
path = "tomlctl/src/plan/records.rs"
line = 643
claim = "upsert_handover(plan, line, row, task_ids) refuses `done`, checks HANDOVER_SET_KEYS, and updates only the keys the row carries when the row has an id"

[[source]]
path = "tomlctl/src/plan/records.rs"
line = 50
claim = "HANDOVER_KEYS (the review-targetable keys) lists reason, action, when, done_when, source_task and done, but not blocks, ready_check or note"

[[source]]
path = "tomlctl/src/plan/records.rs"
line = 1038
claim = "the unit test expects record_edit to refuse a handover `action` edit"

[[source]]
path = "tomlctl/src/review/tier.rs"
line = 97
claim = "every handover:* target is forced to the Advisory tier"

[[source]]
path = "tomlctl/src/review/tier.rs"
line = 161
claim = "is_user covers decisions, spec.outcome and the required brief sections, not handovers"

[[source]]
path = "tomlctl/src/review/tier.rs"
line = 844
claim = "test a_handover_target_caps_at_advisory pins the current behaviour"

[[source]]
path = "tomlctl/src/review/apply.rs"
line = 411
claim = "apply refuses any handover target ('no verb writes yet') during planning, whatever the tier or --user-accepted"

[[source]]
path = "tomlctl/src/review/apply.rs"
line = 594
claim = "target_edit refuses a handover; the Decision|Contract arm above it builds the RecordEdit that Handover would reuse"

[[source]]
path = "tomlctl/src/review/add.rs"
line = 586
claim = "expect_holds falls back to exact comparison when validate_target_edit errs, so a handover's `expect` is checked today only by equality"

[[source]]
path = "tomlctl/src/plan/stage.rs"
line = 172
claim = "plan check routes plan/handover-incomplete to a hand-run `plan handover set` fix"

[[source]]
path = "claude/skills/review-lenses/lenses/plan-risk.md"
line = 61
claim = "the lens rule: a handover row is checked, never applied, so a missing or malformed one is a defect with no `new`"

[[source]]
path = "claude/skills/review-method/references/plan-records.md"
line = 47
claim = "the target table gives a handover:H<n>.<field> edit as 'nothing: checked, never applied'"

[[source]]
path = "claude/skills/tomlctl/references/review-dispositions.md"
line = 37
claim = "the review apply reference lists a handover:* target among the refusals; line 20 lists it under advisory"

[[source]]
path = "claude/skills/review-engine/references/plan-flow.md"
line = 239
claim = "advisory-tier rows carrying `new` are offered to the user as edits to accept, which apply then refuses for a handover"
```

## Answer

**What happens today.** The plan-risk lens is told to file a malformed or incomplete handover as a defect with no `new` (plan-risk.md:61). With no `new` the tier is Advisory (tier.rs:94-96), and tier.rs:97 would cap it at Advisory anyway. At triage, plan-flow.md:239 offers it as park, backlog, convert or dismiss. Nothing is applied: the user has to run `plan handover set` by hand, which is the hint `plan check` gives (stage.rs:172). There is a latent mismatch. If a finding does carry a `new`, or is converted to one, plan-flow.md:239/244 offers it as an edit for the user to accept, but apply.rs:411 refuses every handover target even with `--user-accepted`. The accepted edit then fails with "no verb writes a handover yet". That message is stale, since `plan handover set` exists.

**What the routing involves.** Five places in the code:
1. In `record_edit`, change the arm at records.rs:470 to `RecordKind::Handover => HANDOVER_KEYS`, refusing `done` explicitly first so the user is pointed to `plan handover done`.
2. In `write_key`, change the arm at records.rs:506 to `upsert_handover(plan, 1, &row, None)`.
3. In tier.rs:97, drop the `|| matches!(target, Handover)` clause.
4. At apply.rs:411, delete the refusal.
5. At apply.rs:594, fold Handover into the Decision|Contract arm.

`stored_form` and the compare-and-set on `expect` need nothing new, because `record_value` already reads handovers (records.rs:567). Tests and docs move with the code: the refusal case in the records.rs:1038 test, `a_handover_target_caps_at_advisory` (tier.rs:844), the tier.rs:8 module doc, the RecordEdit doc ("decision or contract"), plan-records.md:47, review-dispositions.md:20 and :37, and plan-risk.md:37, :61 and :75. Editing those `claude/**/*.md` files triggers the `cli::dispatch::tests` gate.

**Open decision (needs-plan).** Which tier should a handover edit get? If tier.rs:97 is simply dropped, a handover edit can be tiered Cited, so apply writes it without asking. No `check-class` proof exists for `plan/handover-incomplete` (tier.rs CLASS_FIELDS), so it cannot be tiered Mechanical. The alternative is to add Handover to `is_user` (tier.rs:161), which makes it Question or User and keeps a person in the loop for a human-facing step. Or, if handovers stay read-only for review, the smaller fix is to reword the two apply.rs messages and make plan-flow.md:239 stop offering handover edits for acceptance.

## Findings

- **Library/API or file**: tomlctl/src/review/apply.rs:411 `plan_row` handover refusal; tomlctl/src/review/apply.rs:594 `target_edit`
- **Source**: file:line read at HEAD 1da5f601; claude/skills/review-engine/references/plan-flow.md:239,244
- **Evidence-grade**: high
- **Finding**: plan-flow.md offers an advisory handover edit for the user to accept, but `review apply --user-accepted` always refuses it, citing a verb that "does not exist yet" when it does.
- **Details**: The refusal at apply.rs:411 runs before any tier logic is consulted, so no tier or flag can get past it. The message at :412 and :595 says "no verb writes a handover yet", but `plan handover set` → `upsert_handover` (records.rs:593, :643) has updated handovers in place by id since the reshape that B-61a69b9e describes.
- **Counter**: Wrong if plan-flow.md excluded handover targets from the "offered as an edit" path somewhere, but a grep of claude/skills/review-engine for "handover" found no mention.
- **Impact on plan / report**: Either route the target (below), or at least reword both messages and plan-flow.md:239 so they say handovers are review-read-only.

- **Library/API or file**: tomlctl/src/plan/records.rs:465 `record_edit`, :499 `write_key`, :643 `upsert_handover`
- **Source**: file:line read at HEAD 1da5f601
- **Evidence-grade**: high
- **Finding**: The write path for a handover review edit already exists: replacing the refusal and `unreachable!` arms with HANDOVER_KEYS and `upsert_handover(plan, 1, &row, None)` gives handovers the same compare-and-set that decisions and contracts get.
- **Details**: `upsert_handover` with an `id` row updates only the keys present and validates `reason` against its vocabulary and `action` as non-empty. It refuses `done` with a row error that names `plan handover done`, so a `handover:H<n>.done` target would be refused by `stored_form` even without an explicit guard. An explicit guard gives a clearer message. With `task_ids = None`, `blocks` goes unvalidated, but `blocks`, `ready_check` and `note` are not in HANDOVER_KEYS (records.rs:50), so review cannot target them. `source_task` is not checked against the task store here, any more than `plan handover set` checks it; `plan check` (`plan/handover-task-unknown`) catches that.
- **Counter**: Wrong if `record_value(Handover, "reason")` returning `""` for None (records.rs:570) made `expect` comparisons fail against a stored form. `stored_form` round-trips through the same `record_value`, so it should not, but no test covers it yet.
- **Impact on plan / report**: One task. Files: tomlctl/src/plan/records.rs, tomlctl/src/review/apply.rs, plus the records.rs:1038 test case flipped to an accepted edit.

- **Library/API or file**: tomlctl/src/review/tier.rs:97 `compute`, :161 `is_user`, :844 test
- **Source**: file:line read at HEAD 1da5f601; claude/skills/review-lenses/lenses/plan-risk.md:61
- **Evidence-grade**: high
- **Finding**: The tier is a decision, not a cleanup (`needs-plan`). Dropping the clause at :97 lets a handover edit be tiered Cited and applied without asking. Adding Handover to `is_user` makes every handover edit the user's.
- **Details**: Handovers are steps only a person can take, so the `is_user` route matches how decisions and intent-bearing brief sections are already treated. Under it, a lens finding with no `new` becomes a Question, which `review triage --park` refuses (plan-flow.md:214). That changes how the close flow treats today's no-`new` handover findings. Tiers already stamped on stored findings are frozen (`stamp`, tier.rs:119), so only new findings would change.
- **Counter**: Wrong if the flow's brief or a decision already settles who owns handover edits. I did not read the trustworthy-flow-runs brief, which is outside this lens.
- **Impact on plan / report**: The planner should ask the user which ownership applies before writing the task. Files: tomlctl/src/review/tier.rs (code, module doc, test), plus the docs listed under Answer.

Coverage: read in full records.rs:40-140 and :400-770, tier.rs:1-170 and the :830-870 test, apply.rs:360-620, add.rs:560-620, plan/check.rs handover_findings and MilestoneScope, and the plan/target.rs handover arms. I grepped claude/skills/review-* and the tomlctl references for "handover", and ran `tomlctl backlog get B-61a69b9e`. Ruled out: review add's `expect_holds`, which needs no change because it already falls back to exact comparison and would get the validated path for free; and plan/target.rs, which already parses and reads handover targets.
