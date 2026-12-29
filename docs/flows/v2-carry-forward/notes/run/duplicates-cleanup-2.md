Verdict: four duplicates are left: a second `git check-ignore` reader (tomlctl/src/gates_config.rs:240), the failure handling of a git run fed on stdin (tomlctl/src/git_stdin.rs:181 and three others, one behaving differently), one sentence on abandoned runs written twice, and test literals of `ReadIntegrityArgs::unverified()`

```toml sources
read_at = "1a71294bf8ba3528ae2ef0f78e961b6da80d0571"
dirty = ["tomlctl/src/gate/base.rs", "tomlctl/src/git_stdin.rs", "tomlctl/src/plan/duplicates.rs", "tomlctl/src/plan/next.rs", "tomlctl/src/plan/schema.rs", "tomlctl/src/review/store.rs", "tomlctl/src/review/survey.rs"]

[[source]]
path = "tomlctl/src/git_stdin.rs"
line = 166
claim = "the new `check_ignore`: one check-ignore run, exits 0 and 1 accepted, the status read before the write"

[[source]]
path = "tomlctl/src/gates_config.rs"
line = 240
claim = "`ignored` runs check-ignore for one path and reads its exits itself"

[[source]]
path = "tomlctl/src/flow/tracking.rs"
line = 419
claim = "`remove_cached` reads the write's failure before git's status"

[[source]]
path = "tomlctl/src/review/survey.rs"
line = 602
claim = "a fed git run that reads the status before the write"

[[source]]
path = "tomlctl/src/gate/base.rs"
line = 810
claim = "`git_fed` drops the write's failure and leaves the status to its caller"

[[source]]
path = "tomlctl/src/plan/schema.rs"
line = 535
claim = "the new `ran_or_is_running` says why an abandoned run is left out"

[[source]]
path = "tomlctl/src/plan/duplicates.rs"
line = 191
claim = "the doc of `fix_time` says the same"

[[source]]
path = "tomlctl/src/cli/types/shared.rs"
line = 153
claim = "`ReadIntegrityArgs::unverified`, the home of a read with neither check"

[[source]]
path = "tomlctl/src/plan/next.rs"
line = 674
claim = "a test writes the unverified read out by hand"

[[source]]
path = "tomlctl/src/review/store.rs"
line = 2198
claim = "a test writes the unverified read out by hand, and again at line 2230"

[[source]]
path = "tomlctl/src/backlog/query.rs"
line = 901
claim = "a test writes the unverified read out by hand"

[[source]]
path = "tomlctl/src/backlog/cluster.rs"
line = 579
claim = "a test helper writes the unverified read out by hand"

[[source]]
path = "tomlctl/src/backlog/check.rs"
line = 697
claim = "a test helper writes the unverified read out by hand"

[[source]]
path = "tomlctl/src/tasks/snapshot.rs"
line = 432
claim = "a test helper writes the unverified read out by hand"
```

```toml duplicates
[[duplicate]]
what = "how a git run fed on stdin fails: not started, a refused status with git's stderr, a write cut short, and which of the last two is reported"
copies = ["tomlctl/src/git_stdin.rs:181", "tomlctl/src/flow/tracking.rs:404", "tomlctl/src/review/survey.rs:602", "tomlctl/src/gate/base.rs:810"]
home = "tomlctl/src/git_stdin.rs"
class = "differs"
shipped = true
older = true
own = true

[[duplicate]]
what = "asking `git check-ignore` whether a path is ignored, exit 1 read as no and any other failure as an error"
copies = ["tomlctl/src/git_stdin.rs:166", "tomlctl/src/gates_config.rs:240"]
home = "tomlctl/src/git_stdin.rs"
class = "rule-twice"
shipped = true
older = true
own = true

[[duplicate]]
what = "why an abandoned run is left out: its finish is when it was given up, not when its work stopped"
copies = ["tomlctl/src/plan/schema.rs:535", "tomlctl/src/plan/duplicates.rs:191"]
home = "tomlctl/src/plan/schema.rs"
class = "other"
shipped = false
older = true
own = true

[[duplicate]]
what = "the read arguments with neither integrity check, written out in tests instead of `ReadIntegrityArgs::unverified()`"
copies = ["tomlctl/src/cli/types/shared.rs:153", "tomlctl/src/plan/next.rs:674", "tomlctl/src/review/store.rs:2198", "tomlctl/src/review/store.rs:2230", "tomlctl/src/backlog/query.rs:901", "tomlctl/src/backlog/cluster.rs:579", "tomlctl/src/backlog/check.rs:697", "tomlctl/src/tasks/snapshot.rs:432"]
home = "tomlctl/src/cli/types/shared.rs"
class = "other"
shipped = false
older = true
own = false
```

## Answer

1. **Fed git runs.** `check_ignore` handles the three failures in the right order, status before write. `remove_cached` (`flow/tracking.rs:404`) has the order the change just corrected in `ignore_rules`, so it can report `Broken pipe` instead of git's reason. `survey.rs:602` has the right order, and `git_fed` (`gate/base.rs:810`) drops the write's failure. Best copy: the body of `check_ignore`. Home: one helper in `git_stdin.rs` that takes the accepted exit codes.
2. **`check-ignore`.** The reported place is a real duplicate. `ignored` in `gates_config.rs:240` gives the same verdicts as `check_ignore` with one path. Keep `check_ignore`: it takes any number of paths, and three callers use it.
3. **Abandoned runs.** The reason now stands on `ran_or_is_running`, where the rule is. `fix_time`'s doc should drop its copy.
4. **Test literals.** The change moved `lib.rs` and `plan/lane.rs` to `unverified()`; seven test sites still write it out. Two of the files, `plan/next.rs` and `review/store.rs`, are in this change, but it did not write those lines.

