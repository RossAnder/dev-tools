Verdict: All five hand-work gaps are still in the current text. (1) The throwaway parsers read the visual-pass index, whose `defects` are uncapped (implement-v2-visual.js:239), and the implement engine has no rule for a truncated result; an `escalations` field alone would not stop them. (2) `/apply-v2` requires ids (apply-v2-engine/SKILL.md:32), and nothing records triage's apply picks, although triage-and-close.md:168 claims `/apply-v2` reads them from the store. (3) Git tracking is asked per plan (open-and-challenge.md:28) and re-raised at every milestone close (report.md:63, finish.md:103). (4) Gate run dirs, transcript paths and the self-edit snapshot live in `<scratch>` (gate.md:42, run-milestone.md:270), and disagreement answers before the last round reach no store (visual.md:159). (5) Both B-d05d1f05 questions are still unprobed, and CLAUDE.md:17 claims more than the probe showed.

## Answer

- **Throwaway parsers.** Two sessions wrote a one-off script to read a Workflow `.output` file, and both read the **visual** index: mat 18e0c5dc (bun -e) and rdk 0a82a535 (`vsum.js`). That index carries every inspector defect's `location` and `detail` uncut, and `visual.md` copies them into fix rows (visual.md:272), so the orchestrator needs them all. Only review-v2 says to read the output file when a result is truncated (review-v2-engine/SKILL.md:167). The implement engine has no such sentence, and no verb reads an output file. Only `review-v2.js` carries `escalations` (review-v2.js:227, capped at 300 characters). `implement-v2-milestone.js:58`, `implement-v2-visual.js:64`, `plan-v2-investigate.js:37`, `plan-v2-prove.js:36` and `plan-v2-review.js:40` do not.
- **What an always-present `escalations` field would take.** Add `escalations: []`, placed last, to each `index`. Give each worker `RETURN_SCHEMA` an optional `escalate`, since the milestone and visual schemas set `additionalProperties: false`. Update the matching agent bodies' return specs (plan-worker-lite/deep, ui-inspector, plan-investigator, plan-cold-reader) and the index shapes stated in run-milestone.md:291, drain.md:27, visual.md:104 and write-and-prove.md:333, plus the harness tests (claude/workflows/tests/*.mjs). The parser fix itself is a size bound: cap `defects[].detail` and `location` in the visual index as review-v2 caps its escalations, or have the engine read the inspector notes it already gets. That fix also needs the "truncated, read the output file" rule in the implement engine.
- **Apply ids.** Arguments: `<finding ids>` or `--all`, exactly one, and with neither the engine stops (apply-v2-engine/SKILL.md:32, carrier bindings in claude/commands/apply-v2.md). Triage step 3 writes nothing and says "`/apply-v2` reads the selection from the store" (triage-and-close.md:168), but there is no such record. The `apply F1,F4` grammar row makes no `review triage` call (triage-and-close.md:136). tomlctl has no field for picks: `apply_pick|picks|triage_picks` matches nothing under `tomlctl/src/review`. Defaulting to the last picks needs three things: a record written at triage (on the run row or the findings), a no-ids branch in the apply argument rules, and its capability.
- **Git tracking.** Each plan's Open runs `git check-ignore` and asks the user (open-and-challenge.md:28-34). Approve checks again (approve.md:124-130). Every milestone close prints `ignored` paths and records one `reconcile` line per ignored store path, "so the user can add an exception or accept" (finish.md:64, finish.md:103, report.md:63 `--include ignored`). No project-level record of the answer exists, so the same question comes back per plan and per milestone.
- **State lost on /clear or a scratch wipe.**
  - Gate run dirs (`cN.log`, `blocks.txt`) are under `<scratch>/gate-<id>-<n>-<k>` (gate.md:33, :42). Only the tail of each non-pass log is copied to `.claude/flows/<slug>/gates/` (gate.md:64). Base-rerun text is `<scratch>/implement-<id>-<n>-gate-base.txt` (gate.md:91).
  - The transcript-dir path that the drain's audit needs is in `<scratch>/implement-<id>-<round>-transcripts.txt` (run-milestone.md:270). Losing it means "not audited" (drain.md:102).
  - A disagreement the user decides before the last round reaches no store, only a later report `gate:` line (visual.md:159-166, :243). Only a last-round acceptance is durable, as `[[visual_accept]]` (visual.md:253-256).
  - The self-edit snapshot is itself in `<scratch>/engine-<id>` (run-milestone.md:256-258).
  - The Workflow `.output` files the parsers read had already been removed when checked here.
