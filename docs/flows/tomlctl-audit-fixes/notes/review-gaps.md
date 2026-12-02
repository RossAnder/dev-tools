Verdict: Five separate causes. (1) `review resolve` holds every `same_as` row until its verdicts are complete (resolve.rs:409), but `review verdict` refuses advisories (verdict.rs:318), so an advisory duplicate is never resolved. (2) `triage --convert` already checks the cap before it writes (triage.rs:1082); the compose prose in triage-and-close.md:142 never says the summary defaults from the advisory or that caps apply. (3) `run start` defaults `--head` to live HEAD (runs.rs:240-247); the miss came from the engine's stamp rule (review-v2-engine SKILL.md:100), which ends at the newest stamp. (4) The apply-v2 Project constraints step (apply-v2-engine SKILL.md:190) rebuilds each minted row's constraints by hand. (5) B-3c6324e2 has been a cwd bug in the test since 8ee2bffc made it run in-process (review_harness.rs:336-342).

## Answers

**1. Why an advisory linked as a duplicate cannot be resolved.** An advisory is born `open` (add.rs:914), which `decided_by_verdict` admits (fields.rs:198-200). That means `same_as` can be set on it at `review add` or through `resolve --same-as` (resolve.rs `check_link`), and from then on `awaits_resolution` (resolve.rs:333) holds it. `resolve` moves a row only when `decide` returns a complete call (resolve.rs:409, 423). `decide` counts only stored verdicts, and `review verdict` refuses every advisory (verdict.rs:318), including the `--strike-same-as` call that would unlink it, since the refusal is checked in `apply_one` before anything else. The row sits in `pending` with reason `verdicts incomplete` forever. No test covers an advisory as the duplicate. `same_as_on_converted_advisory_follows_to_its_replacement` (tests/review_resolve.rs:392) covers an advisory as the target. The fix needs a decision: either `resolve` settles an advisory duplicate on its target's status alone, with no verdict (merged as a repeat, or suppressed), or `verdict` admits an advisory for `--strike-same-as` only.

**2. Where the 160-character cap should be checked on conversion.** The verb already checks it, and nothing is written on refusal. `convert` builds the replacement with `replacement_row`, which runs `add::field_refusals` before taking the lock (triage.rs:1082). The refusals seen in transcript mat `fb767774` (2026-11-30) were for summaries the orchestrator wrote itself: "`summary` is 196 characters; the cap is 160" for F75, 210 for F77, plus an 800-character cap and "`fix_files` has 11 entries; the cap is 8". If `summary` is left out, `--convert` takes the advisory's own (triage.rs:1005), which already passed the same cap at `review add`. So the check belongs at compose, in the Convert paragraph of `claude/skills/review-v2-engine/references/triage-and-close.md:142`. That paragraph lists the fields to write but says nothing about leaving `summary` out or about caps. `tomlctl review schema finding --kind <k>` already prints `maxLength: 160` for `summary` (schema_out.rs:101), so the paragraph can point at that schema rather than restate the numbers.

**3. How `review run start` picks its head, and why a run missed the latest commit.** The verb chooses nothing. If `--head` is given, it is resolved to a sha and checked to descend from `--base`. If not, `head` is `None` (runs.rs:240-247), and the range is `base..HEAD` read live (survey.rs:498-499). The orchestrator chooses `head` by the engine's rule at review-v2-engine `SKILL.md:100`. For a flow-bound run whose tasks carry `commit` stamps, `head` is "the stamp that descends from every other" and the scope is the files of the stamped commits only. In transcript mat `dc747bb8` (`/review-v2 --flow feed-preview-bundle`), the first run started with `--head 4626b91…`, the newest stamp. The tip was `ea639f6` ("Publish what the feed preview finds on window.feedPreview.result"), a fix to the flow's work that was committed by hand after milestone B and stamped on no task row. The user replied "include ea639f6", and a second run started with `--head ea639f6`. The rule has no step for unstamped commits after the newest stamp.

**4. What the Project constraints step builds by hand that `review schedule --constraint` could take.** After `review schedule` returns, the step at apply-v2-engine `SKILL.md:190` does five things by hand:
- reads `CLAUDE.md` and the decision records for each minted task's files;
- reads each such row's stored `spec.constraints`;
- puts the stored constraints first and the project rules after, because `tasks update` replaces the stored list rather than adding to it;
- builds an NDJSON batch of `{"id", "spec": {"constraints": [...]}, "reason": "apply <store>: project constraints"}` rows;
- runs a second audited write with `tasks update --ndjson`.

