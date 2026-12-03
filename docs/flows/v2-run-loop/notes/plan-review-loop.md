Verdict: The delta loop has no cap. approve.md:47 repeats until `review_delta` is empty, but every round's triage edits come after that round's own start digest (runs.rs:289, target.rs:457), and approve.md:49/98/148 forbid any waiver but the user's own words. R14's cap fix landed only in triage-and-close.md:142, and the verifier refutes intent at review-verifier.md:30. R6 fits write-and-prove.md §1 Milestones after line 70.

## Answer

**R2: why re-checks never converge.** A plan-family run stamps its `plan_digest` when it starts: `start_digest` is called inside `review run start` (tomlctl/src/review/runs.rs:289, fn at :357). `review_delta` (tomlctl/src/plan/target.rs:457) lists every current record whose hash differs from the newest finished run that digested it. Nothing in `review apply` updates a digest (no `digest` reference in tomlctl/src/review/apply.rs). So any record a run's own triage changes, whether by a mechanical apply, a user-accepted apply (plan-flow.md:199) or a hand fix recorded as `addressed` (plan-flow.md:249-255), postdates that run's digest and becomes the next round's delta. The section-10 re-check covers the first run's edits, because its digest is taken after them (runs.rs:362-377). But re-check findings are "never applied automatically" (plan-flow.md:368-371): the user-tier ones are accepted and the rest are left open and shown under `risks`. In practice they then get fixed by hand, which creates a new delta. approve.md:42-47 turns that into an open loop: re-check by section 10 "From approval", then "Repeat until `review_delta` is empty". The loop converges only on a round that changes nothing.

**R2: why approval forces a typed reason.** The binary needs only a non-blank string: approve.rs:221-229 refuses `--waive-review-delta` when it is blank, and approve.rs:266-280 refuses a non-empty delta without the flag. The prose adds the user-words rule. approve.md:49 says "A waiver is never yours to give". approve.md:98 says the option "needs the user's reason in their own words". approve.md:148 says "pass their reason as the user gave it, never your own words". This is why "use your judgement" cannot let the orchestrator waive. The user's 2026-12-02 decision (one re-check, then waive with a default reason) is therefore a prose change in approve.md: cap the loop at line 47 and make the default reason the option label at lines 49, 98 and 148. No tomlctl change is needed, because the stored `delta_waiver` (schema.rs:372) accepts any text.

**R2: "route fixes through `review apply`" does not by itself stop the delta.** An applied edit also changes its target after the run's digest, so routing hand fixes through apply buys verified edits and compare-and-set, but no convergence. Convergence needs either the loop cap or a tomlctl change. One such change: `review apply` refreshes the applying run's `plan_digest` entry for its target to the hash of the verified `new`, so verified applies stop counting as delta and only unreviewed hand edits stay in it. That is a design choice for the planner, and tests in tomlctl/tests/plan_approve.rs:1548-1672 pin the current semantics.

**R14: summary cap.** `summary` carries `.cap(160)` for every finding kind (tomlctl/src/review/fields.rs:638-640). `--convert` takes the summary from the advisory unless the staged row gives one (triage.rs:1005), and `replacement_row` validates before the lock, so an orchestrator-written summary over 160 characters is refused after the payload is composed (triage.rs:807-816). Yesterday's commit 6d89be2e added "Leave `summary` out … keep every field … within the caps `review schema finding` prints" to the code-family grammar (triage-and-close.md:142). The flow-mode text that owns plan conversions (plan-flow.md:228 and :259) says only "staging a replacement that carries the `new`" and names neither the default nor the caps. The cap half of R14 is therefore half-closed. What is left is a cross-reference in plan-flow.md, or a cap check when the payload is composed, as the audit suggests.

**R14: why verifiers refute a fix the user picked.** A converted replacement is minted `unverified` and verified through the plain one-row Verifier prompt (agent-waves.md:173; plan-flow.md:259). The verifier is refute-first, and step 4 tells it to refute behaviour "documented as deliberate" (review-verifier.md:30; verifying.md:23-28). An advisory with `angle = challenge` exists precisely because the site is documented as deliberate (review-v2-method SKILL.md:34), so converting one gives the verifier a finding it is told to refute. Nothing tells the verifier that the user chose the change. The replacement row carries no back-link (only the advisory gets `converted_to`, triage.rs:874), and the `orchestrator` verdict text "converted from advisory … at triage" (triage.rs:881) is not part of what the verifier's projection reads. For a plan-flow row, the verifier's own flow-mode rule asks "does `new` fix what the row claims, and nothing else?" (review-verifier.md:44), which is the right question for a user pick. The code-family defect path has no such question.

