Verdict: No shared question or report rule exists; 38 AskUserQuestion sites and 9 report surfaces across the four engines each carry a local variant. Section 3's rule changes 7 free-text sites, 9 choice-plus-reason sites and every report, while questions.md splits rather than drops (implement-v2-engine/references/questions.md:39-52 generic, :9-35/:54-118 relay-only)

```toml sources
read_at = "2c3bef587bdd23fe1941e58da78365d8990341ca"
dirty = []

[[source]]
path = "docs/ideas/v2-usage-audit-2026-12.md"
line = 59
claim = "Section 3: the observed failures and the proposed rule this note maps onto each site"

[[source]]
path = "claude/skills/implement-v2-engine/references/questions.md"
line = 39
claim = "The only written picker rule: one question per record, header, byte-exact labels, at most four per call, no timeout, never answer yourself"

[[source]]
path = "claude/skills/implement-v2-engine/references/questions.md"
line = 31
claim = "Relay refuses text questions and more than four options; they go to needs_human"

[[source]]
path = "claude/skills/implement-v2-engine/references/report.md"
line = 16
claim = "The needs_human report skeleton: opens needs_human, task numbers, internal sections, informational lines mixed in"

[[source]]
path = "claude/skills/implement-v2-engine/references/report.md"
line = 96
claim = "needs_person=false marks informational lines in the stored report; the printed shape is separate from the record"

[[source]]
path = "claude/skills/plan-v2-engine/references/approve.md"
line = 81
claim = "Gate screen: raw arrays and field names in key order, then the v1-carrier block"

[[source]]
path = "claude/skills/plan-v2-engine/references/approve.md"
line = 98
claim = "Approve question: approve or say what to change; waiving the delta needs the user's reason in their own words"

[[source]]
path = "claude/skills/plan-v2-engine/references/approve.md"
line = 148
claim = "Delta waiver reason must be the user's words, never yours"

[[source]]
path = "claude/skills/plan-v2-engine/references/approve.md"
line = 203
claim = "v1-carrier warning printed a second time at step 8"

[[source]]
path = "claude/skills/apply-v2-engine/SKILL.md"
line = 216
claim = "Apply close prints review stats --apply as the summary, plus a third v1-carrier print"

[[source]]
path = "claude/skills/apply-v2-engine/SKILL.md"
line = 109
claim = "Apply's one question (unfinished plan work): three options with a safe stop; already conforms"

[[source]]
path = "claude/skills/review-v2-engine/references/triage-and-close.md"
line = 69
claim = "Triage presentation opens with the counts line; id-keyed groups; grammar shown"

[[source]]
path = "claude/skills/review-v2-engine/references/triage-and-close.md"
line = 90
claim = "Decision findings: more than four options are named in the question and the answer taken as text"

[[source]]
path = "claude/skills/review-v2-engine/references/triage-and-close.md"
line = 118
claim = "Triage grammar requires a typed reason for dismiss, defer, reopen, park"

[[source]]
path = "claude/skills/review-v2-engine/references/triage-and-close.md"
line = 201
claim = "Review close summary: run id, report path, counts line first"

[[source]]
path = "claude/skills/review-v2-engine/references/compose.md"
line = 87
claim = "Over-ceiling ask stages the user's answer quoted as the reason file"

[[source]]
path = "claude/skills/review-v2-engine/references/compose.md"
line = 105
claim = "Deep map confirm: launch as composed or adjust (free text)"

[[source]]
path = "claude/skills/review-v2-engine/references/plan-flow.md"
line = 194
claim = "User tier Accept/Veto; veto reason defaults to a fixed text when none given"

[[source]]
path = "claude/skills/review-v2-engine/references/plan-flow.md"
line = 213
claim = "Question tier Revise/Keep; Revise needs the user's revision text"

[[source]]
path = "claude/skills/review-v2-engine/references/plan-flow.md"
line = 391
claim = "Plan-family close summary list, tier and count oriented"

[[source]]
path = "claude/skills/implement-v2-engine/references/gate.md"
line = 110
claim = "Base failure question: fix, backlog, waive; waive takes the user's reason as why"

[[source]]
path = "claude/skills/implement-v2-engine/references/gate.md"
line = 170
claim = "Past-last-round question: accept and commit, one more round, leave uncommitted; why is the user's words"

[[source]]
path = "claude/skills/implement-v2-engine/references/visual.md"
line = 269
claim = "Working pattern: why is the user's words, or the picked option's label when they gave none"

[[source]]
path = "claude/skills/implement-v2-engine/references/apply-rows.md"
line = 207
claim = "Settle proposals: accept, defer, refute; a refute records a citation"

[[source]]
path = "claude/skills/implement-v2-engine/references/finish.md"
line = 127
claim = "Parked re-ask options include 'unblock it another way' (free text)"

[[source]]
path = "claude/skills/plan-v2-engine/references/open-and-challenge.md"
line = 36
claim = "Interview in AskUserQuestion rounds of up to four"

[[source]]
path = "claude/skills/plan-v2-engine/references/open-and-challenge.md"
line = 40
claim = "First read-back asked through AskUserQuestion, corrections folded"

[[source]]
path = "claude/skills/plan-v2-engine/references/open-and-challenge.md"
line = 187
claim = "Surface budget: eight questions in batches of four, follow-ups outside the budget"

[[source]]
path = "claude/skills/plan-v2-engine/references/open-and-challenge.md"
line = 222
claim = "Surface items: one question per item, default first; answer table"

[[source]]
path = "claude/skills/plan-v2-engine/references/write-and-prove.md"
line = 11
claim = "Directions: choose one or steer"

[[source]]
path = "claude/skills/plan-v2-engine/references/write-and-prove.md"
line = 15
claim = "Second read-back through AskUserQuestion"

[[source]]
path = "claude/skills/plan-v2-engine/references/ui-layout.md"
line = 39
claim = "Layout question already uses preview, recommended first with one line of why"

[[source]]
path = "claude/skills/plan-v2-engine/references/elaborate.md"
line = 61
claim = "Stale-decision ask: a no records the user's reason (second ask)"

[[source]]
path = "claude/skills/plan-v2-engine/SKILL.md"
line = 101
claim = "Draft list offered via AskUserQuestion with 'start a new plan' last"

[[source]]
path = "claude/commands/review-plan-v2.md"
line = 143
claim = "Carrier-level merge offer asks two questions in one call; outside the four engines"

[[source]]
path = "scripts/link-v2-review.ps1"
line = 41
claim = "Link list of v2 skills; a new shared skill needs an entry here and in link-v2-review.sh"

[[source]]
path = "tomlctl/src/cli/dispatch/tests/skills.rs"
line = 1509
claim = "carrier_invokes_required_skills: the expected carrier-to-skill table a new required skill would join"

[[source]]
url = "https://code.claude.com/docs/en/agent-sdk/python"
claim = "AskUserQuestion: 1-4 questions, 2-4 options, header max 12 chars, label 1-5 words, preview, annotations.notes, response (freeform reply replaces answers), afkTimeoutMs (fetched via Context7 2026-12-03)"
```

