Verdict: Most of the 120-140K is an always-read core: run-milestone, drain, gate, finish and report come to about 114K in every implement session, and the six step references to about 142K in every plan session. Gating the reads that have no trigger (requests.md at claude/skills/implement-v2-engine/references/drain.md:206, the review SKILL body at claude/skills/plan-v2-engine/SKILL.md:62) and splitting out the conditional sections of the core cuts about 30-40K per session without dropping a rule. Reference reads are only 8-25% of the context at compaction, though, so this alone will not stop compaction.

```toml sources
read_at = "cad29023c8a9b96f822aac007d7d1fd84a8fbf44"
dirty = [".claude/backlog.toml", "docs/flows/v2-soak-fixes/brief.md"]

[[source]]
path = ".claude/backlog.toml"
claim = "B-78f86e57: one plan session read 142K characters of references and an implement session read 116K; the fix idea is to split by step or read by section"

[[source]]
path = "claude/skills/implement-v2-engine/SKILL.md"
line = 52
claim = "The step table names each reference per step, with skip conditions on replan, gate-fix, reentry, apply-rows and visual, and none on requests.md, finish.md or report.md"

[[source]]
path = "claude/skills/implement-v2-engine/references/drain.md"
line = 206
claim = "Step 5a runs requests.md's Granted-requests section on every drain and has no condition for a run that left no request"

[[source]]
path = "claude/skills/implement-v2-engine/references/drain.md"
line = 214
claim = "The replan has a working read gate ('read it only when a row is not done...'), which is the model for the other gates"

[[source]]
path = "claude/skills/implement-v2-engine/references/drain.md"
line = 228
claim = "Steps 7-11 survive as stubs that only point at gate.md and finish.md, left over from an earlier split"

[[source]]
path = "claude/skills/implement-v2-engine/references/requests.md"
line = 89
claim = "The drain section of requests.md (about 6.6K) is separate from the live-run ruling sections (about 10K), which only a running request needs"

[[source]]
path = "claude/skills/implement-v2-engine/references/run-milestone.md"
line = 244
claim = "'Snapshot a self-edited engine' (2.5K) applies only when a row's files lie under an engine skill directory"

[[source]]
path = "claude/skills/implement-v2-engine/references/finish.md"
line = 7
claim = "finish.md bundles conditional sections: tangential 3.1K, handovers 2.3K, stamping on re-entry 1.8K, parked re-ask 2.5K, around a 6.9K commit section"

[[source]]
path = "claude/skills/implement-v2-engine/references/report.md"
line = 67
claim = "'Record the report' is 8K of the 13.6K that every invocation reads"

[[source]]
path = "claude/skills/implement-v2-engine/references/gate.md"
line = 9
claim = "Gate step 7 is one 11.9K section with no sub-headings to address"

[[source]]
path = "claude/skills/plan-v2-engine/SKILL.md"
line = 62
claim = "The Review step invokes the whole review-v2-engine skill and then follows plan-flow.md"

[[source]]
path = "claude/skills/review-v2-engine/references/plan-flow.md"
line = 9
claim = "In flow mode the plan-v2-review Workflow runs stages 2-6, and the engine's own stages are only the fallback"

[[source]]
path = "claude/skills/review-v2-engine/references/plan-flow.md"
line = 127
claim = "plan-flow cites engine stages 0, 1, 4, 7 and 8 by number, so a few engine rules stay needed even when the skill body is not"

[[source]]
path = "claude/skills/plan-v2-engine/references/write-and-prove.md"
line = 7
claim = "Design is one 18.3K section, the largest in any plan reference, and every plan session reads it"

[[source]]
path = "claude/skills/review-v2-engine/references/triage-and-close.md"
line = 59
claim = "Stage 7 (8.7K plus a 5.4K mapping) and stage 8 (9.2K) make up most of the 28K"
```

## Answer

**Where it goes.** I counted the Read results on the main thread across 31 v2 sessions in 8 repos from 2026-12-02 to 12-09, each tool_use id counted once. The JSONL logs most Reads twice, which inflates a raw count to about 1.6x.
- Implement sessions: median about 160K. The always-read core is run-milestone 37K, drain 30K, finish 19K, gate 14K and report 14K, about 114K, plus the SKILL body at 22.6K. Most sessions also read requests 19K and gate-fix 18K, and some read replan 12K, apply-rows 27K or visual 33K.
- Plan sessions: about 142K. That is open-and-challenge 29K, write-and-prove 32K, approve 21K, prove 14K, cold-read 11K and review's plan-flow 37K. The Review step also loads the 25K review-v2-engine SKILL body.
- Code reviews: about 80K (survey, compose, agent-waves, triage-and-close).
- Some sessions read the same reference again in full after a compaction (347a7e0f, 44caf2ac).

**What cuts it without losing a rule:**
1. Gate requests.md at drain step 5a on `tomlctl plan request list` showing a request for this run. Saves about 19K on a run with no request.
2. Plan Review step: stop loading the whole review-v2-engine body in flow mode. Saves about 20K, but the engine rules plan-flow cites by stage number have to move with it, so this one is `needs-plan`.
3. Split the conditional sections of the core into their own files, each read only when its trigger fires, the way drain.md:214 already does for the replan:
   - finish.md: tangential, handovers, stamping on re-entry and the parked re-ask (9.7K).
   - run-milestone.md: the self-edit snapshot (2.5K).
   - drain.md: the "attempts", "done rows whose check failed", "required checks left not run" and "rows left in progress" sections (8K).
   - plan-flow.md: §10-13 (re-check, finish, an approved flow, re-entry), read after the first run closes (10K).
   - Delete drain.md's step 7-11 stubs.
