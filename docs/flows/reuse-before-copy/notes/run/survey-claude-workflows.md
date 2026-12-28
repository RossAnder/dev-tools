Verdict: yes, 18 duplicates; eight already differ, led by when a checker may call a finding gone (claude/workflows/review-pipeline.js:205) and which milestone ids are legal (claude/workflows/review-pipeline.js:83)

```toml sources
read_at = "8f29d8f6a19acbe6593c4edf90710602c3ed4304"
dirty = ["claude/agents/plan-review-lead.md", "claude/agents/verification.md", "claude/skills/plan-engine/references/open-and-challenge.md", "claude/skills/review-method/references/verifying.md", "claude/workflows/implement-milestone.js", "claude/workflows/implement-visual.js", "claude/workflows/plan-investigate.js", "claude/workflows/plan-prove.js", "claude/workflows/plan-review.js", "claude/workflows/review-pipeline.js", "claude/workflows/tests/harness.test.mjs", "claude/workflows/ui-directions.js", "claude/workflows/ui-judge.js", "scripts/shared-blocks.toml"]

[[source]]
path = "claude/workflows/review-pipeline.js"
line = 205
claim = "the reproduce checker prompt calls a finding gone when its old text is absent at its anchor; also the verifier prompt (171), the reproduction schemas (141, 174), two hand-written catches (211, 241) and the prompt preamble (314)"

[[source]]
path = "claude/agents/review-checker.md"
line = 64
claim = "gone needs direction change or remove, an existing edit target, and old nowhere in that file"

[[source]]
path = "claude/agents/review-verifier.md"
line = 57
claim = "the verifier's own reproduce procedure, steps 1 to 5"

[[source]]
path = "claude/skills/review-method/references/verifying.md"
line = 89
claim = "the reproduce procedure a third time"

[[source]]
path = "tomlctl/src/plan/milestone.rs"
line = 583
claim = "plan milestone add refuses only an empty id"

[[source]]
path = "tomlctl/src/plan/gate/record.rs"
line = 861
claim = "a milestone id may hold letters, digits, -, _ and . but not open with a dot"

[[source]]
path = "tomlctl/src/plan/probes.rs"
line = 275
claim = "the same character set again, for a probe row's key, without the dot rule"

[[source]]
path = "claude/workflows/implement-milestone.js"
line = 255
claim = "repoRelative refuses any empty path segment; also fileKey (366) and isOwn (394)"

[[source]]
path = "tomlctl/src/plan/claims.rs"
line = 19
claim = "escapes canonicalises first, so a trailing or doubled slash passes; owns (37) is the folder-entry rule"

[[source]]
path = "tomlctl/src/generated.rs"
line = 324
claim = "canonical_path drops empty and dot segments; path_key folds the case too"

[[source]]
path = "claude/workflows/implement-visual.js"
line = 122
claim = "cap cuts by UTF-16 unit; foldTo in the shared block (86) cuts by code point"

[[source]]
path = "claude/workflows/plan-review.js"
line = 194
claim = "the audit return admits plausible; also the reverify prompt (271), batch schema (291), baseline dispatch (346) and its schema (221)"

[[source]]
path = "claude/agents/plan-review-lead.md"
line = 125
claim = "an audit verdict is confirmed or refuted only, never plausible"

[[source]]
path = "claude/workflows/plan-investigate.js"
line = 18
claim = "LENS_ID checks characters only; toEntry is at 131"

[[source]]
path = "claude/skills/plan-engine/references/open-and-challenge.md"
line = 116
claim = "a lens never takes structure-challenge or an id starting cold-read- or backlog-"

[[source]]
path = "tomlctl/src/plan/authored.rs"
line = 97
claim = "a note of one of those names is read as another kind of note"

[[source]]
path = "claude/workflows/ui-judge.js"
line = 107
claim = "the pair note's path; PAIR_NAME is at 23 and problemWith at 155"

[[source]]
path = "tomlctl/src/plan/surface_round.rs"
line = 187
claim = "pair_note canonicalises the folder; pair_name (178), note (138) and is_reading (151) are beside it"

[[source]]
path = "claude/workflows/ui-directions.js"
line = 32
claim = "TAKEN_NAME; also folded (95), notePath (168), flagsOf (169), runPerSurface (265) and the critique commands (294)"

[[source]]
path = "tomlctl/src/plan/critique.rs"
line = 230
claim = "every folder but today and reading-<number> is a direction; the readings' args line is printed at 605"

[[source]]
path = "claude/skills/plan-engine/references/ui-directions.md"
line = 113
claim = "today, reading and anything starting reading- are taken"

[[source]]
path = "tomlctl/src/review/fields.rs"
line = 225
claim = "ReproduceVerdict, the store's own list of the words"

[[source]]
path = "claude/workflows/plan-prove.js"
line = 147
claim = "toEntry, the same branches as plan-investigate's"

[[source]]
path = "claude/agents/verification.md"
line = 3
claim = "the outcome words pass, fail, timeout and flaky"

[[source]]
path = "pi/extensions/claude-compat/workflow-host.ts"
line = 17
claim = "the runtime's globals, the meta strip, parallel and pipeline"

[[source]]
path = "claude/workflows/tests/load.mjs"
line = 13
claim = "the same globals and meta strip for the tests"

[[source]]
path = "claude/workflows/tests/harness.test.mjs"
line = 64
claim = "parallel and pipeline as the tests stub them"

[[source]]
path = "scripts/shared-blocks.toml"
line = 186
claim = "the registry of the blocks the eight scripts share, since a script can import nothing"
```

