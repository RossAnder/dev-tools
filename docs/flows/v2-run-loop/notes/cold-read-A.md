Verdict: A worker could carry out most of milestone A as written, but 5 unactionable points (tasks 2/4/10, 4, 6, 9, 13) and 3 false premises (tasks 7, 9, 12) stop it as it stands.

```toml sources
read_at = "2c3bef587bdd23fe1941e58da78365d8990341ca"
dirty = []

[[source]]
path = "tomlctl/src/plan/schema.rs"
line = 676
claim = "plan.toml stamps schema_version from the keys it holds (write_version); a new key needs a decided stamp"

[[source]]
path = "tomlctl/src/plan/schema.rs"
line = 2745
claim = "unknown_keys_are_dropped: an older binary silently drops an unknown plan.toml key on rewrite"

[[source]]
path = "tomlctl/src/tasks/schema.rs"
line = 589
claim = "tasks.toml stamps schema_version 2..5 from milestone keys (holds_v5_keys, holds_v4_keys...); new milestone keys need a decided stamp"

[[source]]
path = "claude/skills/tomlctl/references/tasks-store.md"
line = 146
claim = "documented precedent: a new milestone key (external_gates) raises schema_version"

[[source]]
path = "tomlctl/src/plan/schema.rs"
line = 534
claim = "GateRound has milestone, round, seq, at, outcome, commands, tree; no field ties task rows to a fix round"

[[source]]
path = "claude/skills/implement-v2-engine/references/gate.md"
line = 112
claim = "a round's fix rows are recognised only by an engine-prose reason prefix (gate <id> round <n>: / base <id>: ), which no tomlctl code parses"

[[source]]
path = "tomlctl/src/cli/dispatch.rs"
line = 227
claim = "groups dispatch both ways: Agents matches each leaf inline in cli/dispatch.rs, Plan/Review delegate to a module dispatch"

[[source]]
path = "tomlctl/src/review/triage.rs"
line = 39
claim = "ReviewTriageArgs takes positional ids and a required single disposition mode group; --run is a --convert companion only"

[[source]]
path = "claude/skills/tomlctl/references/review-dispositions.md"
line = 62
claim = "review triage is documented in review-dispositions.md, not review.md"

[[source]]
path = "tomlctl/src/plan/schema.rs"
line = 506
claim = "CheckRun stores only command and result; there is no why for a not-run check"

[[source]]
path = "claude/agents/plan-worker-deep.md"
line = 140
claim = "the reason a check was not run goes in the note's prose, never in the check record"

[[source]]
path = "tomlctl/src/review/runs.rs"
line = 289
claim = "run start computes the whole plan digest via start_digest/plan_digest, not a per-record hash"

[[source]]
path = "tomlctl/src/plan/target.rs"
line = 397
claim = "hash_json, the per-value hash, is private to target.rs (not in task 7's files); plan_digest at :303 and digest_key at :444 are pub(crate)"

[[source]]
path = "claude/skills/ui-capture/scripts/render.sh"
line = 254
claim = "the viewport widening loop and its die that task 16 removes; a 320x360 render dies there at base"

[[source]]
path = "claude/skills/ui-capture/scripts/geometry-probe.js"
line = 272
claim = "the probe emits kind 'overlap' entries, so task 15's grep for overlap discriminates"

[[source]]
path = "tomlctl/src/plan/emit.rs"
line = 324
claim = "owed_commands, whitespace_round (:214), split_carried (:354), gate_sets (:370) live in emit.rs at base; run_gate.rs:116 calls emit::owed_commands"
```

## Unactionable

