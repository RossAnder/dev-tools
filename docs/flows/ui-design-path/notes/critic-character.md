Verdict: Yes, if the critic compares rather than scores: a blind pairwise choice, held in both picture orders, is reliable enough to spend one revision on, but its stated reasons are not, so "dull" and "wrong component" must stay advice that never blocks; today's `claude/agents/ui-inspector.md:54` asks neither question.

```toml sources
read_at = "0f5da302a2a4502c2d8dc624ae134dfcbf22b042"
dirty = ["docs/flows/ui-design-path/brief.md"]

[[source]]
path = ".implement-runs/ui-path-trial-2026-12/evidence/critic.md"
line = 21
claim = "The trial critic's questions (lines 21-25), what they returned, and the second prompt (line 118). Machine-local, git-ignored"

[[source]]
path = ".implement-runs/ui-path-trial-2026-12/learnings.md"
line = 99
claim = "What the trial's judging showed (99-112) and its limits (236). Machine-local, git-ignored"

[[source]]
path = "claude/agents/ui-inspector.md"
line = 54
claim = "The inspector compares with the picked mock and has no question on character or component choice"

[[source]]
path = "claude/skills/ui-capture/references/defects.md"
line = 77
claim = "The only class near component choice is an off-style control or glyph"

[[source]]
path = "docs/flows/ui-design-path/brief.md"
line = 89
claim = "S5, S14, S17, S20 and S21, the criteria this answer serves"

[[source]]
url = "https://arxiv.org/html/2510.18560"
claim = "WebDevJudge: pairwise against single scoring, ceiling near 70%, rubric effect, code against image"

[[source]]
url = "https://arxiv.org/html/2609.34854"
claim = "AUV-Bench: moderate scoring agreement, weak diagnosis, scores blind to injected faults, leniency"

[[source]]
url = "https://arxiv.org/html/2510.08783"
claim = "MLLM as a UI Judge: near chance on close pairs, better on clearly different ones"

[[source]]
url = "https://arxiv.org/html/2505.05026"
claim = "WiserUI-Bench: strong order bias on interface pairs"

[[source]]
url = "https://arxiv.org/html/2605.20731"
claim = "TASTE: order-consistent verdicts agree better with designers; layout and type carry more signal than colour"

[[source]]
url = "https://arxiv.org/abs/2511.20513"
claim = "DesignPref: professional designers agree weakly on pairs, alpha 0.25"

[[source]]
url = "https://arxiv.org/html/2407.08850"
claim = "UICrit: matched examples improve critiques, still short of designers"

[[source]]
url = "https://arxiv.org/html/2608.25869"
claim = "Prior scores and revision metadata shift a judge's verdict"

[[source]]
url = "https://arxiv.org/html/2509.26072"
claim = "Labels saying who made a candidate, or that it is new, sway a judge that never admits it"

[[source]]
url = "https://arxiv.org/html/2610.11539"
claim = "Design Creativity Bench: model designs meet the brief but resemble each other"

[[source]]
url = "https://arxiv.org/html/2607.22928"
claim = "Design Theater: about 25% of stated design reasons are not in the interface"

[[source]]
url = "https://21st.dev/benchmarks/design-system"
claim = "Design System Bench: how often coding agents reuse or hand-build a component"

[[source]]
url = "https://www.anthropic.com/engineering/harness-design-long-running-apps"
claim = "Separate evaluator, criteria weighted to originality, refine-or-pivot, middle version sometimes best"

[[source]]
url = "https://arxiv.org/html/2604.05839"
claim = "Critic loop: most gain in the first cycle, best-of-cycles beats the last"
```

## Answer