```toml duplicates
[[duplicate]]
what = "when the reproduce checker may call a finding gone: absent at its anchor, or absent from the whole edit target"
copies = ["claude/workflows/review-pipeline.js:205", "claude/agents/review-checker.md:64"]
home = "claude/agents/review-checker.md"
class = "differs"
shipped = true
older = true

[[duplicate]]
what = "which characters a milestone id may hold"
copies = ["claude/workflows/implement-milestone.js:36", "claude/workflows/implement-visual.js:35", "claude/workflows/plan-prove.js:20", "claude/workflows/review-pipeline.js:83", "claude/workflows/ui-directions.js:36", "tomlctl/src/plan/milestone.rs:583", "tomlctl/src/plan/gate/record.rs:861", "tomlctl/src/plan/probes.rs:275"]
home = "tomlctl/src/plan/milestone.rs"
class = "differs"
shipped = true
older = true

[[duplicate]]
what = "whether a path a worker names can be a file of the repository"
copies = ["claude/workflows/implement-milestone.js:255", "tomlctl/src/plan/claims.rs:19"]
home = "tomlctl/src/plan/claims.rs"
class = "differs"
shipped = true
older = true

[[duplicate]]
what = "cutting a text to a length and marking the cut: one copy keeps surrogate pairs whole, two can split them"
copies = ["claude/workflows/review-pipeline.js:39", "claude/workflows/review-pipeline.js:64", "claude/workflows/implement-visual.js:122"]
home = "scripts/shared-blocks.toml"
class = "differs"
shipped = true
older = true

[[duplicate]]
what = "the verdicts the plan review's audit may return on a contested finding"
copies = ["claude/workflows/plan-review.js:194", "claude/agents/plan-review-lead.md:125", "claude/agents/plan-review-lead.md:143"]
home = "claude/workflows/plan-review.js"
class = "differs"
shipped = true
older = true

[[duplicate]]
what = "which ids a lens may take: the script leaves out the names other notes hold"
copies = ["claude/workflows/plan-investigate.js:18", "claude/skills/plan-engine/references/open-and-challenge.md:116", "tomlctl/src/plan/authored.rs:97"]
home = "claude/workflows/plan-investigate.js"
class = "differs"
shipped = true
older = true

[[duplicate]]
what = "where a critic's note stands and what a test pair is called"
copies = ["claude/workflows/ui-judge.js:23", "claude/workflows/ui-judge.js:75", "claude/workflows/ui-judge.js:107", "claude/workflows/ui-directions.js:168", "tomlctl/src/plan/surface_round.rs:138", "tomlctl/src/plan/surface_round.rs:178", "tomlctl/src/plan/surface_round.rs:187"]
home = "tomlctl/src/plan/surface_round.rs"
class = "differs"
shipped = true
older = true

[[duplicate]]
what = "which folder names of a directions round are taken"
copies = ["claude/workflows/ui-directions.js:32", "tomlctl/src/plan/critique.rs:230", "tomlctl/src/plan/surface_round.rs:151", "claude/skills/plan-engine/references/ui-directions.md:113"]
home = "tomlctl/src/plan/surface_round.rs"
class = "differs"
shipped = true
older = true

[[duplicate]]
what = "the verifier's reproduce procedure: which projection to read, what each verdict means, the row's keys, its file and its return"
copies = ["claude/workflows/review-pipeline.js:171", "claude/agents/review-verifier.md:57", "claude/skills/review-method/references/verifying.md:89"]
home = "claude/agents/review-verifier.md"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "the preamble lines of a review agent's prompt, the ledger line and the schema of a batch's verdicts"
copies = ["claude/workflows/review-pipeline.js:140", "claude/workflows/review-pipeline.js:314", "claude/workflows/review-pipeline.js:324", "claude/workflows/review-pipeline.js:337", "claude/workflows/plan-review.js:117", "claude/workflows/plan-review.js:271", "claude/workflows/plan-review.js:291", "claude/workflows/plan-review.js:304"]
home = "scripts/shared-blocks.toml"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "the reproduction verdict words, and the shape of a reproduction return"
copies = ["claude/workflows/review-pipeline.js:105", "claude/workflows/review-pipeline.js:141", "claude/workflows/review-pipeline.js:174", "tomlctl/src/review/fields.rs:225"]
home = "tomlctl/src/review/fields.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "running commands through the verification agent: the command list, the outcome words and matching results to what was asked"
copies = ["claude/workflows/plan-review.js:221", "claude/workflows/plan-review.js:346", "claude/workflows/ui-directions.js:197", "claude/workflows/ui-directions.js:265"]
home = "scripts/shared-blocks.toml"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "what a note-writing agent's return amounts to: error, no-return, no-note, mismatch or ok, and the message for each"
copies = ["claude/workflows/plan-investigate.js:131", "claude/workflows/plan-prove.js:147", "claude/workflows/ui-judge.js:155"]
home = "scripts/shared-blocks.toml"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "whether a path is, or lies under, another, with slashes and letter case folded"
copies = ["claude/workflows/implement-milestone.js:366", "claude/workflows/implement-milestone.js:394", "claude/workflows/ui-directions.js:95", "claude/workflows/ui-directions.js:101", "tomlctl/src/plan/claims.rs:37"]
home = "scripts/shared-blocks.toml"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "the flags that name a surface's directions round, and the critique read command with its selected keys"
copies = ["claude/workflows/ui-directions.js:169", "claude/workflows/ui-directions.js:294", "claude/workflows/ui-directions.js:295", "claude/workflows/ui-directions.js:296"]
home = "claude/workflows/ui-directions.js"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "catching an agent's thrown error, written by hand in reproduce mode beside the shared caught"
copies = ["claude/workflows/review-pipeline.js:211", "claude/workflows/review-pipeline.js:241", "claude/workflows/review-pipeline.js:356"]
home = "claude/workflows/review-pipeline.js"
class = "passed-over"
shipped = true
older = true

[[duplicate]]
what = "small tests every script writes for itself: a plain object, a positive integer, a folder without its trailing slash"
copies = ["claude/workflows/implement-visual.js:128", "claude/workflows/ui-directions.js:89", "claude/workflows/implement-milestone.js:121", "claude/workflows/implement-milestone.js:149", "claude/workflows/implement-milestone.js:153", "claude/workflows/implement-visual.js:158", "claude/workflows/implement-visual.js:180", "claude/workflows/plan-prove.js:107", "claude/workflows/review-pipeline.js:118", "claude/workflows/plan-review.js:146", "claude/workflows/review-pipeline.js:138", "claude/workflows/ui-directions.js:165", "claude/workflows/ui-judge.js:73"]
home = "scripts/shared-blocks.toml"
class = "other"
shipped = true
older = true

[[duplicate]]
what = "how a workflow script is loaded and what parallel and pipeline do with a throw"
copies = ["pi/extensions/claude-compat/workflow-host.ts:17", "pi/extensions/claude-compat/workflow-host.ts:62", "pi/extensions/claude-compat/workflow-host.ts:74", "pi/extensions/claude-compat/workflow-host.ts:87", "claude/workflows/tests/load.mjs:13", "claude/workflows/tests/load.mjs:15", "claude/workflows/tests/harness.test.mjs:31", "claude/workflows/tests/harness.test.mjs:64"]
home = "pi/extensions/claude-compat/workflow-host.ts"
class = "other"
shipped = true
older = true
```

