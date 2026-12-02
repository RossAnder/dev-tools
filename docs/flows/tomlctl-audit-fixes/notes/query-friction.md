Verdict: The output layer never sees sections: `tasks show` builds its row from `--with` before `output::emit` runs (tomlctl/src/tasks/show.rs:42-44), so auto-including a section is a show-local change that reads `output::opts()`; header auto-routing is one branch in `output::emit` (tomlctl/src/output.rs:672); `--omit body` fails because `body` is a `--with` name, not a field (SKILL.md:135); the probe refusal is deliberate and documented (tomlctl/src/tasks/add.rs:594) but breaks the show-to-update round trip; `--dry-run` and `--require` are each a small additive verb change.

## Answer

1. **How paths resolve.** `tasks show` builds each row from its `--with` parts. An empty `--with` gives the summary shape; a non-empty `--with` that omits `summary` gives only `id` and those parts (show.rs:126-136). It then hands the finished JSON to `print_one_or_rows` (output.rs:1297). `emit_one` and `emit_rows` check the `--select`, `--get` and template paths against that JSON only (output.rs:584, 705; convert.rs:347). The check refuses only when **every** path misses (convert.rs:379-386). A miss is then mapped into a `--with` hint by `name_missing_part`, but only for non-summary fields (show.rs:49-83). So:
   - `--select id,detail` exits 0 and prints `{"id":1}`. `id` is always present, so `detail` is dropped without a word. This is the worst of the 72 misses.
   - `--with body --select status` fails with no hint, because `part_of` does not map summary fields.
   - A header field without `--header` fails with a hint (convert.rs:354-365, 411-413).
2. **Auto-including a field's section.**
   - **`tasks show` only.** It is the one verb whose sections decide which keys exist. `review digest --with` swaps counts for full lists under the same key, so it is not a candidate.
   - **What it takes.** In `show::dispatch`, before `show()`, collect the first segment of every `--select`, `--get`, template and `--rows` path from `output::opts()`. Map each through `part_of` and add the part. If `--with` was empty, add `Summary` too, or the auto-added part would drop the summary fields (show.rs:126-136). Extend `part_of` so summary fields (`ref`, `title`, `status`, …) map to `ShowPart::Summary`. That also fixes `--with body --select status`.
   - **Plumbing.** The `template` module is private (output.rs:11), so `Template::paths` needs a `pub(crate)` helper in output.rs that returns the requested paths.
   - **Tests and docs.** `name_missing_part` mostly becomes dead. `tests/tasks_read.rs:402-425` pins the hint as an error and must flip to assert success. tasks.md:76-78 must be reworded.
3. **Reading header fields without `--header`.**
   - **Where.** In `emit` (output.rs:663-683), for a `Rows::Field` report without `--header`: when no `--select`/`--get`/template path resolves on any row, but the header carries all of them (`RowHeader::carries`, convert.rs:246), take the existing `--header` branch.
   - **Guard.** Refuse the reroute or keep today's error when `--where*` or `--limit` is set, since those act on rows.
   - **Tests.** Tests pinning the current error must change: output.rs:2334 and 2380, and tests/output_nesting.rs:214.
4. **Why `--omit body` fails.** No verb emits a `body` key. `body` is only a `--with` part name, which expands to `action`, `detail` and `acceptance` (show.rs:146-150). `tasks list` fails the same way. `--omit` refuses a path no row carries (output.rs:469-487), and the summary shape has no body fields to omit anyway.
   - **Minimum fix.** Correct the example in claude/skills/tomlctl/SKILL.md:135: drop `--omit body`, or use `--with body --omit detail`.
   - **Optional.** Let show treat an `--omit` of a section name, or of a field in a section not shown, as already satisfied. That needs show to emit with adjusted opts. `emit` is `pub(crate)` but `write_emitted` is private (output.rs:921).
5. **Why `tasks update` refuses its own `probe`.**
   - **The refusal.** `accept_entry` and `premise_entry` refuse any supplied `probe` key (add.rs:594-599, 650-655).
   - **The round-trip break.** `tasks show --with spec` emits `probe` (show.rs:236-238, 253-255) and the spec's `ref` (show.rs:202). `SPEC_FIELDS` refuses that `ref` (add.rs:88-97, 445). So a shown spec cannot be fed back as-is.
   - **Why it is deliberate.** The reason is that only `plan probes --record` writes a probe. It is pinned by tests/tasks_spec_add.rs:561, tests/plan_probes.rs:1397 and update.rs:2563, and documented in tasks-write.md:153 and tasks-store.md:109.
   - **Probe already kept.** With the probe stripped, the same row succeeds with `changed:[]`, because `keep_probes` re-attaches the stored probe to an otherwise identical entry (update.rs:527-562).
   - **Fix that keeps the guarantee.** Accept a supplied probe only when it equals the stored probe of an entry that matches in every other field. Refuse it otherwise, as now. The check happens at patch time, beside `keep_probes`. Likewise accept `spec.ref` when it equals the row's ref.
   - **Cheaper fix.** Drop a supplied probe silently and let `keep_probes` decide. It loses the forged-verdict refusal only in name, since a dropped probe is never stored.
   - **Cost.** Either choice changes the three tests and two docs above, which makes it a decision for the planner.