- **B-d05d1f05 (open, tier human).** The snapshot rule landed (run-milestone.md:244-260, write-and-prove.md:66). Both questions are unprobed:
  - **SKILL.md liveness.** The docs (Context7, `/websites/code_claude`, 2026-12-03) still say Claude Code "picks up the change within the current session" for SKILL.md edits, with `/reload-skills` as fallback. CLAUDE.md:17 says an edit to a linked agent or SKILL.md "does not reach a session already running (probed 2026-11-20)". run-milestone.md:260 says the probe covered the agent body only, so CLAUDE.md:17 overstates it. The snapshot also misses Workflow-script edits read at the next launch.
  - **A pending AskUserQuestion and a SendMessage.** questions.md:48 still marks it "unverified".

## Findings

- **Library/API or file**: claude/workflows/implement-v2-visual.js:239 `fields = { verdict, defects }`; claude/skills/implement-v2-engine/references/visual.md:104
- **Source**: transcripts mat 18e0c5dc l.890 (`bun -e … readFileSync(…tasks/w586mutdu.output).result … r.states`), rdk 0a82a535 l.963 (`vsum.js … .result … r.states … defects`); review-v2-engine/SKILL.md:167 (the only truncation rule)
- **Evidence-grade**: high (the code and the commands); medium that truncation was the trigger, since the output files are gone
- **Finding**: The visual index passes inspector defects through uncut and the implement engine has no truncated-result rule, so the orchestrator scripts a parser. Cap the defect text, or point the engine at the notes and add the output-file rule. An `escalations` field alone does not fix this.
- **Details**: `DEFECT_SCHEMA` has no length bound (visual.js:27-35), and `entry` copies `s.defects` whole. The milestone index (`deviations`, `handover`) is the second candidate. review-v2.js's `ESCALATION_CHARS` and its "last key" placement are the precedent.
- **Counter**: The finding fails if `Workflow` results are never truncated at 8,000 characters for this caller, or if the two scripts were written for reshaping rather than size. A transcript showing the truncation notice beside either script settles it.
- **Impact on plan / report**: one task over implement-v2-visual.js, visual.test.mjs, visual.md, plus the `escalations` addition across the five scripts if the plan still wants it.

- **Library/API or file**: claude/skills/review-v2-engine/references/triage-and-close.md:168; claude/skills/apply-v2-engine/SKILL.md:32
- **Source**: both lines read at HEAD; Grep `apply_pick|picks|apply_selection|triage_picks` over tomlctl/src found no review hit
- **Evidence-grade**: high
- **Finding**: No store records the apply picks, and triage-and-close.md:168 says `/apply-v2` reads them from the store. A no-ids default needs a triage-time record verb or field, an apply no-ids branch, and the carrier binding. needs-plan
- **Details**: The grammar row `apply F1,F4` makes no `review triage` call (:136). The carrier binding table lists `<finding ids>` and `--all` only (claude/commands/apply-v2.md). `review schedule` takes `ids` or `--all` (tomlctl/src/review/schedule.rs:46-48).
- **Counter**: The finding fails if a run row or digest already stores the named picks; `tomlctl review run show` on a triaged run would show it.
- **Impact on plan / report**: tomlctl review (runs.rs or triage.rs, plus capability), triage-and-close.md steps 3-4, apply-v2-engine Arguments, carrier.