## Answer

Yes, 18, listed in the block with the most troublesome first: eight `differs`, seven `rule-twice`, one `passed-over`, two `other`.

- **Fix first**: the checker's `gone` rule. Its prompt is looser than its own procedure, so a finding whose text only moved can be recorded as fixed.
- **Next**: the milestone id. `plan milestone add` stores `v1.2`, and then every workflow that takes a milestone refuses to start.
- **Then**: `needs_files` drops a folder such as `tests/`, so a failed task is not widened.
- A script can import nothing, so the home of a rule that only scripts share is a block registered in `scripts/shared-blocks.toml`. That file is given as the home below wherever such a block is meant. The seven blocks there now are not reported: the pre-commit check keeps each one identical.
- Where a Rust rule and a script's rule must both exist, the Rust one is the home and the script should take its result from a command's output or from `args`.

## Records

- **Library/API or file**: claude/workflows/review-pipeline.js:205, `checkerReproducePrompt`
- **Source**: the line itself, against claude/agents/review-checker.md:64-66
- **Evidence-grade**: high
- **Finding**: the prompt says `gone` when the finding's `old` text is absent at its anchor; the agent's procedure says only when it occurs nowhere in the edit target.
- **Details**: The agent also needs `direction` to be `change` or `remove`, and an edit target that exists. By the prompt, text that moved a few lines counts as gone. The agent's copy is better: it is stricter and can be decided by a search. The prompt should give the ids, the tasks and the store, and say to judge as the Reproduce check says, as `verifierAsk` (line 76) already does.
- **Counter**: The checker always follows its own procedure over its prompt; no run was read to see which wins.
- **Impact on plan / report**: worth a fix before anything else here.