6. **`tasks update --dry-run`.** `apply` is pure over `&mut Store`. The only outside read is the clock, used for the audit timestamps (update.rs:770). All three entry points funnel through `store::mutate` (update.rs:96, 152, 215; store.rs:70).
   - **What it takes.** Add a `store::preview` that loads the store, runs the same closure on it in memory and never writes. It should refuse a missing store, where `mutate` auto-creates one. Thread a `dry_run` flag from `TasksOp::Update` (dispatch.rs:150-184).
   - **Output.** The existing `{ok,id,ref,changed}` shape plus `"dry_run": true`, the convention of `build_dry_run_plan_envelope` (output.rs:1197-1210).
   - **Registration.** A new feature name in `FEATURES` (cli/types/mod.rs:41), plus a case in tests/capabilities.rs and the README feature table.
7. **`capabilities --require <list>`.** `Cmd::Capabilities` is a unit variant (cli/types/cmd.rs:188). Dispatch prints `FEATURES` and `SUBCOMMANDS` (cli/dispatch.rs:292-306).
   - **What it takes.** Add a comma-delimited `--require` field. Check each name against `FEATURES ∪ SUBCOMMANDS`. Exit 0 when all are present; otherwise fail with an error naming every missing entry and `cargo install --path tomlctl`.
   - **Old-binary caveat.** A binary that predates the flag rejects it with clap's exit 2 usage error. Carriers must read that exit as "stale binary" too.
   - **Carrier edits.** Each pre-flight list collapses to one call: claude/commands/implement-v2.md:29, apply-v2.md:31, plan-v2.md:34, review-plan-v2.md:35, and claude/skills/review-v2-engine/references/plan-flow.md:35.

## Findings

- **Library/API or file**: tomlctl/src/tasks/show.rs:49 `part_of`, :63 `name_missing_part`, :126 `show`
- **Source**: `tomlctl tasks show 1 --slug glimpse-ux-backlog --select id,detail` → `{"id": 1}` exit 0; `--with body --select status` → `matches no field; available fields: id, action, detail, acceptance, backlog` (no hint)
- **Evidence-grade**: high
- **Finding**: A path naming a field of an unshown section is dropped silently whenever another path matches, and summary fields are never hinted; auto-include the section from the requested paths.
- **Details**: Validation refuses only when every path misses (convert.rs:379-386), and the `--with` hint is a post-hoc rewrite of that error (show.rs:44, 63-83). Auto-include reads `output::opts()` in `show::dispatch`, maps the first path segments through an extended `part_of` (summary fields → `Summary`), and adds `Summary` when `--with` was empty. Files: tomlctl/src/tasks/show.rs, tomlctl/src/output.rs (a `pub(crate)` requested-paths helper, since `mod template` is private), tomlctl/tests/tasks_read.rs, claude/skills/tomlctl/references/tasks.md.
- **Counter**: A design decision that `--with` must stay explicit. The hint landed in 4f017514 "review apply fixes" with no stated rejection of auto-include; I found none in docs/plans or tasks.md.
- **Impact on plan / report**: One task, show-local plus a small output.rs helper; flips the `a_path_under_a_part_left_out_names_its_with_flag` test.

- **Library/API or file**: tomlctl/src/output.rs:663-683 `emit`; tomlctl/src/convert.rs:246 `RowHeader::carries`, :347 `validate_row_paths`
- **Source**: `tomlctl tasks check --slug glimpse-ux-backlog --get ok` → `matches no field; available fields: (none); it is a header field — add --header`; with `--header` → `true`
- **Evidence-grade**: high
- **Finding**: A header field already gets diagnosed precisely; route to the existing `--header` branch instead of erroring when no requested path resolves on a row and the header carries all of them.
- **Details**: The branch at output.rs:672 detaches the row field and calls `emit_one`. The reroute must skip `--where*` and `--limit`, and keep row precedence when a name exists in both places. Tests to change: output.rs:2334 and 2380, tests/output_nesting.rs:214, plus the "Rows versus header" paragraph in claude/skills/tomlctl/SKILL.md.
- **Counter**: Silently switching objects could misread a row field that is absent on every row this run but shares a header name; check each header-bearing report for such a name collision before implementing.
- **Impact on plan / report**: One task in output.rs, plus tests and SKILL.md prose.

