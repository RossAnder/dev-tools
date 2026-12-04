Status: done — drain.md's Replan moved verbatim into references/replan.md, indexed in SKILL.md, every link into it updated

```toml run-note
files_touched = [
  "claude/skills/implement-v2-engine/references/replan.md",
  "claude/skills/implement-v2-engine/references/drain.md",
  "claude/skills/implement-v2-engine/SKILL.md",
  "claude/skills/implement-v2-engine/references/apply-rows.md",
  "claude/skills/implement-v2-engine/references/gate.md",
  "claude/skills/implement-v2-engine/references/gate-fix.md",
  "claude/skills/implement-v2-engine/references/visual.md",
  "claude/skills/implement-v2-engine/references/finish.md",
  "claude/skills/implement-v2-engine/references/report.md",
  "claude/skills/implement-v2-engine/references/requests.md",
  "claude/skills/implement-v2-engine/references/questions.md",
  "claude/skills/implement-v2-engine/references/run-milestone.md",
  "claude/skills/apply-v2-engine/SKILL.md",
]

[[deviations]]
what = "The last two paragraphs of 'Relaunch or stop' (the all-rows-done routing: visual fix round check, reproduce check, settle drain, gate) stay in drain.md under a new subsection 'When every row is done' instead of moving to replan.md"
why = "A clean drain must reach the gate through that routing; moving it would make every clean drain load replan.md, against the task's outcome. Alternative weighed: move it all and have the pointer send clean drains into replan.md's last section (loads the whole replan file every time)"
means = "Action: move section 6 verbatim"

[[deviations]]
what = "The pointer line also names escalations, out-of-lane edits and required checks left not run as reasons to read replan.md, beyond the action's 'not done or deviations or a handover'"
why = "Those are replan inputs in the moved table; a drain that skipped replan.md on them would miss a required fix task"
means = "Action: one-line pointer"

[[deviations]]
what = "Moved subsections are level-2 headings in replan.md (were level 3 under '## 6. Replan'); two in-text step references gained a drain.md link ('step 3's Required checks', 'step 5a')"
why = "replan.md has its own H1; section names are unchanged, so quoted-name references still resolve"
means = "Constraint: moved text verbatim except links"

[[checks]]
command = "test -f claude/skills/implement-v2-engine/references/replan.md && grep -q 'replan.md' claude/skills/implement-v2-engine/SKILL.md"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"
```

## What changed

- `references/replan.md` (new): drain step 6 moved from drain.md. A diff of the old lines against the new file shows only heading levels and two added drain.md links. It ends by sending a fully done milestone back to drain.md, step 6, "When every row is done".
- `references/drain.md`: section 6 is now a one-line pointer to replan.md, followed by "When every row is done" (the routing to visual, reproduce, settle and gate, kept verbatim). The intro, the index status table and step 3's required-check fix task now link replan.md.
- `SKILL.md`: the references index lists replan.md and says a clean drain reads none of it. The "Drain and replan" step row, the `drain` row of the step index, the never-escalated rule and the failed-rows re-entry rule link replan.md. The "entered from drain.md, step 6" rows still hold, because the routing stays in drain.md.
- The links into Replan sections (Parking a row yourself, New tasks, the audited update, Widening, Relaunch or stop, the re-spec rule) were repointed in apply-rows.md, gate-fix.md, gate.md, visual.md, finish.md, report.md, requests.md, questions.md and apply-v2-engine/SKILL.md. The links meant for the all-done routing now name "When every row is done". run-milestone.md's closing line names replan.md.
- The dispatch tests (56) pass, including skill_markdown_links_resolve.
- The `siblings:` list named implement-v2-engine/SKILL.md, which is also in this task's own files. Task 42, which holds it too, needs this task and was still pending, so no conflict.