Audit line 51 records that orchestrators wrote throwaway scripts to do this. `schedule` already builds `constraints` itself (schedule.rs:1054-1080: the two fixed lines, then `Decision:` answers, then upstream-task lines) and writes it in the same locked mint. A repeatable `--constraint` could add project rules at the end of that list, which removes the read, the merge, the NDJSON and the second write. Two design points are open:
- The rules are per file, so the flag needs a path scope, such as `--constraint '<glob>=<rule (source file)>'` matched against a row's `files`. Otherwise every minted row gets every rule.
- The orchestrator has to know the files before it mints. `--dry-run` already prints `files` for each proposed task (schedule.rs:362), so the engine can read the rules from that and pass them on the real call.

Only minted rows should take the rules. `linked` rows already exist and keep their spec.

**5. Why `review_cells::propose_out_lands_in_the_runs_root_and_refuses_one_linked_outside` fails on Linux.** The test passes the relative path `--out .review-v2-runs/scope-t/U1/proposal.ndjson` and expects it under `repo.root` (tests/review_cells.rs:19, 33, 38-39). Commit 8ee2bffc removed `.current_dir(&self.root)` from `Repo::tomlctl` (tests/review_harness.rs:336-342) so that review tests run in-process. A command that sets no working directory runs inside the test process (`runs_in_process`, tests/common/mod.rs:782), and `run_with` never changes directory (lib.rs:463-487). The relative `--out` therefore resolves against the test binary's cwd (the crate dir), not the sandbox. `TOMLCTL_ROOT` points at the sandbox, so `guard_run_write` (store.rs:1344-1360) computes `runs` under the sandbox, finds the target outside it, and falls back to `guard_write_path`. That fails with "parent directory … not found", which is the backlog's message. The test is `#[cfg(unix)]`, so Windows never compiles it, which is why it went unnoticed. The product code is not at fault. The fix is in the test: give `propose` `.current_dir(&repo.root)`, which sends it to a child process, or pass `repo.root.join(OUT)`. The backlog item's suggestion, to create the run directory before the guard canonicalises the target, would not fix it, because the path still resolves outside the sandbox.

## Findings

- **Library/API or file**: tomlctl/src/review/resolve.rs:409 `classify` / tomlctl/src/review/verdict.rs:318 `apply_one`
- **Source**: file:line reads; tests/review_resolve.rs:267,295 assert the `verdicts incomplete` pending reason
- **Evidence-grade**: high
- **Finding**: An advisory carrying `same_as` waits in `review resolve` forever, because only a verdict can complete it and `review verdict` refuses advisories, `--strike-same-as` included. needs-plan (choose the resolution rule)
- **Details**: The advisory is born `open` (add.rs:914), and `decided_by_verdict` (fields.rs:198) admits it to `check_link` and `awaits_resolution` (resolve.rs:333). `decide` (resolve.rs:418-427) counts stored verdicts only. Files touched: resolve.rs and/or verdict.rs, tests/review_resolve.rs, and the `same_as` text in claude/skills/review-v2-method/SKILL.md:144-146 if the rule changes.
- **Counter**: Some path that drops `same_as` from an advisory or settles it without a verdict, such as triage dismissing it. I found none in resolve.rs or verdict.rs, but did not trace every triage disposition on a `same_as` advisory.
- **Impact on plan / report**: Needs a decision: verdict-free resolution on the target's status, or admitting advisories to `--strike-same-as`.

- **Library/API or file**: claude/skills/review-v2-engine/references/triage-and-close.md:142 (Convert paragraph); tomlctl/src/review/triage.rs:1082 `replacement_row`
- **Source**: transcript mat `fb767774`, tool result at 2026-11-30T09:08:35Z: "`summary` is 196 characters; the cap is 160"; triage.rs:1005 defaults `summary` from the advisory
- **Evidence-grade**: high
- **Finding**: The cap is already enforced before any write. Fix the compose prose: leave `summary` out so it defaults from the advisory, or keep it within the `review schema finding --kind <k>` limits.
- **Details**: `convert` validates the replacement through `add::field_refusals` before the lock, so a refusal writes nothing. The cost was rework after the user had already picked the conversion. The same session also hit other caps (800 characters, `fix_files` 8), so the prose should name the schema, not just `summary`.
- **Counter**: If triage-and-close.md or the engine already tells the orchestrator to check the schema at compose, this is restatement. I read the paragraph at :142 and the table row at :125 and found no such line.
- **Impact on plan / report**: Prose-only edit to triage-and-close.md, with no tomlctl change. Optionally add a `--dry-run` to `triage --convert`, which it lacks today (add.rs has one).