1. **Tasks 2, 4 and 10: no schema-version decision for the new stored keys.** Task 2 adds `gate_reruns`, `gate_locks`, `base_links` and `base_copies` to milestone rows. Task 4 adds `GateRound.scope`. Task 10 adds `writes` items to a request. Both stores stamp `schema_version` from the keys they hold: `PlanStore::write_version` (tomlctl/src/plan/schema.rs:676) and `holds_v5_keys`/`holds_v4_keys` (tomlctl/src/tasks/schema.rs:589-608). An older binary drops unknown keys on rewrite (`unknown_keys_are_dropped`, plan/schema.rs:2745). The tasks-store doc shows the precedent: a new milestone key (`external_gates`) "raises `schema_version` to `4`" (tasks-store.md:146). None of the three tasks says whether its keys raise the stamp to a new version, fold into an existing predicate, or stay unstamped. Task 2's "mirroring how gate_probes ... are stored" does not settle it, because `gate_probes` predates the newer stamps. The worker has to decide the version bump, and that choice matters because glimpse links tomlctl and an old glimpse or tomlctl would silently drop these keys.
2. **Task 4: "then the accept checks of the round's fix rows that the gate owns".** Nothing in tomlctl ties a task row to a fix round. `GateRound` (plan/schema.rs:534) holds no row ids, and the tasks schema has no round field. The only link is an engine-prose convention, `reason` opening `gate <id> round <n>: ` (or `base <id>: ` for base fixes, outside the round count), in implement-v2-engine/references/gate.md:112. No code parses it. The task does not say how the emitter selects "the round's fix rows". The options are parsing that reason prefix, taking every row added after the round's run, or something else. It also does not say whether base-fix rows count.
3. **Task 6: the dispatch arm for `gate reap` may be outside the task's files.** Task 6 lists `tomlctl/src/cli/types/cmd.rs` but not `tomlctl/src/cli/dispatch.rs`. The repo does both: `Cmd::Agents` matches each leaf inline in cli/dispatch.rs:227, while `Cmd::Plan` and `Cmd::Review` delegate to a module (:243-244). Task 5 does not say which shape the `Cmd::Gate` arm takes. If task 5's worker matches leaves in cli/dispatch.rs, task 6 cannot add the `Reap` arm without a file request. Task 5 should require the arm to delegate to `crate::gate::dispatch(op)`, or task 6 should list cli/dispatch.rs.
4. **Task 9: "records the user's apply picks on the run being triaged".**
   - `review triage` takes positional finding ids plus exactly one disposition from a required mode group (`#[group(required = true, multiple = false)]`, triage.rs:155). Its only `--run` is a `--convert` companion (triage.rs:39-100).
   - The task does not say whether `--picks` is a new mode in that group, whether it takes the ids as its value or as positionals, or how "the run being triaged" is identified. It could be an explicit `--run`, the shared run of the picked findings, or the newest run.
   - It also does not say what to do when the picks span several runs.
5. **Task 13: the step state machine is not specified.** The task names ten steps (`premises`, `launch`, `drain`, `reproduce`, `settle`, `gate`, `gate-fix`, `visual`, `commit`, `reconcile`) and says to "compute step from those in the order the implement engine walks a milestone". It never says which record marks each step as reached or done. The questions left open include:
   - which record shows premises are done, and what separates launch from drain;
   - what marks reproduce and in-milestone settle as done, given that the reproductions live in the review store, which the task does not name as an input;
   - when visual is owed, and what separates commit from reconcile.
   
   The named tests cover only draft, first milestone, open run, gate-fix and commit. The worker would be designing the state machine rather than implementing it. That is a decision the plan should settle, because milestone B's SKILL.md index is keyed on these steps.

## False premises