## Answer

Nothing outside `questions.md` states how to ask, and nothing states how to report. A sweep of the four engines and their references found 38 `AskUserQuestion` sites. Three of the four carriers only require the tool to exist, and the fourth, `review-plan-v2.md:143`, also asks its own question. Section 3's rule changes three groups of sites:

- 7 sites force free text into an option.
- 9 sites take a choice and then need a reason.
- Every report surface, because none opens with the outcome.

About 20 sites already conform, so the rule only has to say so.

`questions.md` cannot be deleted. Its lines 39-52 (the picker shape, four per call, no default, never answer for the user, a declined question stays open, rule REQUESTs before opening the picker) are the generic rule and move to the shared skill. The QUESTION message, the `inputs` verbs, the decision binding and the drain handling (:9-35, :54-118) are relay-specific and stay as a slim reference.

The relay conflicts with section 3 in three places, so the shared skill needs an explicit relay exception:
- **Exact labels.** `--pick` needs a byte-exact label (:43), so a "(recommended)" marker cannot go in the label.
- **No room for a leave-it option.** A worker record can already hold four options (:31), which is the platform cap.
- **Text questions.** These are refused today (:33). Under the rule they become a chat question.

### Site inventory and what the rule changes

Free text forced into options. Each of these becomes either a chat question that ends the turn, or options plus "or pick Other and tell me":
- `open-and-challenge.md:36` interview. This is open-ended, so it goes to chat. Ask in a picker only the sub-questions that have known alternatives.
- `open-and-challenge.md:40` and `write-and-prove.md:15` read-backs. Make one question, "Matches" / "Not quite: pick Other and say what". Wording-only confirmations go into one batch.
- `approve.md:98`. Options are "Approve", "Re-check the delta", "Review now" and a safe "Not yet". When a delta is open, "Approve" becomes "Approve, waive delta", whose label is the waiver reason. A change request comes through Other.
- `plan-v2-engine/SKILL.md:101`. "Start a new plan" becomes a chat prompt for the new work, or Other. The draft list stays in the picker.
- `finish.md:127`. Drop "unblock it another way" as an option. Other carries it.
- `compose.md:105`. The options are "Launch as composed" and "Leave it" (stop). "Adjust" moves to Other.
- `triage-and-close.md:90`. With more than four `blocked_options`, ask in chat, not a picker with text.
- Same pattern at `write-and-prove.md:11` ("choose one or steer") and `plan-flow.md:213` (Revise needs the revision): steer and revise move to Other.

