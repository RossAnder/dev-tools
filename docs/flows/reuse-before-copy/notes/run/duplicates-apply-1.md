Verdict: Six duplicates: `tomlctl/src/plan/emit.rs:1059-1064` writes again the query `next.rs:514-521` holds for which reproduce runs checked a milestone, and `emit.rs:1057` passes over `implement_step`; two rules in the engine's prose stand in places that disagree (a survey agent that returned no note, and what `beside` means); two more are agreeing prose.

```toml sources
read_at = "5b7f356a12382cdcdc1847c30671a73a45c3d1b9"
dirty = [
  "claude/skills/implement-engine/references/apply-rows.md",
  "claude/skills/implement-engine/references/area-cleanup.md",
  "claude/skills/implement-engine/references/duplicate-check.md",
  "claude/skills/implement-engine/references/reentry.md",
  "claude/skills/implement-engine/references/run-milestone.md",
  "claude/skills/tomlctl/references/owners.md",
  "claude/skills/tomlctl/references/plan-engine.md",
  "claude/skills/tomlctl/references/plan-next.md",
  "claude/skills/tomlctl/references/plan-store.md",
  "claude/skills/tomlctl/references/plan.md",
  "tomlctl/src/cli/types/plan.rs",
  "tomlctl/src/plan/emit.rs",
  "tomlctl/src/plan/next.rs",
  "tomlctl/src/plan/run_duplicates.rs",
]

[[source]]
path = "tomlctl/src/plan/emit.rs"
line = 1059
claim = "dispatched_files picks the finished reproduce runs of the milestone and takes the latest start; line 1057 spells the implement step by hand"

[[source]]
path = "tomlctl/src/plan/next.rs"
line = 514
claim = "reproduce_ran_since picks the same runs and asks whether one started after a time"

[[source]]
path = "tomlctl/src/plan/checkpoint.rs"
line = 188
claim = "implement_step builds the implement step name; line 195 first_launch is a like query over a milestone's runs"

[[source]]
path = "claude/skills/implement-engine/references/area-cleanup.md"
line = 45
claim = "A survey agent that returned no whole note is dispatched once more under the same run, then the run is closed; line 257 says it again"

[[source]]
path = "claude/skills/implement-engine/references/run-milestone.md"
line = 75
claim = "The pick gives the same retry rule, pointing at area-cleanup.md"

[[source]]
path = "claude/skills/implement-engine/references/reentry.md"
line = 70
claim = "With no note and the agent gone, the run is abandoned, which makes the folder due again"

[[source]]
path = "claude/skills/tomlctl/references/plan-next.md"
line = 38
claim = "beside is now listed with step reproduce or settle, as the checks to settle together"

[[source]]
path = "tomlctl/README.md"
line = 610
claim = "The README still calls beside the checks that can run at once with step"

[[source]]
path = "claude/skills/implement-engine/references/duplicate-check.md"
line = 5
claim = "The page's entry line explains beside for the reproduce check alone"

[[source]]
path = "claude/skills/implement-engine/SKILL.md"
line = 63
claim = "The step table ties beside to the reproduce check's first launch"

[[source]]
path = "claude/skills/tomlctl/references/plan-engine.md"
line = 352
claim = "The full rule of --since-launch"

[[source]]
path = "claude/skills/tomlctl/references/plan-store.md"
line = 326
claim = "The --since-launch window stated again under the run's tasks key"

[[source]]
path = "claude/skills/implement-engine/references/apply-rows.md"
line = 79
claim = "The --since-launch rule stated again in the engine"

[[source]]
path = "tomlctl/src/cli/types/plan.rs"
line = 1672
claim = "The --since-launch rule in the flag's help"

[[source]]
path = "claude/skills/tomlctl/references/owners.md"
line = 119
claim = "Which recorded owners a worker is shown and in what order"

[[source]]
path = "claude/skills/tomlctl/references/plan.md"
line = 365
claim = "The same order and limit stated again"

[[source]]
path = "tomlctl/src/plan/run_look.rs"
line = 316
claim = "check_keys, the shared refusal of an unknown key, which run_duplicates.rs calls"

[[source]]
path = "tomlctl/src/plan/request.rs"
line = 421
claim = "A second body of check_keys, outside this change"

[[source]]
path = "tomlctl/src/plan/records.rs"
line = 90
claim = "A third body of check_keys, outside this change"

[[source]]
path = "tomlctl/src/plan/gate/record.rs"
line = 1512
claim = "A fourth body of check_keys, outside this change"
```

