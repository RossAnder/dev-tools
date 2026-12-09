Status: done — Open, approve, flow-less review and first backlog capture now read and set the clone's tracking mode through `tomlctl flow tracking`; local mode approves with no flow commits; harness defects route to the dev-tools backlog.

```toml run-note
files_touched = [
  "claude/skills/plan-v2-engine/references/open-and-challenge.md",
  "claude/skills/plan-v2-engine/references/approve.md",
  "claude/skills/review-v2-engine/SKILL.md",
  "claude/skills/backlog-capture/SKILL.md",
]

[[deviations]]
what = "The tracking question and its still-tracked/untrack procedure are written once, in open-and-challenge.md section 1, and the review SKILL and backlog-capture point at that section rather than restating it"
why = "one procedure for one per-clone question keeps the three entry points from drifting; the cross-skill pointer follows the existing form open-and-challenge uses for research-methods' supply-chain-intel.md"
means = ""

[[deviations]]
what = "In a tracked clone, Open now always runs the git check-ignore check (it used to skip it when the settings record read true), and offers a third option, keep them local, when a path is ignored"
why = "the old skip rested on the settings key that this task replaces; the check is one cheap command and still catches an ignore rule that plan approve would refuse after authoring"
means = ""

[[deviations]]
what = "A no-pick on the tracking question sets nothing and Open proceeds as for tracked; an unattended backlog capture mints without asking and leaves the mode unset"
why = "the spec does not say what an unanswered question does; leaving the mode unset is easy to unwind and makes the next entry point ask again"
means = ""

[[deviations]]
what = "Before --untrack, the procedure requires an empty index (git diff --cached --name-only) so the one untrack commit holds only the removals"
why = "git commit takes everything staged, and the soak's hand-untrack swept in other edits risk; a pathspec commit cannot be used because --only re-reads the working copies the removal keeps"
means = ""

[[tangential]]
kind = "debt"
area = "claude/skills/review-v2-engine/references"
summary = "agent-waves.md, compose.md and plan-flow.md still say escalations are cut to 300 characters while SKILL.md now says 2000"
why = "an orchestrator reading the references meets a cut length that disagrees with the skill body and the Workflow scripts"

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 43"
result = "pass"
```

## What changed

- `claude/skills/plan-v2-engine/references/open-and-challenge.md`: the Ignored paths block that read `tomlctl.flowStoresTracked` from `.claude/settings.json` and forbade recording false is replaced by a Flow tracking part: `tomlctl flow tracking` read, a mode table (tracked runs the ignored-path check, local asks nothing, unset asks), the tracking question with two options and their costs (track recommended unless the user said the repo must carry no flow files), `--set tracked|local`, the still-tracked check offering `--set local --untrack` in one commit the user confirms, and the ignored-path check kept for tracked/unset clones. The section names itself the one procedure the review and backlog entry points use. The escalation cut now reads 2000 characters, and Surface's instruction to give options a `preview` is replaced by describing what each option changes, as `v2-dialogue` rule 8 forbids previews.
- `claude/skills/plan-v2-engine/references/approve.md`: step 4 reads `tomlctl flow tracking --get mode`; in local mode it commits nothing and goes to the stamp (plan approve does not count ignored plan files there). The settings-key read is gone. Step 7's flow-store commit is skipped in local mode; step 8's report says the records stayed local; the refusal table row notes ignored files do not count in a local clone.
- `claude/skills/review-v2-engine/SKILL.md`: stage 1 gains a Flow tracking input: a flow-less run asks the tracking question before `review run start` when the mode is unset, by open-and-challenge's section. The wave escalation cut now reads 2000 characters.
- `claude/skills/backlog-capture/SKILL.md`: a new Where it lands section: a tomlctl or v2 engine/skill/agent/Workflow defect met in another repo is checked and minted in the dev-tools backlog (run from the dev-tools checkout, dev-tools `--area`, no `--flow`, the other repo described by stack, never by name, since the backlog is public); with no checkout reachable, nothing is minted in the other repo and the user gets the text. The first `backlog add` in a session asks the tracking question when the mode is unset.

The installed `tomlctl` lacks `flow tracking` until handover H1's reinstall; the verb's flags were read from `target/debug/tomlctl.exe flow tracking --help` and `claude/skills/tomlctl/references/flow.md`.

The other `300 characters` mentions in `review-v2-engine/references/agent-waves.md`, `compose.md` and `plan-flow.md` are outside this task's files and were left as they are; they disagree with the SKILL.md wording until another task updates them.