Choice plus required reason. The picked label becomes the default reason and a note overrides it:
- `approve.md:98`, `approve.md:148` and `approve.md:154`. The waiver is "the user's words, never yours", and a blank waiver is refused. The label text counts as the user's words.
- `gate.md:110-117`, base waive: `why` is "the user's reason".
- `gate.md:170-174`, accept-and-commit and extra-round: `why` is the user's words.
- `elaborate.md:61`. On a "no", the stale decision records the user's reason.
- `compose.md:87`. The over-ceiling answer is staged quoted as the reason file.
- `apply-rows.md:207/212`. A user refute needs `--citation`, which is a real fact and not a reason, so the option description must show the proposal's own citation for the label to carry.
- `plan-flow.md:203` veto. It already defaults to `vetoed at the plan review`; align it to the label.
- `triage-and-close.md:118-132` grammar. `dismiss`, `defer`, `reopen` and `park` each need a typed `— <reason>`. Under the rule, the triage asks become picker questions whose label is the staged reason. The grammar stays only as the orchestrator's mapping to verbs and stops being shown to the user, which would remove item 8 from `:78`.

Already conforming. These cite the shared rule and drop their local prose:
- `visual.md:243-269`, the source of the label-as-reason pattern.
- `ui-layout.md:15` and `ui-layout.md:39` (preview, recommended first).
- `open-and-challenge.md:34`, `open-and-challenge.md:42` and `open-and-challenge.md:222`.
- `apply-v2-engine/SKILL.md:109`.
- `run-milestone.md:23`.
- The open-run asks: `implement-v2-engine/SKILL.md:106`, `elaborate.md:24`, `elaborate.md:290`, `plan-v2-engine/SKILL.md:108` and `open-and-challenge.md:266`.
- `gate.md:146`, `approve.md:116`, `approve.md:161-162`, `approve.md:169`, `write-and-prove.md:131` and `write-and-prove.md:478`.
- `elaborate.md:59` and `elaborate.md:251`.
- `plan-flow.md:194` and `plan-flow.md:410`, and `plan-v2-engine/SKILL.md:40`.

Some of these still need `preview` added. Section 3 asks for it wherever options differ in content: the directions at `write-and-prove.md:11`, the target's current versus proposed value at `plan-flow.md:194` and `plan-flow.md:213`, the proposal's fix at `apply-rows.md:207`, the map at `compose.md:105`, and the failing lines at `write-and-prove.md:478`.

### Reports and what changes