- **Library/API or file**: claude/skills/tomlctl/SKILL.md:135
- **Source**: `tomlctl tasks show 1 --slug glimpse-ux-backlog --omit body …` → `--omit path \`body\` matches no field`; same for `--with body --omit body` and `tasks list --omit body`
- **Evidence-grade**: high
- **Finding**: The example omits a `--with` part name that is no field anywhere; fix the example (and optionally let show treat a section name in `--omit` as satisfied).
- **Details**: `body` expands to `action`, `detail` and `acceptance` (show.rs:146-150), and none of them is in the summary shape; `validate_omit_paths` refuses a path nothing carries (output.rs:469-487). docs/plans/twinkling-hopping-otter.md:427 planned a `tasks list --omit body` case too, so the confusion is older.
- **Counter**: None found: the command fails today on the installed 0.27.0.
- **Impact on plan / report**: A doc fix of one line; the optional show change rides with the auto-include task.

- **Library/API or file**: tomlctl/src/tasks/add.rs:594 `accept_entry`, :650 `premise_entry`, :445 `SpecPatch::parse`; tomlctl/src/tasks/show.rs:202, :236
- **Source**: scratch copy of `human-only-handovers` tasks.toml: show's spec fed back → `` `spec.accept[0].probe` cannot be supplied``; probe stripped → `{"ok":true,…,"changed":[]}`; whole spec → ``unknown field `ref` in `spec` ``
- **Evidence-grade**: high
- **Finding**: The refusal is deliberate but makes `show --with spec` output non-reusable by `update`; accept a probe (and `ref`) equal to what the store holds, refuse a differing one.
- **Details**: Documented in claude/skills/tomlctl/references/tasks-write.md:153 and tasks-store.md:109; pinned by tests/tasks_spec_add.rs:561, tests/plan_probes.rs:1397, update.rs:2563. `keep_probes` (update.rs:531) and `keep_premise_probes` (:549) already restore a stored probe on an unchanged entry, and add.rs:602-604 already makes a check-less `kind = ""` round-trip: round-trip is a stated goal. needs-plan: the planner must choose equal-only versus silent drop, and both the docs and three tests move with it.
- **Counter**: If the stated reason (only `plan probes --record` writes a verdict) must hold even for a byte-equal echo, keep the refusal and instead give `show` a `--for-update` shape that strips `probe` and `ref`.
- **Impact on plan / report**: A decision for the planner, then one task over add.rs and update.rs plus the tests and docs.

- **Library/API or file**: tomlctl/src/tasks/update.rs:87 `update`, :136 `update_many`, :201 `update_rows`; tomlctl/src/tasks/store.rs:70 `mutate`; tomlctl/src/tasks/dispatch.rs:150
- **Source**: code reading; `tomlctl tasks update --help` lists no dry-run flag
- **Evidence-grade**: high
- **Finding**: `--dry-run` needs a non-writing twin of `store::mutate` and a flag threaded through the three update entry points.
- **Details**: The closure `apply` touches only the in-memory store and the clock (update.rs:770). A preview must not auto-create a missing store as `mutate` does (store.rs:76). Emit `{ok,dry_run:true,id,ref,changed}`, as the items and backlog dry-runs do (output.rs:1197). Files: cli/types/tasks.rs (flag), tasks/dispatch.rs, tasks/update.rs, tasks/store.rs, cli/types/mod.rs (feature), tests/capabilities.rs, tomlctl/README.md, claude/skills/tomlctl/references/tasks-write.md, and a case in tests/output_options.rs if it covers flags.
- **Counter**: If `apply` read something under the write lock that a lock-free preview could race, such as an `is_v2_flow` probe, the preview could differ from the write; that is benign for a preview.
- **Impact on plan / report**: One task.