- **Library/API or file**: claude/workflows/review-pipeline.js:83, `MILESTONE_ID`, a shared block in five scripts
- **Source**: tomlctl/src/plan/milestone.rs:583, tomlctl/src/plan/gate/record.rs:861, tomlctl/src/plan/probes.rs:275; running `implement-milestone` under the test loader with milestone `v1.2` gave `does not match` and `no agent launched`
- **Evidence-grade**: high
- **Finding**: `needs-plan`: three rules for one id. The scripts take letters, digits and `-`; the gate and the probes also take `.` and `_`; the verb that creates the milestone refuses only a blank.
- **Details**: The scripts' rule is the better one, being the one every milestone has to pass. Its home is a check in `add`, which the gate and the probes then call. The script block stays as a guard on `args`. What to do with a stored id that already holds `.` or `_` has to be decided first.
- **Counter**: No milestone with such an id was looked for in the stored flows.
- **Impact on plan / report**: a refusal at creation replaces one after approval.

- **Library/API or file**: claude/workflows/implement-milestone.js:255, `repoRelative`
- **Source**: tomlctl/src/plan/claims.rs:19, `escapes`; running the script with `needs_files: ["tests/"]` gave `not a one-line repo-relative path` and an empty list
- **Evidence-grade**: high
- **Finding**: the script refuses an empty segment, so a trailing slash drops the whole list; `escapes` canonicalises the path first and takes it.
- **Details**: A `files` entry may be a folder, with or without the slash (claims.rs:4-6), and line 394 of this same script allows for one. `escapes` is better. The script should drop empty and `.` segments before testing for `..`. The test at claude/workflows/tests/harness.test.mjs:677 asserts that `src//a.rs` is refused and changes with it.
- **Counter**: The test shows the doubled slash was refused on purpose; it has no case for a trailing one.
- **Impact on plan / report**: a small edit to one script and its test.