1. **Show it:** the job, reading order and must-haves; the design document with its grade; accepted sibling screens; the current page and at least one other candidate, unlabelled, in the same states; the component list (each part, its established use, a picture); and a parts list for each candidate, taken from the source by script.
2. **Do not tell it:** who made what, which is newer or a revision, earlier verdicts or scores, the builder's or planner's reasons, which direction the user picked, or that a round is left. Give round two to a fresh critic.
3. **Ask by comparison:** for each state, which is better for the job and why; then, overall, which has more of the character the document describes. Run it twice with the order swapped. A split answer means "no clear difference" and costs no round.
4. **Test for dull:** "Cover the name and data: could this be any app's page? Name the one thing that is particular to this job, or say none." Dull needs both "none" and a named better shape.
5. **Test each component:** "What is the user doing here, what does this part promise, and which listed part serves that use?" Answer `right`, `forced`, `needless new` or `wrong job`, before seeing the plan's reuse / extend / new table. Then compare the two.
6. **Keep from the trial:** pairs by state, "what would a first-time reader misread?", "what does another candidate do better?", and breaches only with the rule quoted.
7. **For a bolder revision:** return one move, not a list: what to remove, what the page should be built around, and the token or part that carries it. The builder makes it as a second version, changing arrangement, emphasis or a component's form. Spacing or colour alone does not count. Keep whichever version wins.
8. **By grade:** under a placeholder, skip character and ask only about clarity and shape. Under a settled design, boldness means arrangement within the language.
9. **Test set:** 12 small pairs whose answers the user has confirmed, run in both orders when the critic's prompt or model changes. Pass at 9 of 12. It shows a broken critic, not a slightly worse one.

## Findings

### 1. Compare, never score

- **Library/API or file**: `claude/agents/ui-inspector.md:54`, "Chosen design" pass
- **Source**: WebDevJudge, sections 4.1 and 4.2; AUV-Bench, section 4.3 and table 10; MLLM as a UI Judge, section 4.2.2. All fetched 2026-12-23
- **Evidence-grade**: high for comparing over scoring; medium for how far it carries to our screens
- **Finding**: Ask which of two is better. A score out of five barely reacts to real faults.
- **Details**: Pairwise judging agreed with experts over 8 points more often than single scoring, with a ceiling near 70%. In AUV-Bench, two models left the overall score unchanged on 83.5% and 86.4% of deliberately damaged screens, and one judge's raw scores ran 0.81 of 5 too generous. On pairs people rated alike, the models tested were barely above chance.
- **Counter**: These benchmarks judge whole generated pages, mostly with older models; a labelled run on our own pairs showing scores work as well would overturn it.
- **Impact on plan / report**: No numeric character score. A lone surface still needs a comparator: the current page, a rejected direction, or a sibling screen for character.

### 2. Swap the order and discard split answers

- **Library/API or file**: `.implement-runs/ui-path-trial-2026-12/evidence/critic.md:21`
- **Source**: WiserUI-Bench, table 3; TASTE, section 6.6; WebDevJudge, tables 5 and 13. Fetched 2026-12-23
- **Evidence-grade**: high that the bias exists; medium for its size on a current model
- **Finding**: Run each comparison in both orders and act only on an answer that holds.
- **Details**: On interface pairs, Claude 3.5 Sonnet was right 26% of the time when the better one came first and 87% when it came second. TASTE's best judges rose from about 0.54 to as high as 0.66 agreement on order-consistent answers. WebDevJudge saw much less bias (Claude Sonnet 4 consistent on 88 to 90% of pairs) and no overall gain from swapping. The trial used one order only.
- **Counter**: If the current critic model holds its answer on nearly every pair of the test set, the second run is waste and can be dropped.
- **Impact on plan / report**: Two critic runs per round, in parallel. The swap filters out noise; it does not raise the ceiling.

### 3. Trust the choice more than the reason

- **Library/API or file**: `docs/flows/ui-design-path/brief.md:89` (S20) and S5
- **Source**: AUV-Bench, table 2 and section 4.3, fetched 2026-12-23
- **Evidence-grade**: medium, one 2026 preprint with designer-reviewed data
- **Finding**: Treat the critic's diagnosis as a hypothesis the builder checks against the picture and may decline.
- **Details**: Claude Opus 5 told the damaged screen from the clean one with 91% balanced accuracy, but named the right fault in the right place only 24.7% of the time. Correct diagnoses raised repair success by 9 to 24 points; for one model, wrong ones lowered it by 17.5.
- **Counter**: The faults were injected into finished pages; a critic given the job and a comparator may explain itself better, as the trial's did.
- **Impact on plan / report**: Supports S5. Dull and component findings can trigger the one bolder revision, never block.