```toml duplicates
[[duplicate]]
what = "Which reproduce runs of a milestone count as having checked it: the step name, finished and not abandoned, read by their start time"
copies = ["tomlctl/src/plan/emit.rs:1058", "tomlctl/src/plan/next.rs:514"]
home = "tomlctl/src/plan/checkpoint.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "The run step name that launches a milestone's tasks, spelled by hand where implement_step builds it"
copies = ["tomlctl/src/plan/emit.rs:1057", "tomlctl/src/plan/checkpoint.rs:188"]
home = "tomlctl/src/plan/checkpoint.rs"
class = "passed-over"
shipped = true
older = true

[[duplicate]]
what = "What to do when this session's survey agent returned without a whole note: one more dispatch under the same run, or abandon the run"
copies = ["claude/skills/implement-engine/references/area-cleanup.md:45", "claude/skills/implement-engine/references/area-cleanup.md:257", "claude/skills/implement-engine/references/run-milestone.md:75", "claude/skills/implement-engine/references/reentry.md:70"]
home = "claude/skills/implement-engine/references/area-cleanup.md"
class = "differs"
shipped = false
older = true

[[duplicate]]
what = "What `beside` of `plan next` means and with which steps it is listed"
copies = ["claude/skills/tomlctl/references/plan-next.md:38", "tomlctl/README.md:610", "claude/skills/implement-engine/references/duplicate-check.md:5", "claude/skills/implement-engine/SKILL.md:63"]
home = "claude/skills/tomlctl/references/plan-next.md"
class = "differs"
shipped = false
older = true

[[duplicate]]
what = "Which launches `reproduce-units --since-launch` counts"
copies = ["claude/skills/tomlctl/references/plan-engine.md:352", "claude/skills/tomlctl/references/plan-store.md:326", "claude/skills/implement-engine/references/apply-rows.md:79", "tomlctl/src/cli/types/plan.rs:1672"]
home = "claude/skills/tomlctl/references/plan-engine.md"
class = "other"
shipped = false
older = true

[[duplicate]]
what = "Which recorded owners a worker's view shows, how many and in what order"
copies = ["claude/skills/tomlctl/references/owners.md:119", "claude/skills/tomlctl/references/plan.md:365"]
home = "claude/skills/tomlctl/references/owners.md"
class = "other"
shipped = false
older = true
```

## Answer

1. **Reproduce runs that checked a milestone** (`rule-twice`). `emit.rs` and `next.rs` select the same runs. The better form is `emit.rs`'s, the latest start, since `next.rs`'s question is that value compared with a time. Keep `next.rs`'s comment on abandoned runs. Home: `checkpoint.rs`, beside `first_launch`.
2. **The implement step name** (`passed-over`). `emit.rs:1057` can call `checkpoint::implement_step` as it stands. It shares a file with 1, so one row fixes both.
3. **A survey agent that returned no note** (`differs`). `area-cleanup.md` and `run-milestone.md` allow one more try, then close the run for good. `reentry.md` abandons it, which makes the folder due again. `area-cleanup.md` is the better, since it ends after two tries.
4. **The meaning of `beside`** (`differs`). The change lists it with `settle` too, but three older lines still describe only the reproduce check or "can run at once". `plan-next.md` is right.
5. **`--since-launch`** and 6. **the order of recorded owners** (`other`). The copies agree. The fuller texts are `plan-engine.md` and `owners.md`.

`check_keys` has four bodies, but this change wrote none of them, so it is not in the block.

## Findings

- **Library/API or file**: `tomlctl/src/plan/emit.rs:1058`, `dispatched_files`; `tomlctl/src/plan/next.rs:514`, `reproduce_ran_since`
- **Source**: both functions read in full; `rg -n 'reproduce:' tomlctl/src/plan tomlctl/src/review`
- **Evidence-grade**: high
- **Finding**: One rule, which reproduce runs count as a check, is written in two shipped functions; give it one helper.
- **Details**: Both match `reproduce:<milestone>` and `RunState::Finished`, with any outcome, and read `instant(&run.started)`. `emit.rs` takes the maximum and `next.rs` asks whether any is later than `since`, which is the same as the maximum being later. A helper returning the latest start as `Option<Timestamp>` serves both. Files: `emit.rs`, `next.rs`, `checkpoint.rs`.
- **Counter**: Wrong if one caller should one day count a failed check and the other should not; neither reads the outcome today.
- **Instances**: `emit.rs:dispatched_files`, `next.rs:reproduce_ran_since`; sweeps `reproduce:` and `RunState::(Skipped|Finished)`; complete
- **Impact on plan / report**: one fix row