- **Library/API or file**: claude/workflows/implement-visual.js:122, `cap`, and `collectEscalation` in the `workflow-escalation` block (claude/workflows/review-pipeline.js:64, and its seven other carriers)
- **Source**: `foldTo` at claude/workflows/review-pipeline.js:39, whose comment is "Cut by code point, so no surrogate pair splits"; a Node run of the escalation's cut over an emoji at the boundary gave a string that is not well formed
- **Evidence-grade**: high
- **Finding**: two of the three ways to cut a text can split a character, which the third was written to avoid.
- **Details**: `foldTo`'s cut is better. Split it from the folding of spaces, as one `cutTo(text, max, mark)` in the `workflow-base` block, and have all three call it. plan-review.js:442 also folds lines by hand where `foldTo` could be used once the length is its own step.
- **Counter**: Only a character outside the basic plane, exactly at the cut, shows it.
- **Impact on plan / report**: touches all eight scripts through their blocks.

- **Library/API or file**: claude/workflows/plan-review.js:194, `LEAD_SCHEMAS.audit`
- **Source**: claude/agents/plan-review-lead.md:125 and :143
- **Evidence-grade**: high
- **Finding**: the schema lets the audit return `plausible`, which the lead is told never to record.
- **Details**: The lead's rule is better. Take `plausible` out of the schema's list, so that a wrong return is refused where it is made.
- **Counter**: The lead already obeys its text, so no wrong value need ever have been returned.
- **Impact on plan / report**: one word.

- **Library/API or file**: claude/workflows/plan-investigate.js:18, `LENS_ID`
- **Source**: claude/skills/plan-engine/references/open-and-challenge.md:116, tomlctl/src/plan/authored.rs:97-103; running the script with lens `cold-read-a` launched it and returned `ok`
- **Evidence-grade**: high
- **Finding**: the page says a lens never takes `structure-challenge`, `cold-read-…` or `backlog-…`; the script takes them, and `authored.rs` then reads the note as another kind.
- **Details**: The page's rule is better, being the whole rule. The script is the home, since it refuses the launch; the page then needs only to name what is refused.
- **Counter**: The orchestrator that writes the lenses reads the page first.
- **Impact on plan / report**: one more test in `argProblems`.

- **Library/API or file**: claude/workflows/ui-judge.js:107, `notePath`, with `PAIR_NAME` (23) and `nameOf` (75); claude/workflows/ui-directions.js:168, `notePath`
- **Source**: tomlctl/src/plan/surface_round.rs:138, :178, :187; running `ui-judge` with `run_dir: "a//b"` and notes at `a/b/…` reported both readings as died
- **Evidence-grade**: high
- **Finding**: the scripts rebuild the paths tomlctl prints to the critic, and `ui-judge` builds another one when the folder holds a doubled slash.
- **Details**: The Rust copy is better, since it canonicalises and is what the critic is given. `ui-judge` can drop empty segments in `trimmed`. For `ui-directions`, `plan critique open` could print each reading's `note` beside its `args` (critique.rs:605), and the script would take it from there.
- **Counter**: The launching page always gives a clean path, and the `ui-directions` copy agrees today.
- **Impact on plan / report**: the second half changes a command's output.

- **Library/API or file**: claude/workflows/ui-directions.js:32, `TAKEN_NAME`
- **Source**: tomlctl/src/plan/surface_round.rs:151, tomlctl/src/plan/critique.rs:230, claude/skills/plan-engine/references/ui-directions.md:113
- **Evidence-grade**: high
- **Finding**: the script and the page refuse `reading` and every `reading-…`; tomlctl leaves out only `today` and `reading-<number>`.
- **Details**: The script's rule is the better one, being easier to say. `is_reading` is the home and can take the wider rule. The script's copy stays as a guard, since a script cannot call it.
- **Counter**: A name the script refuses never becomes a folder, so the gap shows only for one made by hand.
- **Impact on plan / report**: low; no wrong result was found.