### 4. Taste differs, so the user's own picks are the calibration

- **Library/API or file**: `docs/flows/ui-design-path/brief.md:89` (S20)
- **Source**: DesignPref abstract; UICrit, expert study; the Anthropic post. Fetched 2026-12-23
- **Evidence-grade**: high for the disagreement; medium for examples helping
- **Finding**: Put a few of the user's past choices, each with its reason, in the design document and show them to the critic.
- **Details**: Twenty professional designers agreed only weakly on interface pairs (alpha 0.25), so no critic can match "designers" in general. In UICrit, examples matched to the screen, with visual prompting, raised critique quality from 0.31 to 0.48, against 0.75 for human designers. Anthropic's author calibrated an evaluator to his own preferences with scored examples.
- **Counter**: Examples can also pull every design toward themselves; if later surfaces start to resemble them, show fewer or more varied ones.
- **Impact on plan / report**: The design document needs a "liked / disliked, and why" section. Keep these examples out of the test set.

### 5. What makes generated interfaces generic

- **Library/API or file**: `docs/flows/ui-design-path/brief.md:89` (S20)
- **Source**: Design Creativity Bench, abstract and tables 2 to 4; Design Theater, abstract; the Anthropic post. Fetched 2026-12-23
- **Evidence-grade**: medium, preprints and one vendor post that agree
- **Finding**: Dull is the model's default answer reused whatever the job is, so test for sameness, not for faults.
- **Details**: Across 15 models every one met over 90% of the brief, yet two designs by one model for different domains differed by 0.581, against 0.902 for human designs. Five interface tools converged on layout and visual look more than on colour. The human designers in the first study worked from public references. Anthropic's author names template layouts, library defaults and unmodified stock components as the signs, and saw "museum quality" in the criteria push designs toward one look.
- **Counter**: Difference is not quality: a bookkeeping table may rightly look like others, which is why dull also needs a named better shape.
- **Impact on plan / report**: Use the "any app's page" question, and avoid style adjectives in the prompt. Real references belong in the design document.

### 6. Component choice needs an inventory, not a better eye

- **Library/API or file**: `claude/skills/ui-capture/references/defects.md:77`, class 7
- **Source**: Design System Bench, 2026-11-16; WebDevJudge, table 4; `critic.md:38` and `:110`. Fetched or read 2026-12-23
- **Evidence-grade**: medium for the facts; low for the four-way verdict, a hypothesis to verify with the test set
- **Finding**: Give the critic the component list and a scripted parts list, since a picture cannot show whether a part was reused or rebuilt.
- **Details**: Over 280 runs, coding agents used the component the human used 61% of the time, another from the design system 15%, and hand-built 7%, mostly buttons and badges. Judges shown only images lost 4 to 11 points of agreement in pairwise use against image plus code. The trial critic, never asked, still caught two wrong-job parts: equal tiles giving a count the weight of the total, and chevrons promising to open in place. I found no published test of a critic judging forced or needless components.
- **Counter**: If the critic cannot separate forced from right on the test pairs, leave component choice to the plan's table and the script.
- **Impact on plan / report**: A script answers "new or existing?"; the critic answers only "right for this use?". The document must state each component's use and when not to use it.

### 7. The trial's questions worked for clarity and pulled toward tidiness

- **Library/API or file**: `.implement-runs/ui-path-trial-2026-12/evidence/critic.md:21-25` and `:118-127`
- **Source**: both prompts and reports, read in full
- **Evidence-grade**: high for what was asked and returned; medium for the cause
- **Finding**: Keep its comparisons, but add the questions it lacked: neither prompt asked about character or component fit.
- **Details**: Pairs by state found a long name that got worse inside an overall win (`:138`). "What another candidate does better" brought back group totals (`:100`), and the misreading question led to clearer wording. But it asked for "at most five improvements" and to "prefer ideas that use patterns the sibling pages already have", and seven of its eight improvements over the two rounds were labels, totals, columns or widths; the eighth fixed which row was selected.
- **Counter**: One page and one critic; clarity may simply have been that page's main fault.
- **Impact on plan / report**: Ask for the single bolder move before the small fixes, and cap the small fixes at three.