Each of these gets the fixed opener and skeleton:
- **`report.md:16-55`.** Opens `needs_human —`, lists tasks by number, mixes sections. The fix is to print in the order built / needs you / decided for you / next. Lines marked `needs_person = false` (`report.md:96`) go last under "for the record". The stored record and its kinds are unchanged.
- **`approve.md:81-96` gate screen.** Raw arrays and field names. The v1 block is printed at `approve.md:94` and `approve.md:203`, and again by apply at `apply-v2-engine/SKILL.md:225`.
- **`triage-and-close.md:69-78` triage presentation and `:201-203` close.** Both open with counts.
- **`plan-flow.md:391-404` plan close.**
- **`apply-v2-engine/SKILL.md:216-221` close.** Prints `review stats` instead of what was fixed.
- **Smaller statements.** `apply-v2-engine/SKILL.md:111` and `:188`, `compose.md:101`, and `approve.md:173`.

No test pins any of this printed text. A search of `tomlctl/src/cli/dispatch/tests` for `needs_human —`, `Bare v1`, `report.md` and `approve.md` found nothing. So the skeleton can change in prose alone.

### What the shared skill must state

For each engine to drop its local variant, the shared skill must cover:

1. **When to use the picker versus chat.** Use the picker for known alternatives: 2-4 options, recommended first with "(recommended)" in its description, plus a safe leave-it option. Open-ended questions go to chat and end the turn. No option may need typing to be usable; say "or pick Other and tell me". One open question per call. At most four questions per call. Calls go back to back, never spread across a step.
2. **Reasons.** The label is the default reason, and the selection's `notes` annotation overrides it. Write that text wherever a verb or payload needs a reason (`why`, `--waive-review-delta`, the reason files). This rule supersedes `approve.md:148`'s "never your own words".
3. **`preview`.** Use it whenever options differ in content.
4. **Batching.** Wording-only confirmations go in one question. Record-before-ask stays engine-local.
5. **Never answer for the user.** A dismissed question stays open.
6. **The empty or headless answer.** It records nothing and the close says it is pending. This rule is repeated today at `compose.md:107`, `triage-and-close.md:112` and `plan-flow.md:209`.
7. **Pending REQUESTs.** Rule them before opening a picker, from `questions.md:48`.
8. **Relay exception.** Labels are verbatim worker options with no added leave-it option, the recommendation goes in the description, and Other's text goes to `--text`.
9. **Platform limits.** Header at most 12 characters; label 1-5 words, so a longer default reason goes in the description.
10. **The report opener and per-kind skeleton.** Ids only as trailing references. No store field, verb or tier names in prose. Informational lines last under "for the record". One warning block printed once per invocation.

Deploying the skill also needs:
- An entry in both link scripts (`link-v2-review.ps1:41`, `link-v2-review.sh:48`).
- A row in `carrier_invokes_required_skills` (`skills.rs:1509`) if carriers must invoke it.
- Each engine loading it at the top. A cross-reference alone does not load it.

## Findings

- **Library/API or file**: `claude/skills/implement-v2-engine/references/questions.md:39` (section "2. Ask the user")
- **Source**: file:line read; `rg AskUserQuestion` over `claude/skills/{plan,implement,review,apply}-v2-engine` and `claude/skills` at large
- **Evidence-grade**: high
- **Finding**: The only written picker rule is local to the worker relay. A shared skill can absorb :39-52, while :9-35 and :54-118 stay as a relay reference. `needs-plan` (new skill plus edits across 4 engines plus deploy).
- **Details**: The generic content is one question per record, `multiSelect`, at most 4 per call, no timeout or default, never answer yourself, a decline stays open, and REQUESTs ruled before the picker. The relay-specific content is the QUESTION first-line parse, the `inputs list/answer` verbs, the `plan decide` binding and the drain handling of parked rows. No other skill under `claude/skills` defines a question rule. `flow-contract-user-inputs` owns the record store, not the picker.
- **Counter**: The finding fails if any engine reference already links to another skill for the question shape. The only cross-references to `questions.md` come from implement-engine files (`SKILL.md:78`, `finish.md:125`, `drain.md:33`).
- **Instances**: `questions.md` (relay); every other site lists its own shape inline. Sweep: `AskUserQuestion`. Complete for the four engines.
- **Impact on plan / report**: Plan a new skill plus a slimmed `questions.md` that cites it, not a deletion.