- **Library/API or file**: claude/workflows/review-pipeline.js:171, `reproducePrompt`
- **Source**: claude/agents/review-verifier.md:57-61, claude/skills/review-method/references/verifying.md:89-92
- **Evidence-grade**: high
- **Finding**: the prompt gives again the projection, the three verdicts, the eight keys, the payload's name and the return that the agent's own procedure gives.
- **Details**: They agree today, but this is how the checker's copy came to differ. The agent's copy is better: it says what to do when the check is out of reach. The prompt should keep the ids, the unit and the store; verifying.md should keep its examples.
- **Counter**: The prompt repeats it on purpose; no comment or commit subject seen says so.
- **Impact on plan / report**: goes with the first record, in the same function pair.

- **Library/API or file**: claude/workflows/plan-review.js:271, `reverifyPrompt`, and claude/workflows/review-pipeline.js:337, `verifierPrompt`
- **Source**: both functions, `preambleLines` (review-pipeline.js:314), `batchSchema` (review-pipeline.js:324, plan-review.js:291) and the ledger line (review-pipeline.js:140, plan-review.js:117)
- **Evidence-grade**: high
- **Finding**: one prompt for one agent is put together in two scripts, along with its batch schema and its ledger line.
- **Details**: `preambleLines` is better: it covers the runs with no ledger line and no pack. Its home is the `workflow-review-args` block, which already holds the last paragraph of the same prompt; the surveyor prompt at plan-review.js:304 can open with it too.
- **Counter**: The two agree today.
- **Impact on plan / report**: two scripts and one block.

- **Library/API or file**: claude/workflows/review-pipeline.js:105, `REPRODUCE_VERDICTS`, with the schemas at 141 and 174
- **Source**: tomlctl/src/review/fields.rs:225, `ReproduceVerdict`
- **Evidence-grade**: high
- **Finding**: the words are the store's, and are written again here; the two schemas differ only in `task` and in the words allowed.
- **Details**: The Rust list is better, since a row is refused by it. The cell and verdict schemas already come in `args` from `tomlctl review schema`; a target for a reproduction would do the same. Until then, one function in the script can build both schemas.
- **Counter**: Three words that never change are cheaper written twice than fetched.
- **Impact on plan / report**: joining the two schemas is small; the new target is not.

- **Library/API or file**: claude/workflows/ui-directions.js:265, `runPerSurface`, and claude/workflows/plan-review.js:346
- **Source**: both, with the schemas at ui-directions.js:197 and plan-review.js:221; claude/agents/verification.md:3
- **Evidence-grade**: high
- **Finding**: both write the `commands:` list, the outcome words and the matching of results to keys.
- **Details**: Each half is better in one script: `runPerSurface` returns one result or error per key, and plan-review reports a key it did not ask for or got twice, which the other passes over. A shared block for the prompt, the schema and the matching would keep both.
- **Counter**: What is asked back differs, a log path in one and the output in the other, so that field and the time limit stay with each script.
- **Impact on plan / report**: a new block with two carriers.

- **Library/API or file**: claude/workflows/plan-investigate.js:131 and claude/workflows/plan-prove.js:147, both `toEntry`
- **Source**: both functions; `problemWith` at claude/workflows/ui-judge.js:155 asks the same questions
- **Evidence-grade**: high
- **Finding**: the same five outcomes, in the same order with the same messages, are worked out twice, and a third time in other words.
- **Details**: Neither of the two is better. A function beside `noteFault` in the `workflow-names-note` block could return the status and the reason, leaving each script its own fields and its lens id test.
- **Counter**: `implement-milestone` and `implement-visual` keep the agent's own status when a note is missing, so they are no copy and stay out.
- **Impact on plan / report**: shortens three scripts.

