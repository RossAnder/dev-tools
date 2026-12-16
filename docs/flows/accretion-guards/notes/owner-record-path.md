Verdict: `docs/references/` is reached by prose alone: the orchestrator hand-promotes attempt `sources` at finish step 8 (claude/skills/implement-engine/references/finish-reentry.md:62) and agents are told to read the directory (claude/agents/plan-worker-lite.md:87); no verb or view carries it and plan-engine Write never names it. The least change that reaches a worker's task view copies `.claude/generated.toml` instead: a glob-keyed project file printed per task by `generator_lines` (tomlctl/src/plan/view.rs:866) and named by one Write rule (claude/skills/plan-engine/references/write-and-prove.md:256).

```toml sources
read_at = "76465e0182cb1294b5fc4b540be6ea4a6997d39a"
dirty = []

[[source]]
path = "claude/skills/implement-engine/references/finish-reentry.md"
line = 62
claim = "The orchestrator alone writes docs/references/<topic>.md with Write/Edit, promoting attempt sources at finish step 8, and commits them with the flow stores"

[[source]]
path = "claude/skills/implement-engine/references/finish.md"
line = 14
claim = "Step 8 reads tangential and sources off every attempt of the milestone with tomlctl items list"

[[source]]
path = "claude/skills/implement-engine/references/finish.md"
line = 120
claim = "Step 10's path verb never prints docs/references/, so the orchestrator adds each promoted file to the path list by hand"

[[source]]
path = "claude/skills/implement-engine/references/drain.md"
line = 97
claim = "Drain step 3 records each worker note as an attempt with tomlctl plan run notes"

[[source]]
path = "tomlctl/src/plan/run_note.rs"
line = 330
claim = "A note's [[sources]] entry is parsed and kept only with claim, url or query, and a dated fetched_at"

[[source]]
path = "claude/agents/plan-worker-lite.md"
line = 87
claim = "Workers are told in prose to read docs/references/ before an outside lookup and to record new values in [[sources]]; same text in plan-worker-deep.md:87"

[[source]]
path = "claude/skills/research-methods/SKILL.md"
line = 36
claim = "Investigators and research agents read docs/references/ first, by the method skill's source hierarchy"

[[source]]
path = "claude/skills/implement-engine/SKILL.md"
line = 23
claim = "The implement orchestrator may cite a docs/references/ entry for an outside fact it writes into a fix spec"

[[source]]
path = "claude/skills/plan-engine/references/write-and-prove.md"
line = 154
claim = "Plan-engine Outside facts cite a note's [[source]] or a fetched page; docs/references/ is not named anywhere in plan-engine"

[[source]]
path = "claude/skills/plan-engine/references/write-and-prove.md"
line = 256
claim = "Precedent for a Write rule that reads a project file: rows matching a .claude/generated.toml input hold its outputs"

[[source]]
path = "tomlctl/src/plan/view.rs"
line = 866
claim = "task_block prints a Generators bullet from generator_lines, matching the project config to the row's files"

[[source]]
path = "tomlctl/src/plan/view.rs"
line = 898
claim = "generator_lines loads the repo-root config and prints one line per touched entry, degrading to one line on a malformed config"

[[source]]
path = "tomlctl/src/generated.rs"
line = 32
claim = "load reads .claude/generated.toml, treats a missing file as empty, and is shared by plan check, gate-list, the worker view and plan request"
```

## Answer

**Today, settled outside values.** *Who writes:* a worker puts each outside value it verified into its run note's `[[sources]]` (plan-worker-*.md:87, :160). Drain step 3 runs `tomlctl plan run notes`, which parses them onto the milestone's `attempt` rows in plan.toml (run_note.rs:330). At finish step 8 the orchestrator lists `attempt.sources` with `tomlctl items list` and promotes each one by hand into `docs/references/<topic>.md` with Write or Edit, one `##` per value, skipping values already there. It is the only writer, and it adds those files to the flow-store commit by hand, because the path verb does not list them (finish.md:120). No verb does the promotion. *Who reads, and when:* workers before an outside lookup, investigators and research agents through research-methods:36, and the implement orchestrator when it writes a fix spec (implement-engine SKILL:23). All of these read it because prose tells them to. No `tomlctl` view inlines it, and plan-engine's Design and Write never name it (write-and-prove.md:154 cites notes and fetched pages). The plan reaches it only through an investigator's note. finish-reentry:62 says "elaboration" reads it, but no plan-engine reference says so.

**Least change.** Copying that path exactly costs no code: one sentence in plan-engine Write ("read the owner record"), one in each worker body, and one promotion sentence at finish step 8. But it fails S1's "entries that bear on its task": a worker would read the whole file, and only if it chose to. The repo already has the path S1 asks for. `.claude/generated.toml` is a glob-keyed project file that the worker view filters to the row's `files` (view.rs:866/898), and plan-engine Write names it in one rule (write-and-prove.md:256). The owner record should copy it: entries `{concern, owner, paths globs}`, a loader shaped like `generated::load` (missing file = empty, malformed = one printed line), an `Owners` bullet next to `Generators` in `task_block`, one Write sentence next to line 256, and a reference doc. Writing should stay as for references: the orchestrator writes at finish step 8 (and on the apply path for S2), with no worker writes and no new note schema.

