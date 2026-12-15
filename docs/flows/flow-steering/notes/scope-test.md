Verdict: Mostly yes, but the link is a weak filter: 64 of 75 planned milestones tie firmly to a criterion, 3 loosely, 8 to none, and all 8 were work the user wanted; the stores record no off-goal milestone, so any catch is unproven, and a missing link should prompt a question, not a refusal (no such field today: `tomlctl/src/tasks/schema.rs:325`).

```toml sources
read_at = "b9b4ef9fde8f5deb500336fa1b63a0d0d4df05ee"
dirty = ["docs/flows/flow-steering/brief.md"]

[[source]]
path = "tomlctl/src/tasks/schema.rs"
line = 325
claim = "MilestoneSpec has a rationale and a defer_reason but no field naming a success criterion"

[[source]]
path = "tomlctl/src/plan/check.rs"
line = 376
claim = "The brief check tests only that each required section has content and that the brief matches its approval stamp"

[[source]]
path = "claude/skills/review-lenses/lenses/plan-grounding.md"
line = 39
claim = "Plan review already maps goals and criteria to checks, the opposite direction to milestone to criterion"

[[source]]
path = "claude/skills/plan-engine/references/write-and-prove.md"
line = 62
claim = "The milestone rules say how many to cut, not whether the work belongs"

[[source]]
path = "docs/flows/flow-steering/brief.md"
line = 34
claim = "The cleanup round is planned as a gated milestone; line 35 asks every milestone to name a criterion"

[[source]]
path = ".claude/flows/harness-consolidation/tasks.toml"
claim = "Six planned milestones"

[[source]]
path = ".claude/flows/v2-apply/tasks.toml"
claim = "Three planned milestones and one apply milestone"

[[source]]
path = ".claude/flows/v2-harness-tuning/tasks.toml"
claim = "Five planned milestones"

[[source]]
path = ".claude/flows/v2-run-loop/tasks.toml"
claim = "Three planned milestones and one apply milestone"

[[source]]
path = ".claude/flows/v2-soak-fixes/tasks.toml"
claim = "Three planned milestones and one apply milestone"

[[source]]
path = "docs/flows/harness-consolidation/brief.md"
line = 33
claim = "Success criteria the six milestones were matched against"

[[source]]
path = "docs/flows/v2-apply/brief.md"
line = 25
claim = "Success criteria the three milestones were matched against"

[[source]]
path = "docs/flows/v2-harness-tuning/brief.md"
line = 50
claim = "Criteria written almost one per backlog item, so every milestone links by construction"

[[source]]
path = "docs/flows/v2-run-loop/brief.md"
line = 30
claim = "Success criteria the three milestones were matched against"

[[source]]
path = "docs/flows/v2-soak-fixes/brief.md"
line = 27
claim = "First criterion covers all 54 rows in scope, so any of them links"
```

The other repositories' stores were read locally and are given as counts only, so a reader of this repository alone cannot recheck those rows.

## Answer

1. **Can each be tied?** 16 plans hold four or more milestones: 89 in all, 14 of them review-fix (apply) milestones and 75 planned. Of the 75: 64 firm, 3 loose, 8 none. Of the 58 in a first committed plan, 56 link.
2. **Which could not?** Three backlog cleanups, one follow-up release, and four milestones for later goals that the Intent named but gave no criterion. The user asked for or approved all 8. The 14 apply milestones serve none either.
3. **Would it have caught off-goal work?** Not shown. No milestone was dropped in any committed history and no note calls one off goal, so there is nothing to score a catch against. The two pieces of work found built and then undone sat in milestones that do link.
4. **Would it refuse wanted work?** As a hard rule, yes: 8 of 75 (11%), or 22 of 89 with the apply milestones, all wanted.
5. **Why it is weak:** a criterion is easy to add. Four milestones link only because their criterion was added in the commit that added them.
6. **What it is good for:** showing the moment a flow widens. Of 17 milestones added later, 10 had no criterion in the brief as it stood, and 3 more only a loose one.
7. **Use it so:** each planned milestone names one or more criteria; a missing link is a warning that asks the user to add a criterion, keep it as support work, or send it to the backlog.
8. Exempt apply, settle and cleanup milestones, and show a criterion added after approval as a widened goal, not as a passed check.

## Findings

Matching used the brief as it stands now. "Added" means the link exists only through a criterion committed together with the milestone.

| Plan | Milestones | Apply | Firm | Added | Loose | None |
|---|---|---|---|---|---|---|
| this repo, harness-consolidation | 6 | 0 | 6 | 0 | 0 | 0 |
| this repo, v2-apply | 4 | 1 | 3 | 0 | 0 | 0 |
| this repo, v2-harness-tuning | 5 | 0 | 5 | 0 | 0 | 0 |
| this repo, v2-run-loop | 4 | 1 | 3 | 0 | 0 | 0 |
| this repo, v2-soak-fixes | 4 | 1 | 3 | 0 | 0 | 0 |
| repo-1 (TypeScript and .NET), plan 1 | 7 | 1 | 4 | 1 | 0 | 1 |
| repo-1, plan 2 | 7 | 1 | 4 | 0 | 0 | 2 |
| repo-1, plan 3 | 12 | 1 | 4 | 3 | 3 | 1 |
| repo-1, plan 4 | 4 | 2 | 2 | 0 | 0 | 0 |
| repo-1, plan 5 | 4 | 1 | 3 | 0 | 0 | 0 |
| repo-1, plan 6 | 5 | 1 | 4 | 0 | 0 | 0 |
| repo-2 (.NET) | 9 | 0 | 5 | 0 | 0 | 4 |
| repo-3 (Svelte), plan 1 | 4 | 1 | 3 | 0 | 0 | 0 |
| repo-3, plan 2 | 5 | 1 | 4 | 0 | 0 | 0 |
| repo-4 (.NET) | 4 | 1 | 3 | 0 | 0 | 0 |
| repo-5 (Node CMS) | 5 | 1 | 4 | 0 | 0 | 0 |
| **Total** | **89** | **14** | **60** | **4** | **3** | **8** |