- **Library/API or file**: claude/skills/review-v2-engine/SKILL.md:100 (stamp rule); tomlctl/src/review/runs.rs:240-247; tomlctl/src/review/survey.rs:498
- **Source**: transcript mat `dc747bb8`: run started with `--head 4626b91…`, the user said "include ea639f6", and the run restarted with `--head ea639f6`
- **Evidence-grade**: high
- **Finding**: Default scope missed the tip because the engine's flow rule takes `head` from the newest task `commit` stamp and the scope from stamped commits only. A hand-made follow-up commit on the flow's work is invisible to it.
- **Details**: tomlctl defaults to live HEAD and is not at fault. The rule should list the commits between the newest stamp and HEAD that touch the stamped file set, and offer them to the user or include them. The flow's own store-record commits (e.g. "Record milestone B …") also fall in that range and must not count. File touched: claude/skills/review-v2-engine/SKILL.md only, plus a matching line in claude/commands/review-v2.md:27 if its wording changes.
- **Counter**: If the engine already compares the newest stamp with HEAD somewhere else (stage 1 references), this is covered. I searched review-v2-engine for `--base`/`HEAD`/`merge-base` and found only the SKILL.md:100-101 rules.
- **Impact on plan / report**: A prose edit to the stamp rule. Decide whether unstamped follow-ups are included by default or offered to the user.

- **Library/API or file**: claude/skills/apply-v2-engine/SKILL.md:190; tomlctl/src/review/schedule.rs:38-87 `ReviewScheduleArgs`, :1054-1080 constraints build
- **Source**: file reads; docs/ideas/v2-usage-audit-2026-12.md:51
- **Evidence-grade**: high (what is built by hand); medium (flag shape, a proposal)
- **Finding**: Add a repeatable, path-scoped `review schedule --constraint` that appends quoted project rules to each minted row's `constraints` in the same locked mint, and drop the read-merge-`tasks update` step. needs-plan (flag shape, glob scoping, docs)
- **Details**: Today the engine reads the stored constraints, puts them first and the rules after (because `tasks update` replaces `constraints`), builds `{id, spec:{constraints}, reason}` NDJSON and makes a second audited write. `--dry-run` already prints each task's `files` (schedule.rs:362), so rules can be gathered before the real call. Files touched: schedule.rs, claude/skills/tomlctl/references/review-apply.md (flag table), apply-v2-engine/SKILL.md:190, a test in tomlctl/tests/ for schedule, and an `output_options.rs` case is not needed (no new leaf verb).
- **Counter**: If rules are mostly global rather than per file, a plain unscoped `--constraint` is enough and the glob design is over-built. The transcripts' rule texts would settle that, and I did not read them.
- **Impact on plan / report**: One tomlctl flag plus a prose rewrite of the step.

- **Library/API or file**: tomlctl/tests/review_harness.rs:336-342 `Repo::tomlctl`; tomlctl/tests/review_cells.rs:31-35 `propose` closure
- **Source**: `git show 8ee2bffc -- tomlctl/tests/review_harness.rs` shows `-cmd.current_dir(&self.root)` removed; tests/common/mod.rs:778-783 `runs_in_process`; store.rs:1344-1360 `guard_run_write`
- **Evidence-grade**: high (mechanism from code and history); medium (I could not run it, since the test is `#[cfg(unix)]` and this host is Windows)
- **Finding**: B-3c6324e2 is a test bug. The relative `--out` resolves against the test process cwd now that the command runs in-process. Give the `propose` closure `.current_dir(&repo.root)` or pass an absolute out path.
- **Details**: With `TOMLCTL_ROOT` set to the sandbox, `guard_run_write` takes `runs` from the sandbox, but `resolve_for_write` makes the relative file absolute against the crate directory, so `below_runs` is false and `guard_write_path` fails "parent directory … not found". The later symlink and `--allow-outside` steps of the test also assume sandbox-relative paths, so `.current_dir` (which forces a child process) is the smaller change. File touched: tomlctl/tests/review_cells.rs only.
- **Counter**: If a Linux run with `.current_dir(&repo.root)` added still fails, the cause is in `guard_run_write`. Settle it with `cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^review_cells::propose_out/)'` on Linux.
- **Impact on plan / report**: A one-file test fix. The backlog's proposed product fix (creating the run dir early) would not help.