The rest of the change leaves one copy of what it moved: the milestone state words, `ran_or_is_running`, `milestone_targets` and the `--step` help ending.

## Findings

- **Library/API or file**: tomlctl/src/flow/tracking.rs:404 `remove_cached`, beside tomlctl/src/git_stdin.rs:166 `check_ignore`
- **Source**: the four sites read; `head -c 2000000 /dev/zero | git rm --cached -r --quiet --pathspec-from-file=- --pathspec-file-nul` outside a repository gave pipe statuses `141 128`: git exits with its own error while the writer meets a broken pipe
- **Evidence-grade**: high for the difference, medium for how often it shows
- **Finding**: give `git_stdin.rs` one helper that runs a command with input, takes the accepted exit codes, and reports not started, then a refused status, then a failed write; move the four sites to it
- **Details**: `check_ignore` accepts exits 0 and 1, the others 0 alone. `git_fed` has one caller left (gate/base.rs:419) and can go. `survey.rs` maps the error to a string and words the failed write differently (`git cat-file input: ...`). `remove_cached` also builds the same NUL-separated input by hand at lines 397 to 401.
- **Counter**: `remove_cached` shows the wrong message only when git stops before reading a list larger than the pipe holds, or exits before the write starts; if that never happens there, the four differ in form alone.
- **Instances**: git_stdin.rs:check_ignore, flow/tracking.rs:remove_cached, review/survey.rs:602, gate/base.rs:git_fed; sweep `output_with_input|git_fed` over tomlctl, xtask and glimpse; complete. `gate/run_list.rs:567` and `plan/gate/list.rs:834` also feed git but turn every failure into `None`, so they hold no order to share.
- **Impact on plan / report**: one small task over `git_stdin.rs`, `flow/tracking.rs`, `review/survey.rs` and `gate/base.rs`

- **Library/API or file**: tomlctl/src/gates_config.rs:240 `ignored`
- **Source**: both forms run in a scratch repository: an ignored path 0 and 0, a path matched only by a `!` rule 1 and 1, an unmatched path 1 and 1, a path outside the repository 128 and 128, a tracked path 1 and 1
- **Evidence-grade**: high
- **Finding**: `ignored` should ask `check_ignore(root, [CONFIG], false)` and test for a non-empty answer
- **Details**: its one caller is `load_at_head` at line 219, which wants a `String` error, so the call keeps a `map_err`. `git_output` and `git_failed` stay imported, since `load_at_head` uses both.
- **Counter**: the error would read `git check-ignore failed` without the config's path; a test pinning that text would object, and none was found by searching for `check-ignore`.
- **Instances**: gates_config.rs:ignored alone; sweep `check-ignore` and `check_ignore` over tracked files; complete for Rust sources
- **Impact on plan / report**: one small edit in `gates_config.rs`, which this change does not touch

- **Library/API or file**: tomlctl/src/plan/duplicates.rs:191 `fix_time`
- **Source**: tomlctl/src/plan/schema.rs:535 and tomlctl/src/plan/duplicates.rs:191
- **Evidence-grade**: high
- **Finding**: cut the last sentence of `fix_time`'s doc; `ran_or_is_running`, which it calls, says it
- **Details**: the change removed the same comment from `checkpoint.rs` and the wording in `progress.rs`, and left this one.
- **Counter**: a reader of `fix_time` may want the reason at hand, since the function sums spans and the finish time is what matters there.
- **Impact on plan / report**: one comment edit

- **Library/API or file**: tomlctl/src/cli/types/shared.rs:153 `ReadIntegrityArgs::unverified`
- **Source**: search for `ReadIntegrityArgs {` with both fields `false`; every hit but the constructor lies below its file's `mod tests` line
- **Evidence-grade**: high
- **Finding**: call `ReadIntegrityArgs::unverified()` at the seven test sites
- **Details**: the sites are listed in the duplicates block. Literals with `strict_read: true` or a variable `strict_read` are other values and stay.
- **Counter**: a test that spells out both flags to show what it reads with would be deliberate; no comment at the sites says so.
- **Instances**: next.rs, review/store.rs (two), backlog/query.rs, backlog/cluster.rs, backlog/check.rs, tasks/snapshot.rs; complete for literals with one field per line under tomlctl/src
- **Impact on plan / report**: optional; tests only

Seen outside the question, in lines this change did not write: the runs of a milestone's implement step that were not skipped are picked in four places (`plan/checkpoint.rs:197` and `:235`, `plan/run_report.rs:205`, `plan/emit.rs:1063`), and `plan/next.rs:384` and `:396` hold nearly one query for a visual run that finished `ok`.

Coverage: read the whole diff of the 18 files (none untracked), the changed functions in context, `review/recheck.rs` in full, `git_stdin.rs` outside its tests, and the `tomlctl owners list` entries for the 18 paths. No build or test was run. Ruled out: `DEFERRED` and `DROPPED` in `tasks/milestones.rs` against `ELABORATION_DEFERRED` and `ELABORATION_DROPPED` in `tasks/schema.rs`, and `ATTEMPT_PARKED` in `plan/checkpoint.rs`, are words of different fields that happen to match; `"done"` in `plan/progress.rs:162` and glimpse's `DONE` are a progress state and a handover state; `start_digest` still calls `removed_surfaces` for a whole-plan run, where the review delta needs the digest before the removed surfaces join it; the early return on an empty list in the three callers of `check_ignore` only saves a process; the callers' splitting of its output differs by what each keeps; the step names in `plan-store.md` are the full reference and the `--step` help a pointer to spell them exactly.