- **Library/API or file**: claude/skills/plan-v2-engine/references/open-and-challenge.md:28; claude/skills/implement-v2-engine/references/report.md:63; finish.md:64, :103
- **Source**: lines read at HEAD
- **Evidence-grade**: high
- **Finding**: The tracking question is asked per plan, and every milestone close re-reports the same ignored store paths as `reconcile` lines. Record the project's answer once and suppress both when it is on record.
- **Details**: The Open check asks through AskUserQuestion and edits the ignore file on the user's answer. `plan run report --include ignored` builds one reconcile line per ignored path at each close, for both the work and the flow commit. approve.md:124-130 re-checks.
- **Counter**: The finding fails if a project-level setting already silences the reconcile lines; none is named in report.md or the plan-run reference.
- **Impact on plan / report**: needs a home for a per-project answer (a tomlctl project setting or registry key) and edits to open-and-challenge.md, approve.md, report.md and the `--include ignored` builder.

- **Library/API or file**: claude/skills/implement-v2-engine/references/gate.md:42, :64; run-milestone.md:270; visual.md:159-166
- **Source**: lines read at HEAD
- **Evidence-grade**: high
- **Finding**: Gate run dirs, base-rerun text, transcript paths and the self-edit snapshot sit in the session scratchpad. Pre-last-round disagreement answers are durable only in the final report. Move the run dir to a durable git-ignored run dir (as review uses `.review-v2-runs/`) and record each disagreement answer when it is given.
- **Details**: Only failed logs' tails reach `.claude/flows/<slug>/gates/`. `[[visual_accept]]` holds last-round acceptances only. A lost transcript file makes the drain report "not audited" (drain.md:102).
- **Counter**: The finding fails if the scratchpad survives `/clear` within the same Claude session. It is keyed by session id, so it settles by `/clear` then checking `<scratch>` in the next turn.
- **Impact on plan / report**: gate.md, run-milestone.md, drain.md, visual.md, and a `plan run visual` disagreement record or reuse of `[[visual_accept]]`.

- **Library/API or file**: CLAUDE.md:17; claude/skills/implement-v2-engine/references/run-milestone.md:260; questions.md:48
- **Source**: Context7 `/websites/code_claude` query "Edit a skill during a session" (2026-12-03): "Claude Code watches skill directories … picks up the change within the current session". `claude_code.tool.blocked_on_user` span docs: "a message needing immediate delivery interrupted the turn while the permission prompt … was pending"
- **Evidence-grade**: medium (docs versus an unrecorded probe; nothing observed for SendMessage)
- **Finding**: Both B-d05d1f05 questions are open, and CLAUDE.md:17 asserts a SKILL.md probe that run-milestone.md:260 says covered only agent bodies. Probe both, then correct the prose.
- **Details**: Probe 1, SKILL.md liveness. Make a throwaway skill reached through a junction, as the real ones are (`scripts/link-v2-review.ps1` form), with a marker in its body. Invoke it, edit the marker, invoke it again in the same session, then `/reload-skills` and invoke once more. Repeat with a non-linked directory as a control. The skill body already in the orchestrator's context only changes on re-invocation, so the snapshot question is only "does a re-invoked engine read new text". Probe 2, AskUserQuestion and SendMessage. Launch a background agent, and a Workflow-dispatched one as workers are, that sleeps 30 s then SendMessages the main session. Open an AskUserQuestion at once and answer after 90 s. Record whether the message arrives queued after the tool result, cancels the picker (the docs' `cancelled`/`user_abort` path suggests a priority message can), or is lost. An OTel `tool.blocked_on_user` span, or a mod's `$.session.send` `isDelivered`, gives a second observation.
- **Counter**: The finding fails if a dated probe record for SKILL.md exists somewhere; docs/ideas/plan-v2-probes.md and the v2-usage-audit-gaps notes hold none.
- **Impact on plan / report**: one attended human handover running two probes, then edits to CLAUDE.md:17, run-milestone.md:260, write-and-prove.md:66 and questions.md:48. The snapshot may also need to extend to SKILL.md and Workflow scripts.