**R6: where CI reading fits.** No harness file reads `.github/workflows/*` today: an `rg` for `github/workflows` and `\bCI\b` over plan-v2-engine, implement-v2-engine, plan-investigator and review-surveyor matched nothing. The natural home is write-and-prove.md §1 **Milestones**, which already lists each kind of gate: gate probes (:68), project-limit gates (:70), external gates (:72) and baseline gates (:74-83). A "CI parity" paragraph after :70 would read the repo's CI definitions, list each run step whose paths the plan touches, and propose each uncovered step as a `--gate` or record a decision for why it is not one. Elaboration needs the same rule for gates it changes (elaborate.md:82). write-and-prove.md is 503 lines, against the 600-line `skill_references_under_line_ceiling` gate (B-f19fe703), which leaves about 97 lines of room.

## Findings

- **Library/API or file**: tomlctl/src/review/runs.rs:289 `start_digest` (called at run start); tomlctl/src/plan/target.rs:457 `review_delta`
- **Source**: file:line reads; tomlctl/tests/plan_approve.rs:1608, :1626 (`only_a_delta_scoped_recheck_clears_a_hand_edit`)
- **Evidence-grade**: high
- **Finding**: The digest is taken at run start and never refreshed by `review apply`, so every edit made in a round's own triage is the next round's delta, including verified applies.
- **Details**: `run.plan_digest = Some(digest)` is set inside `review run start` (runs.rs:289-295). `plan_review_state` (plan/store.rs:318-340) compares the current digest against the finished runs' digests. apply.rs has no digest reference. A one-re-check cap removes the loop. Making verified applies count as reviewed would need apply to update the run's digest entry, which is a tomlctl change.
- **Counter**: A digest refresh at `review run finish` or in `review apply` that this read missed would invalidate it. `rg digest tomlctl/src/review/apply.rs` returned nothing.
- **Impact on plan / report**: R2 needs the approve.md loop cap. "Route fixes through review apply" removes the delta only if the plan also changes the digest semantics (needs-plan if chosen, since the tests in plan_approve.rs pin the current behaviour).

- **Library/API or file**: claude/skills/plan-v2-engine/references/approve.md:47, :49, :98, :148; tomlctl/src/plan/approve.rs:221-229, :266-280
- **Source**: file:line reads
- **Evidence-grade**: high
- **Finding**: The open loop ("Repeat until `review_delta` is empty") and the user's-own-words waiver are prose rules. The binary accepts any non-blank reason, so the user's decision (one re-check, then "Approve, waive" with a default reason) is a prose edit in approve.md alone.
- **Details**: The prose also needs to say the default reason is recorded as `delta_waiver`. plan-flow.md:318-324 ("From approval") and :389 ("starts its Approve step again from step 1") describe the same loop and need the cap too.
- **Counter**: A tomlctl check that requires the waiver to differ from a fixed string, or records who gave it, would make this a code change. None exists in approve.rs:209-320.
- **Impact on plan / report**: Files: approve.md and plan-flow.md (sections 10 and 11).

- **Library/API or file**: claude/skills/review-v2-engine/references/plan-flow.md:228, :259 vs triage-and-close.md:142; tomlctl/src/review/fields.rs:638-640
- **Source**: file:line reads; `git log -S'Leave \`summary\` out'` shows 6d89be2e (2026-12-02)
- **Evidence-grade**: high
- **Finding**: The summary-default and cap guidance landed yesterday for the code family only. The flow-mode convert text does not carry it.
- **Details**: `--convert` takes the summary from the advisory (triage.rs:1005) and validates before writing (triage.rs:807-816), so a summary the orchestrator writes itself over 160 characters is refused. plan-flow.md:240 says "The grammar is the engine's", which arguably carries triage-and-close.md:142 over, but :228 and :259 restate the flow-mode payload without it.
- **Counter**: If the audit's refusal (mat `fb767774`) was not on an orchestrator-written summary, for example a `new` or `fix` over its own cap, the fix belongs elsewhere. The session transcript was not read.
- **Impact on plan / report**: A small prose task on plan-flow.md. An optional pre-compose cap check could be added via `review schema finding`.

- **Library/API or file**: claude/agents/review-verifier.md:30; claude/skills/review-v2-engine/references/agent-waves.md:173; tomlctl/src/review/triage.rs:874-881
- **Source**: file:line reads; review-v2-method SKILL.md:34; verifying.md:23-28
- **Evidence-grade**: medium (mechanism high; the link to the apf `06d051ca`/`9c354ff1` refutations is inferred, since those rationales were not read)
- **Finding**: A converted finding is verified with the ordinary refute-first prompt, whose step 4 refutes documented-deliberate behaviour, and nothing marks the row as the user's pick. A converted `challenge` advisory is therefore built to be refuted.
- **Details**: The replacement has no `converted_from` field, and the orchestrator's verdict "converted from advisory {id} at triage" is not in the verifier's input. A fix needs a marker on the minted row (tomlctl triage.rs and the fields.rs projection) and a verifier branch in review-verifier.md and agent-waves.md's One-row verify that judges whether the fix does what it says, not whether the intent is a defect.
- **Counter**: A verifier projection that already shows the advisory or the orchestrator verdict would invalidate this. MATRIX at fields.rs:1778 shows `converted_to` withheld from the verifier column, and no reverse link exists.
- **Impact on plan / report**: needs-plan: a tomlctl field plus projection, the verifier agent body and agent-waves.md, ordered so the field exists before the prose names it (the self-edit rule at write-and-prove.md:66).