**Open for the planner.** Where the file lives decides how it is written. A `docs/` file can be written with the Write tool, as `docs/references/` is. A `.claude/` file is a protected path the orchestrator writes only through `tomlctl`, which needs a verb or `tomlctl items`. Path globs, not concern names, are what let the view filter per task.

## Findings

- **Library/API or file**: claude/skills/implement-engine/references/finish-reentry.md:62 ("Sources" under step 8)
- **Source**: finish-reentry.md:62; finish.md:14, :17, :120; drain.md:97; tomlctl/src/plan/run_note.rs:330
- **Evidence-grade**: high
- **Finding**: Settled outside values reach `docs/references/` only by the orchestrator's hand promotion at finish step 8, from `attempt.sources` that `plan run notes` recorded at drain step 3.
- **Details**: The worker's `[[sources]]` (claim, url|query, how_verified, fetched_at, version) is validated in `run_note.rs` and stored on the attempt. The orchestrator then writes `docs/references/<topic>.md` with Write or Edit, deduplicating on url+claim. `plan commit-paths` never lists those files, so finish step 10 adds them to the path file by hand.
- **Counter**: A tomlctl verb that writes `docs/references/` would refute this. `rg docs/references tomlctl/src` returns nothing.
- **Impact on plan / report**: The writer side of an owner record can be one more prose paragraph at the same finish step, with no new verb, if the file sits outside `.claude/`.

- **Library/API or file**: claude/agents/plan-worker-lite.md:87, plan-worker-deep.md:87; claude/skills/research-methods/SKILL.md:36; claude/skills/implement-engine/SKILL.md:23
- **Source**: `rg -n docs/references claude tomlctl/src xtask scripts` gives 9 hits, none in claude/skills/plan-engine or tomlctl/src
- **Evidence-grade**: high
- **Finding**: Every reader of `docs/references/` is told to read it in prose. No view inlines it, and plan-engine Write and Design never name it.
- **Details**: Workers read it before an outside lookup. plan-investigator and research-* read it through the research-methods source hierarchy. plan-challenger and plan-cold-reader do not load research-methods. write-and-prove.md:154 cites only note `[[source]]` and fetched pages. finish-reentry:62's claim that elaboration reads it has no backing text in plan-engine.
- **Counter**: A plan-engine reference that names `docs/references` would refute the Write-side claim. The grep over claude/skills/plan-engine found none.
- **Impact on plan / report**: Copying the references path exactly would leave the plan engine's Write step without the record. The Write step needs an explicit sentence of its own.

- **Library/API or file**: tomlctl/src/plan/view.rs:866 (`task_block`), :898 (`generator_lines`); tomlctl/src/generated.rs:14, :32 (`CONFIG`, `load`)
- **Source**: view.rs:866-933; generated.rs:1-40; claude/skills/tomlctl/references/generated.md; write-and-prove.md:256
- **Evidence-grade**: high
- **Finding**: `.claude/generated.toml` is an existing project file, glob-matched to a row's `files`, that the worker view prints per task and that plan-engine Write names in one rule. It is the least-change pattern for an owner record that reaches both sites.
- **Details**: `generator_lines` resolves `repo_or_cwd_root`, calls `generated::load` (missing file = empty, malformed = one line naming the problem), and prints the entries `generated::touched(&generators, &row.files)` returns, under a `Generators` bullet. An owner record would add a sibling loader (generated.rs is 403 lines including tests, and the owner version needs only the load/parse/touched part), an `Owners` bullet, a reference doc, and a view test. The worker reads `plan view --for worker`, so the lines arrive with no prose instruction. Files the fix touches: tomlctl/src/plan/view.rs, a new loader module, claude/skills/tomlctl/references/<new>.md, claude/skills/plan-engine/references/write-and-prove.md, and claude/skills/implement-engine/references/finish-reentry.md for the writer step.
- **Counter**: If the owner record is keyed by concern name with no paths, no per-task filter exists, and the prose-only path (worker reads the whole file) is all that is left. I checked whether glob matching could be reused: `generated::touched` and `owns_folded` already do it.
- **Impact on plan / report**: The planner chooses between the prose-only option (zero code, fails S1's per-task wording) and the generated.toml clone (one loader plus one bullet). It also chooses where the file lives: `docs/` can be written with the Write tool, while `.claude/` needs a `tomlctl` write path.

Coverage: read in full finish-reentry.md §8–9, finish.md steps 8–10 heads, drain.md step 3 "The attempts", view.rs `worker`/`task_block`/`generator_lines`/`design_block`, generated.rs head, generated.md head, write-and-prove.md §1 opening, Outside facts, §3 opening and line 256, and the accretion-guards brief. Checks: `rg docs/references` across claude, tomlctl/src, xtask and scripts; `rg research-methods claude/agents/plan-*`; `git status` on cited paths (clean). Ruled out: a tomlctl promotion verb (none exists); the worker view inlining references (it does not); the attempt schema as the owner writer (it would need run_note.rs changes and worker writes, which S2's apply path does not need). Duplication activation, precedent and S2's apply-side trigger are sibling lenses and were not investigated.