- **Library/API or file**: tomlctl/src/cli/types/cmd.rs:188 `Cmd::Capabilities`; tomlctl/src/cli/dispatch.rs:292; tomlctl/src/cli/types/mod.rs:41 `FEATURES`, :261 `SUBCOMMANDS`
- **Source**: `tomlctl capabilities --help` (no options beyond output flags); claude/commands/implement-v2.md:29 lists 38 features checked by hand
- **Evidence-grade**: high
- **Finding**: Add `--require a,b,c`, which checks `FEATURES ∪ SUBCOMMANDS`, exits non-zero naming every missing entry, and collapses each carrier's pre-flight to one call.
- **Details**: The unit variant becomes a struct variant with a `value_delimiter = ','` Vec. On a miss, fail with a validation-kind error listing the names and `cargo install --path tomlctl`. A binary older than the flag exits 2 on it, which carriers must also read as stale. Files: cmd.rs, cli/dispatch.rs, cli/types/mod.rs (a `capabilities_require` feature), tests/capabilities.rs, tomlctl/README.md, claude/commands/{implement-v2,apply-v2,plan-v2,review-plan-v2}.md, claude/skills/review-v2-engine/references/plan-flow.md.
- **Counter**: Exit 2 from an old binary is indistinguishable from a typo in the list; mitigate by having the carrier print stderr.
- **Impact on plan / report**: One CLI task, then a carrier-edit task after it (the carriers need the new binary).

Coverage: read in full show.rs:1-283, output.rs:25-125, 286-310, 440-815, 1290-1302, convert.rs:235-421, update.rs:87-410, 527-562, 1480-1500, add.rs:85-141, 442-670, store.rs:55-94, dispatch.rs:145-205, capabilities.rs:1-200, the SKILL.md output-options section, tasks.md show section; ran the installed tomlctl 0.27.0 against glimpse-ux-backlog and against a scratch copy of human-only-handovers (no tracked file written). Ruled out: `review digest --with` as an auto-include site (it changes a field's type, not its presence); a generic output-layer section map (only `tasks show` has sections). Outside this lens: `print_one_or_rows` gives one id `print_json` (no header) and several ids a top-level row array, so `--rows`/`--header` behave differently by id count.

```toml sources
read_at = "c09a0935436e42e0ed84c676ba90ab4d31d8b027"
dirty = []

[[source]]
path = "tomlctl/src/tasks/show.rs"
line = 49
claim = "part_of maps only non-summary fields to their --with part; name_missing_part rewrites the all-miss error into a hint"

[[source]]
path = "tomlctl/src/tasks/show.rs"
line = 126
claim = "an empty --with is the summary shape; a non-empty one without summary gives id plus parts only"

[[source]]
path = "tomlctl/src/tasks/show.rs"
line = 236
claim = "show --with spec emits each accept entry's probe and the spec's ref"

[[source]]
path = "tomlctl/src/output.rs"
line = 672
claim = "the --header branch detaches the row field and emits the header as one object"

[[source]]
path = "tomlctl/src/output.rs"
line = 469
claim = "--omit refuses a path no row or header carries"

[[source]]
path = "tomlctl/src/output.rs"
line = 1197
claim = "dry-run envelope convention: ok, dry_run true"

[[source]]
path = "tomlctl/src/convert.rs"
line = 347
claim = "validate_row_paths refuses only when every path misses, and hints add --header for a header field"

[[source]]
path = "tomlctl/src/tasks/add.rs"
line = 594
claim = "accept_entry refuses a supplied probe; premise_entry does the same at 650"

[[source]]
path = "tomlctl/src/tasks/add.rs"
line = 88
claim = "SPEC_FIELDS excludes ref, so show's spec.ref is refused by update"

[[source]]
path = "tomlctl/src/tasks/update.rs"
line = 531
claim = "keep_probes re-attaches a stored probe to an otherwise identical supplied entry"

[[source]]
path = "tomlctl/src/tasks/store.rs"
line = 70
claim = "mutate runs the closure under the write lock and always writes; auto-creates a missing store"

[[source]]
path = "tomlctl/src/tasks/dispatch.rs"
line = 150
claim = "TasksOp::Update dispatch has no dry_run field"

[[source]]
path = "tomlctl/src/cli/types/cmd.rs"
line = 188
claim = "Cmd::Capabilities is a unit variant with no flags"

[[source]]
path = "tomlctl/src/cli/dispatch.rs"
line = 292
claim = "capabilities prints FEATURES, SUBCOMMANDS, global flags and the command tree"

[[source]]
path = "claude/skills/tomlctl/SKILL.md"
line = 135
claim = "the failing --omit body example"

[[source]]
path = "claude/commands/implement-v2.md"
line = 29
claim = "pre-flight hand-checks a 38-name feature list"

[[source]]
path = "tomlctl/tests/tasks_read.rs"
line = 402
claim = "test pins the --with hint as an error, which auto-include would flip"

[[source]]
path = "tomlctl/tests/tasks_spec_add.rs"
line = 561
claim = "test pins the supplied-probe refusal"

[[source]]
path = "claude/skills/tomlctl/references/tasks-write.md"
line = 153
claim = "documents that a supplied probe is refused"

[[source]]
path = "docs/ideas/v2-usage-audit-2026-12.md"
line = 47
claim = "the audit items this lens answers"
```
