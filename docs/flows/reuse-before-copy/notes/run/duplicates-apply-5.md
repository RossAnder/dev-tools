Verdict: Three duplicates touch this change; two already differ, the first being the test at `tomlctl/src/plan/commit_paths.rs:91` that a milestone's rows are all stamped, which `Store::milestone_committed` at `tomlctl/src/tasks/schema.rs:673` already answers more strictly.

```toml sources
read_at = "7bb52ad6aaffb4adc24d1ff60dfae10e8c6d3017"
dirty = [
    "claude/skills/implement-engine/references/finish.md",
    "claude/skills/tomlctl/references/plan-engine.md",
    "claude/skills/tomlctl/references/plan-task-check.md",
    "tomlctl/src/flow/tracking.rs",
    "tomlctl/src/gate/runner/mod.rs",
    "tomlctl/src/migrate_support.rs",
    "tomlctl/src/plan/commit_paths.rs",
    "tomlctl/src/plan/holders.rs",
]

[[source]]
path = "tomlctl/src/plan/commit_paths.rs"
line = 91
claim = "landed, new: every row of the milestone has a commit, whatever its status"

[[source]]
path = "tomlctl/src/tasks/schema.rs"
line = 673
claim = "milestone_committed: the milestone holds rows and every one is done with a commit"

[[source]]
path = "tomlctl/src/tasks/update.rs"
line = 1366
claim = "the commit field is assigned with no test of the row's status"

[[source]]
path = "tomlctl/src/gate/runner/mod.rs"
line = 580
claim = "log_paths, changed: once a rustc error is located, only the errors' own locations count among rustc's"

[[source]]
path = "tomlctl/src/plan/gate/record.rs"
line = 451
claim = "the base skip mark reads the same paths from parse_log"

[[source]]
path = "claude/skills/tomlctl/references/plan-task-check.md"
line = 80
claim = "states the new rule on which rustc locations count"

[[source]]
path = "claude/skills/tomlctl/references/plan-run.md"
line = 118
claim = "says every repo path the log names at a line must be new, without the new rule"

[[source]]
path = "claude/skills/implement-engine/references/gate-fix.md"
line = 30
claim = "says the same in short: every repo path its log names is new"

[[source]]
path = "claude/skills/tomlctl/references/plan-engine.md"
line = 452
claim = "states what both commit lists hold, the pairing both ways included"

[[source]]
path = "claude/skills/implement-engine/references/finish.md"
line = 31
claim = "states what the work list holds, the pairing one way only"

[[source]]
path = "claude/skills/implement-engine/references/finish.md"
line = 124
claim = "states what the flow list holds, and when a held pair is in it"

[[source]]
path = "tomlctl/src/integrity.rs"
line = 46
claim = "sidecar_name, the one builder of a sidecar's name, which other_half calls"

[[source]]
path = "tomlctl/src/layout.rs"
line = 137
claim = "tests whether a file name is a store or its sidecar; it derives no other path"

[[source]]
path = "tomlctl/src/plan/holders.rs"
line = 77
claim = "DECLARED_CONFIGS spells three config paths; not touched by this change"

[[source]]
path = "tomlctl/src/migrate_support.rs"
line = 259
claim = "read_settings, of which this change moved only the path"

[[source]]
path = "tomlctl/src/flow/tracking.rs"
line = 436
claim = "legacy_tracked, of which this change moved only the path"

[[source]]
path = "docs/flows/reuse-before-copy/notes/run/survey-tomlctl-src-plan.md"
line = 526
claim = "the survey of tomlctl/src/plan already names DECLARED_CONFIGS as a copy"
```

```toml duplicates
[[duplicate]]
what = "Whether every row of a milestone carries its commit"
copies = ["tomlctl/src/plan/commit_paths.rs:91", "tomlctl/src/tasks/schema.rs:673"]
home = "tomlctl/src/tasks/schema.rs"
class = "differs"
shipped = true
older = true

[[duplicate]]
what = "Which paths in a failed command's log count as the ones it names"
copies = ["claude/skills/tomlctl/references/plan-task-check.md:80", "claude/skills/tomlctl/references/plan-run.md:118", "claude/skills/implement-engine/references/gate-fix.md:30"]
home = "claude/skills/tomlctl/references/plan-task-check.md"
class = "differs"
shipped = false
older = true

[[duplicate]]
what = "What the work and flow commit lists hold, with the rule that keeps a store and its sidecar together"
copies = ["claude/skills/tomlctl/references/plan-engine.md:452", "claude/skills/implement-engine/references/finish.md:31", "claude/skills/implement-engine/references/finish.md:124"]
home = "claude/skills/tomlctl/references/plan-engine.md"
class = "other"
shipped = false
older = true
```

## Answer

1. **Milestone committed.** `commit_paths.rs:91-95` tests the rows itself. `Store::milestone_committed` (`schema.rs:673-680`) is the better copy: it also wants each row `done` and at least one row. Replace the new code with a call to it.
2. **Paths a failed log names.** The code has one version, `log_paths`, but three pages describe it, and only `plan-task-check.md:80-83` has the new rule. It is the better copy; `plan-run.md:118` and `gate-fix.md:30` should link to it.
3. **What the commit lists hold.** `plan-engine.md:452` and `finish.md:31,124` both tell it in full, and this change had to edit both. `plan-engine.md` is the better copy; `finish.md` should keep only what the reader does with the lists.

The other places named are no duplicates of this change. `other_half` is the only code that goes from a sidecar back to its store, and it calls `sidecar_name`. No other code reads rustc diagnostics. The two settings readers and `DECLARED_CONFIGS` are older code whose copying this change did not write; see the coverage line.

## Findings