- **Library/API or file**: `tomlctl/src/plan/emit.rs:1057`, `dispatched_files`
- **Source**: `rg -n 'implement_step|"implement:' tomlctl/src`
- **Evidence-grade**: high
- **Finding**: The line builds the step name by hand where `checkpoint::implement_step` does; call it.
- **Details**: `implement_step` is `pub(super)` in `plan::checkpoint`, and `next.rs:17` and `duplicates.rs:14` import it already. The literal was in `dispatched_files` before this change, which rewrote the line. The prefix also stands as a constant or literal in `lane.rs`, `request.rs`, `run_notes.rs`, `run_report.rs`, `progress.rs`, `records.rs` and `mod.rs`; the change touched none of those.
- **Counter**: Wrong if `emit.rs` could not import from `checkpoint.rs`; both are modules of `plan`.
- **Impact on plan / report**: joins the row above

- **Library/API or file**: `claude/skills/implement-engine/references/reentry.md:70`, "An open survey"
- **Source**: `area-cleanup.md:45`, `area-cleanup.md:257`, `run-milestone.md:75`, `reentry.md:68-74`
- **Evidence-grade**: high
- **Finding**: Four places say what follows a survey agent that returned no whole note, and `reentry.md` says the opposite of the others.
- **Details**: `reentry.md:69` leaves the run only while this session's agent has not returned, so a returned one falls to line 70 and is abandoned. The change made `area-cleanup.md` hold the second dispatch for the next pick, so a second invocation in one session can meet exactly this state. The fix is to `reentry.md`: leave such a run for the pick, by `area-cleanup.md`, section 2, and keep abandoning for another session's.
- **Counter**: Wrong if `/implement` can never be started again in the session whose survey agent has returned.
- **Instances**: the four lines above; sweeps `No such note`, `dispatch once more`, `has returned`; complete within the implement engine
- **Impact on plan / report**: one fix row in prose

- **Library/API or file**: `claude/skills/tomlctl/references/plan-next.md:38`, `beside`
- **Source**: `tomlctl/src/plan/next.rs:108`; `rg -n 'beside' claude/skills tomlctl/README.md`
- **Evidence-grade**: medium
- **Finding**: The change widened `beside` to the `settle` step but left three older descriptions of it as they were.
- **Details**: `tomlctl/README.md:610` says the checks "can run at once with `step`". `duplicate-check.md:5` and `SKILL.md:63` speak of the reproduce check alone, while `duplicate-check.md:164` and `reentry.md:26` cover `settle`. Have the three say "settled together with `step`", or point at `plan-next.md`. `README.md` and `SKILL.md` are outside the change's files.
- **Counter**: Wrong if the three lines are read as examples rather than as the definition; no procedure step breaks on them.
- **Impact on plan / report**: one small prose fix

- **Library/API or file**: `tomlctl/src/plan/run_look.rs:316`, `check_keys`
- **Source**: the four bodies read; `rg -n 'fn check_keys' tomlctl/src`
- **Evidence-grade**: high
- **Finding**: Four bodies of the unknown-key refusal exist, but this change adds none and calls the shared one.
- **Details**: `request.rs:421` and `gate/record.rs:1512` match `run_look.rs:316` but for the refusal helper they call; `records.rs:90` takes a line number instead of a place. `run_duplicates.rs` imports `run_look`'s.
- **Counter**: Wrong if the check is meant to cover copies the change only sits beside.
- **Impact on plan / report**: no fix row; a backlog item if wanted, as a backlog search for `check_keys` found none

Coverage: the whole diff of the listed files was read; none of them is untracked. The functions around each code hunk, `shared-code.md`, `area-cleanup.md`, and the relevant parts of `reentry.md`, `cleanup.md` and `duplicate-check.md` were read too. `tomlctl owners list` ran over the changed files, and its output was read in part. No build or test was run. Ruled out: the plan-worker lite and deep texts (one shared block, kept equal by the verifier), and the helper-question exception inside them (agreeing text at each point of use); `shared_folders` in `concern_owners.rs:125` against `common_dir` in `review/cells/slicing.rs:8` (the same iterator idiom, but a depth against a directory, and joining them is no shorter); `folder_of` in `run_duplicates.rs` against the one in `review/bounds.rs` (one cleans a given folder, the other finds a file's folder); the single-key loops and `line N:` messages in `run_duplicates.rs` (a way to list every fault, not a rule); `milestone_refs`, `is_lens_concern` and `precedent::entry` (the change folds copies into them, and no full copy is left); the open-run rule in `open-and-challenge.md` (now a pointer); the `instances` or `fix_files` wording twice in `duplication.md`; and fixtures that agree, such as `gate_round` in `plan_duplicates.rs:702` beside the inline rows at line 581.