- **Library/API or file**: `claude/skills/implement-v2-engine/references/questions.md:43` and `:31-33`
- **Source**: file read; Context7 `/websites/code_claude` AskUserQuestion schema (2-4 options, label 1-5 words)
- **Evidence-grade**: high
- **Finding**: Section 3's "recommended first" and "safe leave-it option" conflict with the relay in two ways. `--pick` needs a byte-exact label, and a worker record can already use all four options. The shared skill needs a relay exception.
- **Details**: `inputs answer --pick` accepts only an exact option, so the label cannot carry "(recommended)" and needs no leave-it option, since dismissing already leaves the question open (:52). A `text` question or one with more than four options is refused to `needs_human` (:33). Under the rule it should be asked in chat and relayed with `--text`.
- **Counter**: The conflict disappears if `inputs answer --pick` matched case-insensitively or by prefix. I did not read `tomlctl/src` for that; the reference states exact-only.
- **Impact on plan / report**: The shared skill carries a relay clause. `questions.md:33` changes from "do not ask" to "ask in chat".

- **Library/API or file**: `claude/skills/plan-v2-engine/references/approve.md:148` (step 5 delta waiver)
- **Source**: file read; `visual.md:269` for the working pattern
- **Evidence-grade**: high
- **Finding**: The label-as-reason rule must explicitly override the "never your own words" clauses. Otherwise engines keep a second ask at the 9 choice-plus-reason sites.
- **Details**: `approve.md:98` requires "the user's reason in their own words". `approve.md:148` says "never your own words", and `:154` refuses a blank reason. `gate.md:117` and `gate.md:170` require `why` to be the user's words. `elaborate.md:61` records the reason on a no, and `compose.md:87` stages the answer quoted. `apply-rows.md:212`'s refute needs a citation, which is a fact, so the option description must carry the proposal's own citation. Only `visual.md:269` and `plan-flow.md:203` already default.
- **Counter**: If a tomlctl verb rejected a `why` equal to an option label, the rule would fail on that site. Such a check is unlikely and was not verified in `tomlctl/src/plan/`.
- **Instances**: `approve.md:98`, `approve.md:148`; `gate.md:110-117`; `gate.md:170-174`; `elaborate.md:61`; `compose.md:87`; `apply-rows.md:207`; `plan-flow.md:203` and `plan-flow.md:213`; `triage-and-close.md:118-132` (grammar reasons). Sweep: `user's (reason|words|own words)|reason file|--citation`. Complete for the four engines.
- **Impact on plan / report**: One shared sentence plus an edit at each listed site.

- **Library/API or file**: Claude Code AskUserQuestion (Agent SDK docs, current as fetched)
- **Source**: Context7 `/websites/code_claude`, query "AskUserQuestion tool input schema", fetched 2026-12-03, from https://code.claude.com/docs/en/agent-sdk/python
- **Evidence-grade**: high
- **Finding**: The platform supports section 3's rule: `annotations.notes` carries a note on a pick, and `preview` is per option. It also explains the observed failures: `response`, a freeform reply typed in place of answers, replaces the whole answer list, and `afkTimeoutMs` marks a dialog that auto-resolved on inactivity.
- **Details**: The limits are 1-4 questions, 2-4 options, header at most 12 characters and label 1-5 words. "Typed text landing on the wrong question" (rdk `cac63e23`) fits `response` replacing per-question answers in a multi-question call, which is why the rule asks for one open question per call. `afkTimeoutMs` contradicts `questions.md:50`'s "nothing times out while the picker is open", so the shared skill should treat an auto-resolved answer like an empty one.
- **Counter**: These are Agent SDK docs. The interactive CLI's picker might not auto-resolve, or might not expose `notes`. Settle it by inspecting a session's AskUserQuestion tool result for `annotations` and `afkTimeoutMs`.
- **Impact on plan / report**: The shared skill states the limits, treats `notes` as the override and handles auto-resolve. Labels of 1-5 words mean a long default reason goes in the description.