Coverage: Read in full or in the relevant spans: resolve.rs (1-520), verdict.rs:280-345 and :560-625, triage.rs:760-905 and :995-1110, add.rs:160-180 and :890-930, store.rs:1300-1375, runs.rs:70-90 and :236-250, survey.rs:498-505, schedule.rs:35-100, :355-372 and :1040-1125, tests/review_cells.rs:1-50, tests/common/mod.rs:680-800, apply-v2-engine SKILL.md:180-192, triage-and-close.md:118-145, review-v2-engine SKILL.md:100-115. Checks run: `git show 8ee2bffc` on the harness, `tomlctl review schema finding --kind cleanup` (summary maxLength 160), `tomlctl backlog get B-3c6324e2`, and greps of transcripts mat `fb767774` and `dc747bb8`. Ruled out: that the summary cap is unchecked before a write (field_refusals runs first); that `run start` picks a stale head itself (it defaults to live HEAD); that `guard_run_write` is wrong for B-3c6324e2 (the path resolves outside the sandbox before the guard sees it). Out of lens: `triage --convert` has no `--dry-run`, while `review add` has one.

```toml sources
read_at = "c09a0935436e42e0ed84c676ba90ab4d31d8b027"
dirty = []

[[source]]
path = "tomlctl/src/review/verdict.rs"
line = 318
claim = "review verdict refuses every advisory finding"

[[source]]
path = "tomlctl/src/review/resolve.rs"
line = 409
claim = "resolve holds a same_as row until its verdicts are complete"

[[source]]
path = "tomlctl/src/review/resolve.rs"
line = 333
claim = "awaits_resolution: same_as set, no outcome, status decided by verdict"

[[source]]
path = "tomlctl/src/review/add.rs"
line = 914
claim = "an advisory is born open unless its target is suppressing"

[[source]]
path = "tomlctl/src/review/fields.rs"
line = 198
claim = "decided_by_verdict admits unverified, open and refuted"

[[source]]
path = "tomlctl/src/review/fields.rs"
line = 639
claim = "summary field cap is 160"

[[source]]
path = "tomlctl/src/review/triage.rs"
line = 1082
claim = "convert validates the replacement's field caps before any write"

[[source]]
path = "tomlctl/src/review/triage.rs"
line = 1005
claim = "convert defaults the replacement summary from the advisory"

[[source]]
path = "claude/skills/review-v2-engine/references/triage-and-close.md"
line = 142
claim = "Convert compose paragraph names fields but no cap or summary default"

[[source]]
path = "tomlctl/src/review/schema_out.rs"
line = 101
claim = "review schema emits maxLength for capped text fields"

[[source]]
path = "tomlctl/src/review/runs.rs"
line = 240
claim = "run start resolves --head when given, otherwise leaves head None"

[[source]]
path = "tomlctl/src/review/survey.rs"
line = 498
claim = "run_range defaults to base..HEAD"

[[source]]
path = "claude/skills/review-v2-engine/SKILL.md"
line = 100
claim = "flow-bound run takes head from the newest commit stamp and scope from stamped commits"

[[source]]
path = "claude/skills/apply-v2-engine/SKILL.md"
line = 190
claim = "Project constraints step re-issues constraints by hand via tasks update --ndjson"

[[source]]
path = "tomlctl/src/review/schedule.rs"
line = 1054
claim = "schedule builds each minted row's constraints list in the mint"

[[source]]
path = "tomlctl/src/review/schedule.rs"
line = 362
claim = "schedule --dry-run reports each proposed task's files"

[[source]]
path = "tomlctl/tests/review_cells.rs"
line = 33
claim = "test passes a relative --out and expects it under repo.root"

[[source]]
path = "tomlctl/tests/review_harness.rs"
line = 336
claim = "Repo::tomlctl sets no current_dir since 8ee2bffc"

[[source]]
path = "tomlctl/tests/common/mod.rs"
line = 778
claim = "a command with no current_dir runs in the test process"

[[source]]
path = "tomlctl/src/review/store.rs"
line = 1344
claim = "guard_run_write compares the resolved file against root/.review-v2-runs"

[[source]]
path = "docs/ideas/v2-usage-audit-2026-12.md"
line = 42
claim = "R14 conversion refused on summary cap"
```