- **Library/API or file**: claude/skills/plan-v2-engine/references/write-and-prove.md:56-83 (Milestones); elaborate.md:82
- **Source**: file:line reads; `rg -i "github/workflows|\bCI\b"` over plan-v2-engine, implement-v2-engine, plan-investigator.md and review-surveyor.md returned no match
- **Evidence-grade**: high
- **Finding**: No step reads CI definitions today. A CI-parity paragraph belongs in Design's Milestones block after the project-limit rule (:70), with a matching line at elaborate.md:82 for gates changed at elaboration.
- **Details**: Prove's gate probes (write-and-prove.md:445-458) could then check that each proposed CI-mirroring gate runs locally. dev-tools itself has no CI workflows (CLAUDE.md), so this only matters in target repos. The reference has about 97 lines left before the 600-line ceiling.
- **Counter**: If the user wants this as a `plan check` class instead of prose, tomlctl would have to parse workflow YAML, and the fit moves to tomlctl/src/plan/.
- **Impact on plan / report**: A prose task on write-and-prove.md and elaborate.md, with no tomlctl change.

Coverage: read in full: approve.md, plan-flow.md, review-verifier.md and verifying.md. Read in part: write-and-prove.md §1 and its gate-related lines, triage-and-close.md:100-159, review-dispositions.md:55-99, agent-waves.md:160-174, the convert path at triage.rs:760-1039, approve.rs:209-289, plan/store.rs:300-360, runs.rs:260-380 and the fields.rs summary cap and MATRIX. Checks run: `git log -S` on the convert-cap and outside-fact prose, `git show 6d89be2e` for the two review references, `rg` for digest in apply.rs, for `.github/workflows`/CI across the harness and for the reference-ceiling backlog item B-f19fe703. Ruled out: a tomlctl change for R2's default waiver (approve.rs accepts any non-blank reason); a references line-ceiling risk for approve.md (203 lines) and plan-flow.md (431). Not read: the audit's session transcripts beyond one grep of apf `06d051ca`, which was not decisive.

```toml sources
read_at = "2c3bef587bdd23fe1941e58da78365d8990341ca"
dirty = []

[[source]]
path = "docs/ideas/v2-usage-audit-2026-12.md"
line = 30
claim = "R2, R6 and R14 as audited, and the 2026-12-02 one-re-check decision at line 14"

[[source]]
path = "claude/skills/plan-v2-engine/references/approve.md"
line = 47
claim = "the delta re-check loop repeats until review_delta is empty; the waiver rules are at lines 49, 98 and 148"

[[source]]
path = "tomlctl/src/plan/approve.rs"
line = 221
claim = "the binary refuses only a blank waiver and a non-empty delta without one (lines 266-280)"

[[source]]
path = "tomlctl/src/review/runs.rs"
line = 289
claim = "plan_digest is stamped at review run start; start_digest is at line 357"

[[source]]
path = "tomlctl/src/plan/target.rs"
line = 457
claim = "review_delta compares current hashes with the newest finished digest"

[[source]]
path = "tomlctl/src/plan/store.rs"
line = 318
claim = "plan_review_state builds the delta from the finished runs' digests"

[[source]]
path = "tomlctl/tests/plan_approve.rs"
line = 1626
claim = "tests pin the current delta semantics"

[[source]]
path = "claude/skills/review-v2-engine/references/plan-flow.md"
line = 368
claim = "re-check findings are never applied automatically; the flow-mode convert text is at 228 and 259"

[[source]]
path = "claude/skills/review-v2-engine/references/triage-and-close.md"
line = 142
claim = "the summary default and cap guidance for convert, added in 6d89be2e"

[[source]]
path = "tomlctl/src/review/fields.rs"
line = 639
claim = "the summary cap is 160 for every finding kind"

[[source]]
path = "tomlctl/src/review/triage.rs"
line = 874
claim = "convert sets converted_to only on the advisory and records the orchestrator verdict at line 881; the summary default is at line 1005"

[[source]]
path = "claude/agents/review-verifier.md"
line = 30
claim = "the verifier refutes documented-deliberate behaviour"

[[source]]
path = "claude/skills/review-v2-engine/references/agent-waves.md"
line = 173
claim = "converted findings go through the plain one-row Verifier prompt"

[[source]]
path = "claude/skills/review-v2-method/SKILL.md"
line = 34
claim = "a challenge advisory is by definition against a documented deliberate choice"

[[source]]
path = "claude/skills/plan-v2-engine/references/write-and-prove.md"
line = 70
claim = "the Milestones gate-kind rules where a CI-parity paragraph fits"

[[source]]
path = "claude/skills/plan-v2-engine/references/elaborate.md"
line = 82
claim = "gates changed at elaboration go through plan milestone update"
```