The 64 firm links in the Answer are the Firm and Added columns together. Without apply milestones, 9 of the 16 plans still have four or more.

- **Library/API or file**: `tomlctl/src/tasks/schema.rs:325`, `MilestoneSpec`
- **Source**: task stores and briefs of 16 plans; each planned milestone's stated purpose and task titles read against its brief's criteria
- **Evidence-grade**: medium
- **Finding**: A required link would refuse 8 planned milestones (111 tasks), and all 8 were wanted.
- **Details**: The change logs record the user asking for the three cleanups, the follow-up release and two of the later-goal milestones. The other two later-goal milestones were in the approved Intent and Scope budget. The criteria in that plan covered only its first goal.
- **Counter**: One reader made the matches; a second reader who accepted indirect service to a criterion would move some of the 8 to loose.
- **Impact on plan / report**: Make the check a warning with a question, not an error. Let support work be a valid, visible answer.

- **Library/API or file**: committed history of the 16 plans' `tasks.toml`
- **Source**: `git log --reverse` on each task store, comparing milestone ids commit by commit; a text search of each flow's documents for off-goal wording
- **Evidence-grade**: medium
- **Finding**: No milestone was ever removed, and no flow document calls one off goal, so the link's power to catch off-goal work cannot be measured from these records.
- **Details**: Two plans each still hold one deferred milestone, and both link to a criterion. The two undone pieces were a scrolling behaviour and a motion effect in repo-1 plan 3, each removed one milestone later at the user's word. That was rework inside the goal.
- **Counter**: A milestone proposed and cut before the first commit, or a complaint made only in chat, would not appear; session transcripts were not read.
- **Impact on plan / report**: Do not present the link as proven to stop drift. The user's own report of drift is the evidence for the need.

- **Library/API or file**: briefs' Success criteria, for example `docs/flows/v2-harness-tuning/brief.md:50`
- **Source**: brief history per commit, and plan-review findings in the 16 review stores
- **Evidence-grade**: high
- **Finding**: Missing links tend to be closed by writing a criterion, so a named link alone can become a formality.
- **Details**: In 7 of the 16 plans, plan review found Intent goals with no criterion, and each was resolved by adding one. One of those covers a deferred milestone in repo-3 that is still not elaborated. In repo-1, 4 milestones (70 tasks) were added with a matching criterion in the same commit.
- **Counter**: Every one of those goals was in an approved Intent or asked for by the user, so adding the criterion may have been the right fix each time.
- **Impact on plan / report**: Judge fit against the Intent first. Adding a criterion after approval is the user's choice, shown as a change to the goal.

- **Library/API or file**: `docs/flows/flow-steering/brief.md:34`
- **Source**: that brief, lines 34 and 35, against the 14 apply milestones and 3 cleanup milestones found
- **Evidence-grade**: high
- **Finding**: The flow's own cleanup round would fail its rule that every milestone names a criterion unless such milestones are exempt.
- **Details**: Line 34 makes the cleanup round a gated milestone, and line 35 asks every milestone of a new plan to name a criterion. Cleanup and apply milestones are judged by the findings or backlog items they close.
- **Counter**: If "of a new plan" is meant to cover only milestones present at approval, rounds added during a run are already outside the rule.
- **Impact on plan / report**: State the exemption in the check and the contract, and have the milestone say what kind of support it is.

- **Library/API or file**: `tomlctl/src/plan/check.rs:376`, `brief_findings`
- **Source**: the function body, and criteria lists compared across every committed change to the 16 briefs
- **Evidence-grade**: high
- **Finding**: Criteria have no ids, and the checks never parse them, so the link needs a way to refer to one.
- **Details**: Briefs use plain bullets, numbered lists, and lists under subheadings. The three committed post-approval changes that altered the criteria list or its wording as compared kept existing criteria in place, adding new ones at the end. Two of them also reworded a criterion, so a link by quoted text would have broken where a link by position held.
- **Counter**: The comparison used each criterion's opening words, so a later rewording inside a criterion could be missed; edits before the first commit are not visible.
- **Impact on plan / report**: Prefer a stable id or position over quoted text, and allow several criteria per milestone.

Coverage: read the Intent, Non-goals, Scope budget and Success criteria of all 16 plans, and every milestone's purpose and task titles. Those sections were cut short in places for a few of the longest Intents; criteria were read whole. Checked milestone and criteria history in git, decisions and change reasons by search, and review findings about criteria. Plans with fewer than four milestones were left out, which leaves two of the eight listed repositories with none to count. Ruled out: counting apply milestones as failures of the link, since they are made from review findings; treating rework as off-goal work, since its milestones serve a stated criterion.