- **Library/API or file**: `claude/skills/implement-v2-engine/references/report.md:16-55`; `plan-v2-engine/references/approve.md:81-96` and `approve.md:203`; `review-v2-engine/references/triage-and-close.md:69-78` and `triage-and-close.md:201`; `review-v2-engine/references/plan-flow.md:391`; `apply-v2-engine/SKILL.md:216-225`
- **Source**: files read; `rg "needs_human —|Bare v1|report\.md|approve\.md" tomlctl/src/cli/dispatch/tests` returned nothing
- **Evidence-grade**: high
- **Finding**: Every report surface opens with internals. They are the needs_human header, raw gate arrays, the counts line and `review stats`. None leads with what happened and what the user must do. Because no test pins the text, the skeleton can change in prose alone.
- **Details**: The print order is the only issue. `plan run report` stores kinds and `needs_person` separately (`report.md:80-96`), so "for the record" maps onto `needs_person = false` with no verb change. The v1-carrier block prints at `approve.md:94` and `approve.md:203`, and in apply at `apply-v2-engine/SKILL.md:225`. The shared rule should say once per invocation. The apply close at `apply-v2-engine/SKILL.md:216` prints `review stats --apply` in place of the fixed findings.
- **Counter**: The finding fails if glimpse or a Workflow parsed the printed `needs_human —` line. `rg needs_human glimpse/src claude/workflows` found nothing.
- **Impact on plan / report**: A per-kind skeleton in the shared skill. Each engine's report section becomes a mapping from its data to the skeleton's four parts.

- **Library/API or file**: `scripts/link-v2-review.ps1:41`; `scripts/link-v2-review.sh:48`; `tomlctl/src/cli/dispatch/tests/skills.rs:1509`
- **Source**: file read
- **Evidence-grade**: high
- **Finding**: A new shared skill does not deploy unless it is added to both link lists. It is gated only if added to `carrier_invokes_required_skills`.
- **Details**: The link scripts enumerate each v2 skill by name, from `review-v2-engine` through `ui-capture`. The carrier test maps `plan-v2.md`, `implement-v2.md`, `apply-v2.md` and the review carriers to the skills they must invoke. Engines loading the skill from their own `SKILL.md` would not be covered by that test.
- **Counter**: The finding fails if the link scripts globbed `skills/*`. They list names explicitly.
- **Impact on plan / report**: The plan's file set includes both link scripts and, if carriers invoke the skill, `skills.rs`.

Outside this lens, one line: `report.md:104` already says a re-record replaces, which bears on section 2's "`plan run report` appends" item.

Coverage: read in full `questions.md`, `report.md` and the audit doc. Read at the cited ranges `approve.md` (40-203), `triage-and-close.md` (55-203), `gate.md` (100-176), `finish.md` (95-144), `apply-rows.md` (198-222), `visual.md` (160-170, 228-284), `run-milestone.md` (15-30), `apply-v2-engine/SKILL.md` (10-20, 100-248), `implement-v2-engine/SKILL.md` (100-127), `plan-v2-engine/SKILL.md` (14-111), `open-and-challenge.md` (30-44, 180-270), `write-and-prove.md` (9-17, 129-140, 474-482), `ui-layout.md` (12-45), `elaborate.md` (22-26, 57-62, 246-292), `compose.md` (84-108), `plan-flow.md` (188-240, 390-431), `review-plan-v2.md` (138-160). Checks run: `rg` over the four engines for AskUserQuestion, reasons and offers; dispatch tests for pinned text; the link scripts; glimpse and the Workflows for `needs_human`. Ruled out: drain.md and requests.md (no user ask; requests are ruled by the orchestrator); `review-plan-v2.md:143` (a carrier, outside the four engines, though its two-question merge offer follows the same rule); the volume item "14-27 questions per plan" (the budget at `open-and-challenge.md:187` is a separate policy question).
Searched: Context7 resolve-library-id "Claude Code" gave `/websites/code_claude`. query-docs "AskUserQuestion tool input schema: questions, header, options, multiSelect, preview, Other free text answer" was fetched 2026-12-03 and is undated in its result. No dead ends.