- **Library/API or file**: claude/workflows/implement-milestone.js:366 and :394, `fileKey` and `isOwn`; claude/workflows/ui-directions.js:95 and :101, `folded` and `isWithin`
- **Source**: the lines themselves; tomlctl/src/plan/claims.rs:37 and :48, `owns` and `owns_folded`
- **Evidence-grade**: high
- **Finding**: both scripts fold a path and ask whether it lies under another.
- **Details**: `folded` with `isWithin` is better: it also joins doubled slashes and both spellings of a Windows drive. Move the pair into a block of two carriers.
- **Counter**: The drive spelling is of no use for a repository path, though it does no harm there except to a top folder with a name of one letter.
- **Impact on plan / report**: needs that one case settled first.

- **Library/API or file**: claude/workflows/ui-directions.js:295 and :296, `readCommand` and `readPartialCommand`
- **Source**: lines 169 and 294-296
- **Evidence-grade**: high
- **Finding**: the two read commands differ only by `--partial`, and the round's flags are written four times.
- **Details**: One `roundFlags(id)` serves all four. The read command can take the extra flag as a text, which both its callers pass.
- **Counter**: None found; the lines are beside each other, so a change is unlikely to miss one.
- **Impact on plan / report**: a few lines in one file.

- **Library/API or file**: claude/workflows/review-pipeline.js:211 and :241, `runUnit` and `runCheckerBatch`
- **Source**: `caught` at line 356 of the same file
- **Evidence-grade**: high
- **Finding**: both write out the `try` and the error text that `caught` holds.
- **Details**: `caught` is better, being the shared one. It is defined below the reproduce branch, which returns before reaching it, so the block has to move above line 103.
- **Counter**: The block's place in the file does not matter to the shared-block check, which compares its text only.
- **Impact on plan / report**: one file.

- **Library/API or file**: claude/workflows/ui-directions.js:89, `isObject`, and the small tests listed in the block
- **Source**: the lines listed there
- **Evidence-grade**: high
- **Finding**: `isObject` is written twice, letter for letter; the positive integer and trailing slash tests are written out in place.
- **Details**: `isId` (implement-milestone.js:121) is the better integer test, since it has a name. All three fit the `workflow-base` block. ui-judge.js:73 strips `/` only, which is right there, since its paths hold no `\`.
- **Counter**: A block with eight carriers grows each script by lines that some of them do not use.
- **Impact on plan / report**: worth it only while the block is open for the cutting rule.

- **Library/API or file**: claude/workflows/tests/load.mjs:13 and claude/workflows/tests/harness.test.mjs:64
- **Source**: pi/extensions/claude-compat/workflow-host.ts:17, :62, :74 and :87
- **Evidence-grade**: medium
- **Finding**: the test loader and its stubs hold the same list of globals, the same strip of `meta` and the same `parallel` and `pipeline` as the pi host.
- **Details**: The host's copy is better: it is the one that ships, and it also names a stray `import`. The tests could import `compile`, `settle` and the two functions from it, if they were exported.
- **Counter**: The tests state the runtime's rules on their own on purpose, and the host's comment points to them; the two agree, so leaving them is sound.
- **Impact on plan / report**: no change needed.

Coverage: read in full, the eight scripts, claude/workflows/tests/load.mjs, the rules on shared code, agent-waves.md and the pi host; read in part, the four test files, the agents the scripts start, and the Rust modules named above. Checks run: the shared-block check (passed), `node` runs of three scripts under the test loader with stub agents, and `tomlctl owners list`, `plan duplicates` and `backlog list`, which held no open record of these. Ruled out: the seven registered blocks, kept identical by the check; the fallback prompts and routing table of agent-waves.md, a stated second route that agrees; the wave, seat and batch limits, which agree with the engine's pages; the slug pattern, whose copies agree across languages; `pathProblem`, `isPlainPath` and `repoRelative` as one rule, since each accepts a different kind of path; `LENS_ID` and `BASELINE_KEY`, alike only by chance; test set-up that agrees with itself.