### 8. Withhold history, including "this is a revision"

- **Library/API or file**: `.implement-runs/ui-path-trial-2026-12/evidence/critic.md:118`
- **Source**: Anchoring Bias in LLM-as-a-Judge (CIKM 2026); The Silent Judge; Design Theater. Fetched 2026-12-23
- **Evidence-grade**: medium, text judges rather than image judges
- **Finding**: Use a fresh critic with shuffled neutral labels in round two; the trial reused the same one and told it that r had had a second pass.
- **Details**: Revision, attempt and prior-score details lowered scores in seven of eight models, and an explicit warning did not reliably fix it. Labels saying "new" or "expert" swayed judges, which never mentioned them. About a quarter of generated design reasons did not match the interface, so the builder's reasons would mislead too.
- **Counter**: A returning critic can confirm its own points were fixed; a script or the builder's reply can cover that instead.
- **Impact on plan / report**: Blindness hides authorship, not family: a critic of the builder's model family may still favour its style. The user's finished look covers that.

### 9. One bold round, then keep the winner

- **Library/API or file**: `docs/flows/ui-design-path/brief.md:89` (S20) and S6
- **Source**: Vision-Guided Iterative Refinement, tables 1 and 2; the Anthropic post. Fetched 2026-12-23
- **Evidence-grade**: medium; model judges scored the first, and the second is one author's account
- **Finding**: Make the bolder revision a separate version and compare it blind with the one it came from.
- **Details**: With Sonnet 4.5 the first critic cycle gained 4.9% and two more took it only to 6.1%, while the best version from any cycle reached 10.8%. Anthropic's generator was told to refine or change direction after each review, grew more ambitious, and sometimes a middle version was the better one. I found no study measuring bolder against tidier interface revisions, so the wording in answer 7 is inference.
- **Counter**: If bold versions regularly lose the comparison in the proof milestones, the instruction is adding churn and should go.
- **Impact on plan / report**: Fits the two-round limit. Spend round one on the bold move, since later rounds gain little.

### 10. A small harness-owned test set

- **Library/API or file**: `claude/skills/ui-capture/fixtures/` (today: web and terminal fixtures, no pairs)
- **Source**: directory listing; AUV-Bench, section 3.4, for the method of damaging a good page in a controlled way; binomial arithmetic run 2026-12-23
- **Evidence-grade**: medium for the design; high for the arithmetic
- **Finding**: Keep 12 invented pairs, same data and no measured faults in either half, each answer confirmed blind by the user.
- **Details**: Four dull against characterful, four on components (forced, needless new, wrong job, and one right reuse that looks plain), two where the bolder half serves the job worse, and two with no real difference, where "no clear difference" is correct. Include terminal and QML pairs. A pair counts only when both orders are right. At 9 of 12, a critic that is right 90% of the time passes 97% of runs, one at 70% about half, and one at 50% about 7%. Failing every pair of one kind is a failure whatever the total.
- **Counter**: Invented pairs are cleaner than real screens, so a pass does not prove taste on a real surface; the user overruling the critic at finished looks is the better long-run signal and should be counted.
- **Impact on plan / report**: Meets S17. Drop any pair the user finds hard to call. Never use a test pair as a prompt example.

Coverage: read in full `critic.md`, `learnings.md`, `surface-brief.md`, `ui-inspector.md`, `defects.md`, `brief.md` and the Anthropic post up to its full-stack section; the start of `ui-capture/SKILL.md`; the papers in their results sections, not end to end. Ran binomial pass rates; built and captured nothing. Ruled out: absolute character scores (finding 1), long rubrics for pairs (WebDevJudge found little gain over a direct question), and an agentic browsing critic (it did not beat a plain one there).

Searched: 14 web searches on vision judges of interfaces, order and provenance bias, generic generated interfaces, critic loops, component reuse, references and diversity, bold against conservative revision, and controlled degradation; pages fetched 2026-12-23. Newest source dated 2026-11-16. Dead ends: no study of a critic judging component fit, none of bold against tidy interface revision, and none on QML or terminal interfaces.