1. **Task 9: "Document the flag in references/review.md under review triage".** review.md has no `review triage` section; the verb is documented in claude/skills/tomlctl/references/review-dispositions.md:62 (`### tomlctl review triage`, flag table at :71-88). review-dispositions.md is not in task 9's files, so the worker cannot document the flag where its siblings live without a request.
2. **Task 12: the commit-notes design prints `not_run: [{"command", "why"}]`.** An attempt's check stores only `command` and `result` (`CheckRun`, plan/schema.rs:506-509; plan-store.md:315). The worker contract puts "the reason a check was not run" in the note prose, never in the record (plan-worker-deep.md:140). There is no `why` to read, so the worker would have to invent one: print `""`, drop the key, or parse prose.
3. **Task 7: "Use the same key and hash functions runs.rs uses at run start (plan::target::digest_key and the digest of one record)".** At run start, runs.rs computes the whole plan digest (`start_digest` → `plan_digest`, review/runs.rs:289, target.rs:303). It does not hash one record. The per-value hash `hash_json` and `digest_of` are private to plan/target.rs (:397, :313), which is not in task 7's files. A workaround exists within the files: call the `pub(crate)` `plan_digest(slug)` after the write and copy the written record's `digest_key` entries. The task should say so, or add target.rs to its files.

## Check commands

- Base premises, all run as given:
  - Every one of them prints holds: tasks 1 (both), 2, 4 (scope probe), 5, 6, 7, 8, 10, 11, 15, 16 and 17.
  - Task 4's after:1 premise (`round > 1` in gate/list.rs) holds today against emit.rs:332, and holds after task 1's move.
- Task 1, forward check: `test -f tomlctl/src/plan/gate/list.rs && ...` fails at base, as it should (gate/ is absent). It discriminates.
- Tasks 15 and 16, guard check: `bash claude/skills/ui-capture/scripts/render.sh --self-test` printed `self-test: pass`, exit 0. It holds on the present tree.
- Task 16, forward check, run on a scratch copy of panel.html so no wrapper file lands in the tree. It printed `render.sh: could not size the probe's viewport to 320x360 for state 'narrow'`, exit 1, and the geometry.json grep failed. That is the bug the task fixes, so the check discriminates.
- Task 15, forward check: not run, because the fixture does not exist yet and render.sh writes a transient wrapper beside the HTML. The probe emits `kind: 'overlap'` entries (geometry-probe.js:272), so `! grep -q overlap` discriminates.
- Task 17: `claude plugin validate <path>` and `claude plugin test [dir]` both exist in the installed CLI (`claude plugin --help`; `test` runs `*.test.ts` with the `claude-code/testing` kit). I did not run them because the plugin directory does not exist yet.
- Every cargo nextest / cargo run accept check in tasks 1-14: not run, because each builds the crate. They are left to the gate. Their name filters match existing tests where they reuse names: `plan_emit::gate_list*` (plan_emit.rs:947 ff.), `plan_emit::gate_list_after_a_whitespace_only_round_runs_only_what_failed` (plan_emit.rs:1967) and `plan_approve::only_a_delta_scoped_recheck_clears_a_hand_edit` (plan_approve.rs:1626).

## Coverage

I read the worker view and file list of tasks 1-17. I checked against the code: plan/emit.rs, plan/run_gate.rs, plan/gate_blocks.rs, plan/mod.rs, plan/dispatch.rs, plan/schema.rs, plan/check.rs, plan/milestone.rs, tasks/schema.rs, cli/types/plan.rs, cli/types/cmd.rs, cli/dispatch.rs, lib.rs, review/apply.rs, review/runs.rs, review/triage.rs, review/fields.rs, plan/target.rs, plan/request.rs, plan/schema_request.rs, plan/run_report.rs, tomlctl/Cargo.toml, tests/it.rs, the tomlctl skill references (plan.md, plan-run.md, plan-engine.md, tasks-store.md, review.md, review-dispositions.md, review-runs.md, SKILL.md), README feature rows, ui-capture render.sh and geometry-probe.js, the marketplace.json, implement gate.md and plan-worker-deep.md.

Every task cites `design/direction.md#milestone-a`. No milestone-A task is a UI task (D27), so the look findings do not apply.

I could not check:
- the plugin-authoring skill task 17 says to load, which is not found under the user skills dir or the plugin cache;
- whether the POSIX branch of `gate reap` can be exercised on this Windows host;
- every cargo build or test.

Tasks 1, 3, 5, 8, 10 (apart from point 1), 11, 14, 15, 16 and 17 are actionable as written.