Coverage: read in full docs/ideas/v2-usage-audit-2026-12.md, the v2-run-loop brief, claude/commands/apply-v2.md, triage-and-close.md:100-201, the B-d05d1f05 row and the v2-usage-audit-gaps self-edit note. Read the return and index code of all six claude/workflows/*.js. Read the relevant spans of run-milestone.md, drain.md, gate.md, visual.md, finish.md, report.md, questions.md, open-and-challenge.md, approve.md and apply-v2-engine/SKILL.md. Grepped transcripts under ~/.claude/projects for `JSON.parse`/`json.load` and `tasks/*.output` reads. Ruled out: the plan-v2 investigate and prove indexes as parser triggers (no script hits, and their entries are small); review-v2.js, which already carries `escalations`; the `review schedule --constraint` half of the audit line, which `review_schedule_constraint` in the apply pre-flight shows already shipped. No probe was run, because both need an attended session.
Searched: Context7 `/websites/code_claude`, two queries, 2026-12-03: skill live reload, and message delivery while a question or prompt is pending. The newest source is the current docs. Dead end: the Workflow `.output` files the parsers read have been removed from Temp.

```toml sources
read_at = "2c3bef587bdd23fe1941e58da78365d8990341ca"
dirty = []

[[source]]
path = "claude/workflows/implement-v2-visual.js"
line = 239
claim = "visual index passes inspector defects through uncapped"

[[source]]
path = "claude/workflows/review-v2.js"
line = 227
claim = "only review-v2 index carries escalations, capped and last"

[[source]]
path = "claude/workflows/implement-v2-milestone.js"
line = 58
claim = "milestone index has no escalations; worker schema forbids extra keys"

[[source]]
path = "claude/skills/review-v2-engine/SKILL.md"
line = 167
claim = "only engine text telling the orchestrator to read the output file on truncation"

[[source]]
path = "claude/skills/implement-v2-engine/references/visual.md"
line = 104
claim = "visual index shape; defects copied into fix rows at :272"

[[source]]
path = "claude/skills/apply-v2-engine/SKILL.md"
line = 32
claim = "apply requires ids or --all and stops with neither"

[[source]]
path = "claude/skills/review-v2-engine/references/triage-and-close.md"
line = 168
claim = "triage writes nothing for apply picks yet says /apply-v2 reads them from the store"

[[source]]
path = "claude/skills/plan-v2-engine/references/open-and-challenge.md"
line = 28
claim = "per-plan git check-ignore check and question"

[[source]]
path = "claude/skills/implement-v2-engine/references/report.md"
line = 63
claim = "every close records a reconcile line per ignored path"

[[source]]
path = "claude/skills/implement-v2-engine/references/finish.md"
line = 103
claim = "flow commit lists ignored store paths for the user to except or accept"

[[source]]
path = "claude/skills/implement-v2-engine/references/gate.md"
line = 42
claim = "gate run dir with logs and blocks lives in the scratchpad; only failed tails copied (:64)"

[[source]]
path = "claude/skills/implement-v2-engine/references/run-milestone.md"
line = 270
claim = "transcript dir path kept only in a scratch file"

[[source]]
path = "claude/skills/implement-v2-engine/references/run-milestone.md"
line = 260
claim = "snapshot covers references only; probe covered a linked agent body"

[[source]]
path = "claude/skills/implement-v2-engine/references/visual.md"
line = 159
claim = "pre-last-round disagreement answers recorded only via report line"

[[source]]
path = "CLAUDE.md"
line = 17
claim = "claims SKILL.md edits do not reach a running session, probed 2026-11-20"

[[source]]
path = "claude/skills/implement-v2-engine/references/questions.md"
line = 48
claim = "AskUserQuestion vs SendMessage marked unverified"

[[source]]
path = "docs/ideas/v2-usage-audit-2026-12.md"
line = 51
claim = "audit section 2 hand-work items"

[[source]]
path = "docs/flows/v2-usage-audit-gaps/notes/visual-and-self-edit.md"
line = 121
claim = "prior evidence and probe design for B-d05d1f05"

[[source]]
url = "https://code.claude.com/docs/en/skills"
claim = "via Context7 2026-12-03: SKILL.md edits are picked up within the current session; /reload-skills fallback"

[[source]]
url = "https://code.claude.com/docs/en/monitoring-usage"
claim = "via Context7 2026-12-03: a message needing immediate delivery can cancel a pending prompt (blocked_on_user cancelled/user_abort)"
```