- **Library/API or file**: `tomlctl/src/plan/commit_paths.rs:91` `run` (`landed`); `tomlctl/src/tasks/schema.rs:673` `Store::milestone_committed`
- **Source**: both bodies; `tomlctl/src/tasks/update.rs:1366`, where the `commit` field is assigned; owner entry O100, "whether a task row or milestone is committed", which names `schema.rs`
- **Evidence-grade**: high
- **Finding**: The new `landed` repeats `milestone_committed` in a weaker form; call `tasks.milestone_committed(&milestone)` instead.
- **Details**: `landed` filters the rows by milestone and tests `TaskRow::has_commit`. The older one tests `is_committed`, which is `done` and `has_commit`, and refuses a milestone with no rows. They part on a row that keeps its stamp but is no longer `done`: `landed` stays true, so a held store with its sidecar is put in the flow list as well as the work list. The fix touches `commit_paths.rs` only, and drops its `TaskRow` import.
- **Counter**: No normal engine step was found that takes a stamped row out of `done`, so the difference may never show; the repeat stands either way.
- **Instances**: `next.rs:349` tests `!row.has_commit()` over rows it has already found all `done`, and `next.rs:158` lists the ids of unstamped rows; neither is a copy. `milestones.rs:235`, `check.rs:1395`, `check/surfaces.rs:180` and `milestone.rs:572` already call the helper. Swept `has_commit` and `milestone_committed` over `tomlctl/src` and `glimpse/src`; complete.
- **Impact on plan / report**: fix row; file `tomlctl/src/plan/commit_paths.rs`.

- **Library/API or file**: `claude/skills/tomlctl/references/plan-task-check.md:80`; `claude/skills/tomlctl/references/plan-run.md:118`; `claude/skills/implement-engine/references/gate-fix.md:30`
- **Source**: the three passages; `tomlctl/src/gate/runner/mod.rs:580` `log_paths`; `tomlctl/src/plan/gate/record.rs:451`, which reads the same paths
- **Evidence-grade**: high
- **Finding**: Two pages still say every path the log names must be new for `base = "skip"`, which the change to `log_paths` made untrue for rustc output; link both to the rule in `plan-task-check.md`.
- **Details**: With an error in a new file and a note pointing into an old one, the record now marks the command `base = "skip"`, while `plan-run.md` tells its reader the old path prevents that. The worker of task 250 reported the `plan-run.md` half. The doc comments at `record.rs:421` and `tomlctl/src/plan/schema.rs:686` say "names only repo paths new there" and stay right if "names" is read as `LogFacts::paths`.
- **Counter**: `gate-fix.md` is a summary and could be left short, if `plan-run.md`, which it paraphrases, is corrected.
- **Instances**: the three passages above. The plan-worker agents only say that a `noise` check failed on files other rows hold, which is still true. `plan-store.md:393` already links to `plan-run.md`. Swept `noise`, `"skip"` and `repo paths` over `claude/` and `tomlctl/src`; complete.
- **Impact on plan / report**: fix row; files `plan-run.md` and `gate-fix.md`.

- **Library/API or file**: `claude/skills/tomlctl/references/plan-engine.md:452`; `claude/skills/implement-engine/references/finish.md:31` and `:124`
- **Source**: the passages, against `Work::of` and `flow_scope` in `tomlctl/src/plan/commit_paths.rs`
- **Evidence-grade**: high
- **Finding**: The contents of both commit lists are written out twice, and this change extended both copies.
- **Details**: `plan-engine.md` is the fuller and more exact copy. It says a held sidecar also brings its changed store, and that the flow list leaves out whatever the work list prints. `finish.md` gives only the first direction, and says a path a row's `files` hold is left out, which does not cover the half that pairing brought in. `finish.md` should keep its staging steps, the `docs/references/` and `ignored` handling and the timing of the report, and link for the rest.
- **Counter**: `finish.md` is read while committing, so a short summary there may be wanted; it need not list every store.
- **Instances**: the module header of `commit_paths.rs` is a summary for a reader of the code and says nothing different, so it is not counted.
- **Impact on plan / report**: a cleanup, not a fault; file `finish.md`.

Coverage: read the whole change; read in full `commit_paths.rs`, and in part `holders.rs`, `claims.rs`, `lane.rs`, `layout.rs`, `migrate_support.rs`, `tracking.rs`, `json.rs`, `next.rs`, `emit.rs`, `drift.rs`, `milestones.rs`, `schema.rs`, `record.rs`, `runner/mod.rs`, `task_check.rs`, `run_dir.rs`, `run_list.rs` and the prose named above; read `.claude/gates.toml` and the step table of `scripts/gate-stamp.sh`; no listed file was untracked. Checks run: the diff, the owner list and text sweeps; no build or test. Ruled out: `layout.rs:137` and `holders.rs:100`, which only recognise a sidecar; the `[sidecar_name(&s), s]` pairs in `commit_paths.rs`, `claims.rs` and `lane.rs`, older one-line uses of the helper; `read_settings` beside `legacy_tracked`, older code of which only the path changed, where one reports a bad file and the other reads it as false by its doc comment; `read_settings` beside `json.rs:220` `read_json_file`, already recorded as F358; `DECLARED_CONFIGS`, which spells the `CONFIG` constants of `ui_capture.rs`, `generated.rs` and `gates_config.rs` but which this change left alone and the survey note already names; `SETTINGS_FILES`, whose second path has no other spelling in shipped code; `FINISH_OUTCOMES`, now built from `RunOutcome`; the xtask entry in `.claude/gates.toml`, which no other entry or step holds; the rustc sample logs in the tests of `runner/mod.rs` and `task_check.rs`, which test two layers; and the two-row store in the new `plan_commit_paths.rs` test, whose data differs from `fixture`'s.