4. Section-addressed reading. Nothing in the tree does this: tomlctl has no markdown-section verb, and agents' offset/limit reads use line numbers that drift. A heading-addressed read would also let 11.9K gate §7, 18.3K Design and triage stage 7/8 be read per sub-step, but each first needs sub-headings.

**Caveat.** At each compaction I checked, reference reads were 8-25% of the main-thread characters, and Bash output, Write payloads and skill bodies were larger. Trimming references delays compaction but cannot prevent it.

## Findings

- **Library/API or file**: claude/skills/implement-v2-engine/references/drain.md:206 (step 5a)
- **Source**: drain.md:206-210 and SKILL.md:58; `scan2.py` over the transcripts shows requests.md read whole in 13 of 20 implement sessions, at 15-19K each
- **Evidence-grade**: high
- **Finding**: Step 5a sends every drain through requests.md with no condition. Gate it on `tomlctl plan request list` holding a request for this run.
- **Details**: requests.md is 18.2K. Its drain section starts at line 89 and is about 6.6K; the live-run ruling sections before it are only needed when a worker posts during the run. The gate should mirror the replan's wording at drain.md:214. Files: drain.md, SKILL.md:58.
- **Counter**: If every one of those 13 sessions really had a request, the gate saves nothing there. I could not check that cheaply from the transcripts; counting the `REQUEST` messages per session would settle it.
- **Impact on plan / report**: an apply-sized edit. Saves up to 19K per implement session.

- **Library/API or file**: claude/skills/plan-v2-engine/SKILL.md:62 (Review row)
- **Source**: plan-flow.md:9 and :127-135; review-v2-engine/SKILL.md is 25,039 bytes; Skill loads in sessions ee529fb0, 07d34e16 and 1eef3b72
- **Evidence-grade**: medium
- **Finding**: needs-plan. The flow-mode plan review loads the whole review engine body, but in flow mode the Workflow replaces stages 2-6. Give plan-flow.md the engine rules it cites (stage 0 step 5, stage 1's catalogue halt, the stage 4 agent total, the stage 7 mapping, stage 8's backlog route) and stop invoking the skill.
- **Details**: The engine's stages are only needed on the fallback rows at plan-flow.md:127-135. Moving those rules touches plan-v2-engine/SKILL.md, approve.md, plan-flow.md and the `/review-plan-v2` carrier's flow-mode path.
- **Counter**: If plan-flow leans on more of the engine body than the stage citations I found by grep, the cut would drop a rule. Reading plan-flow.md in full against the SKILL body would settle it.
- **Impact on plan / report**: saves about 20K per plan session that runs Review.

- **Library/API or file**: claude/skills/implement-v2-engine/references/finish.md:7, run-milestone.md:244, drain.md:77-195
- **Source**: per-heading byte counts from the awk section sizer; trigger text in each section
- **Evidence-grade**: medium
- **Finding**: needs-plan. The always-read core carries about 20K of conditional sections. Move each to its own file behind a read gate in the step table, and delete drain.md's step 7-11 stubs at drain.md:228-258.
- **Details**: finish.md sections: tangential 3.1K, handovers 2.3K, stamping on re-entry 1.8K, parked re-ask 2.5K. run-milestone.md: snapshot 2.5K. drain.md: attempts 2.4K, failed-check rows 1.1K, required checks not run 3K, rows in progress 1.6K. Each section already names its trigger. Moving them changes cross-links in SKILL.md, reentry.md, apply-rows.md and visual.md.
- **Counter**: If those triggers fire on most milestones, splitting adds reads instead of saving them. Counting how often each trigger fired in the soak run notes would settle it.
- **Impact on plan / report**: about 20K off a clean milestone.

- **Library/API or file**: claude/skills/review-v2-engine/references/plan-flow.md:309 (§10-13)
- **Source**: section sizes 5.0K, 2.8K, 1.6K and 0.9K
- **Evidence-grade**: medium
- **Finding**: Split re-check, finish, approved-flow and re-entry into their own reference, read after §9 closes the first run or on re-entry.
- **Details**: Saves about 10K before the first close. Its cost lands on re-check sessions, which read both parts anyway.
- **Counter**: If nearly every plan review runs a re-check in the same session, the saving is only deferred, not removed.
- **Impact on plan / report**: optional.

- **Library/API or file**: tomlctl (no markdown-section verb, from `tomlctl --help`)
- **Source**: `tomlctl --help`; offset/limit Reads in sessions 41da838d, c1bfbad2 and 8cfa7c1d
- **Evidence-grade**: high
- **Finding**: needs-plan. Section-addressed reading has no tool. A heading-addressed read verb, or Read offsets taken from a heading index, is what makes "read section X" cheap and drift-proof. It only pays once big blocks have sub-headings: gate §7 11.9K, Design 18.3K, triage stage 7/8 23K.
- **Details**: Agents already try line ranges, and the ranges overlap or re-read (8cfa7c1d reads write-and-prove at 139+130 and 7+130).
- **Counter**: If Claude Code's Read can address a markdown heading natively, no verb is needed. I checked no docs on this.
- **Impact on plan / report**: the long-term option. Splitting files gets most of the saving without it.

Coverage: read the section sizes of every reference in the three engines and their SKILL step and reference tables; read drain.md:1-8 and :206-231, requests.md:89-110, gate.md:1-8, report.md:1-6 and plan-flow.md:1-60. Counted Read results and compaction boundaries over 31 transcripts from 2026-12-02 to 12-09 with scratch scripts in the scratchpad's `reference-size/` directory. Ruled out: the apparent double reads, which are logging artefacts sharing a tool_use id; a visual.md or apply-rows.md split, since both are already gated by their triggers; measurement.md, which no session read. Not investigated: whether the requests.md and gate-fix.md reads matched real triggers in each session.
