Verdict: The migration discards every `.claude/flows/<slug>/` that has no `plan.toml` (the rule at `tomlctl/src/tasks/store.rs:52`), plus the v1 ledger dirs, the plan docs those flows name and their v1 registry and settings entries. It renames 37 review stores, 2 run dirs and the exclude block, rewrites 108 `[[runs]].command` and 275 `[[finding_links]].store` rows and merges 122 `[[checkpoints]]` into the existing `[[milestones]]`. A repo counts as flow-using when it is a git work tree holding `.claude/flows/`. It is blocked when `plan stage` reports an open run, a review run is unfinished, or `git status` shows a dirty store. The refusal must sit at the store parse and resolve sites (`tasks/schema.rs:853`, `review/store.rs:1286`), because today both fail silently: unknown keys are dropped, and a missing store is auto-created.

```toml sources
read_at = "86f3e39f52ed4e788c854f094a322032594d8ce6"
dirty = ["docs/flows/harness-consolidation/brief.md"]

[[source]]
path = "docs/ideas/consolidation/README.md"
line = 194
claim = "D3 strips v1 tasks fields and renames [[checkpoints]] to [[milestones]]; D4 names; D25 discard rule"

[[source]]
path = "docs/ideas/consolidation/survey-3-tomlctl.md"
line = 313
claim = "S3 §6 migration proposal: store renames, targeted key rewrites, sidecar claim"

[[source]]
path = "tomlctl/src/tasks/store.rs"
line = 52
claim = "is_v2_flow: a flow is v2 iff its dir holds plan.toml"

[[source]]
path = "tomlctl/src/tasks/schema.rs"
line = 853
claim = "from_toml reads only named keys (checkpoints at 872, policy at 948); unknown keys are dropped"

[[source]]
path = "tomlctl/src/review/store.rs"
line = 1286
claim = "resolve() maps --slug/--scope to STORE_FILE/SCOPE_DIR (consts at 53, 55, 59)"

[[source]]
path = "tomlctl/src/review/store.rs"
line = 1616
claim = "mutate_minting auto-creates a missing review store with a schema seed"

[[source]]
path = "tomlctl/src/integrity.rs"
line = 234
claim = "verify_integrity reads only the first token of the sidecar; the basename is never compared"

[[source]]
path = "tomlctl/src/plan/schema.rs"
line = 456
claim = "Run::state: open only when no skip_reason, no finished and no outcome"

[[source]]
path = "tomlctl/src/plan/stage.rs"
line = 63
claim = "plan stage reports open_runs, the probe for a blocked repo"

[[source]]
path = "tomlctl/src/plan/store.rs"
line = 319
claim = "plan_review_state treats an absent review-v2.toml as never reviewed (silent)"

[[source]]
path = "tomlctl/src/plan/lane.rs"
line = 494
claim = "lane reads the review store with .ok(), silently empty when absent"

[[source]]
path = "tomlctl/src/plan/emit.rs"
line = 577
claim = "emit already refuses a finding-link store path of unknown shape"

[[source]]
path = "tomlctl/src/review/facade.rs"
line = 44
claim = "resolve_store opens a [[finding_links]].store string, not-found when absent"

[[source]]
path = "tomlctl/src/flow/tracking.rs"
line = 127
claim = "runs_root creates .implement-v2-runs on demand; PATTERNS at 37 list the old names in the exclude block"

[[source]]
path = "tomlctl/src/flow/tracking.rs"
line = 233
claim = "write_block replaces the marked exclude block, so a rewrite is idempotent"

[[source]]
path = "tomlctl/src/cli/dispatch.rs"
line = 226
claim = "the store-owning group arms (flow, backlog, tasks, agents, inputs, review, plan, gate) in one match"

[[source]]
path = "tomlctl/src/lib.rs"
line = 99
claim = "glimpse's library entry snapshot_if_changed reads tasks.toml with a given root, bypassing the CLI dispatch"

[[source]]
path = "tomlctl/src/plan/view.rs"
line = 832
claim = "deps_note is still printed by plan view"
```

## Answer

The answer covers one repo, as found across the 8 repos under `~/dev` at the commit above.

- **Discard (D25, D1).** Discard every `.claude/flows/<slug>/` with no `plan.toml`, whole: 125 flows across 6 repos, holding ledgers, `tasks.toml`, `agents.toml` and notes, and in dev-tools also `jiggly-exploring-robin`'s `review-v2.toml`, after D16. Also discard `.claude/{reviews,optimise-findings,plan-review-findings}/` and `.claude/{review-ledger,optimise-findings}.toml`. For each discarded flow, discard the file its `context.toml` `plan_path` names and that file's `.premerge.md` and `.revised.md` siblings. Do not discard the whole `docs/plans/`, which holds unreferenced user docs in 4 repos. Drop the `.claude/active-flow.toml` entries for gone slugs, the `plansDirectory` setting in `.claude/settings.json`, and any `inputs.toml` record whose `ledger` is review, optimise or plan-review (none exist today). In every v2 flow, delete `execution-record.toml`, its sidecar and `PROGRESS-LOG.md`.
- **Rename (D4).** Move `<flow>/review-v2.toml` and its sidecar to `review.toml`: 37 stores. Move `.claude/review-v2/` to `.claude/review/` (no repo has one today). Move `.review-v2-runs/` to `.review-runs/` and `.implement-v2-runs/` to `.implement-runs/`; both are self-ignoring and untracked, and 5 repos have each. Rewrite the local-mode `.git/info/exclude` block; tradewinds-portal has one.
- **In-store rewrites.** Review stores: `[[runs]].command` drops `-v2` (108 rows), and `exported`, `exported_as` and `export_ledger` are settled per D15 (0 rows outside dev-tools). Task stores: `[[finding_links]].store` points at the new path (275 rows). Every other old-name hit is free text: `rationale`, `reason`, `citation`, accept `check` strings, applied requests' `from`, plan `[[run]].workflow`, backlog `origin`. Leave those as history.
- **D3.** Strip `plan_path`, `last_import_refs`, `minted_refs`, `import_overrides`, `[policy]` and the row fields `phase`, `phase_depth`, `heading_depth`, `deps_note` and `acceptance`. Merge `[[checkpoints]]` `{id, rationale}` into the `[[milestones]]` row with the same id; in all 44 v2 stores the two id lists are identical and in the same order, so this is a zip. Keep `file_notes` and `backlog_links`: v2 writes them.
- **Flow-using, blocked or skipped.** A repo is flow-using when it is a git work tree (`.git` is a directory, so linked worktrees are skipped) that holds `.claude/flows/`. tw-orchestrator has only `.claude/plans` and `docs/plans`, so it is correctly not flow-using. A repo is blocked when any of these holds:
  - a v2 flow's `plan stage` shows non-empty `open_runs`;
  - a review `[[runs]]` row has an empty `finished`;
  - `git status --porcelain` lists a dirty path the migration would touch;
  - a store fails `--verify-integrity`.

  Today 3 repos are dirty: advantage-portal-feeds, partnerhub_pages and reportdesignkit. In a local-mode repo the stores are ignored, so the dirty test cannot see them.
- **Refusal sites.** Put the check in `tasks::schema::from_toml` (old keys or a version below a new floor) and in `review::store::resolve`, `review::facade::resolve_store` and `flow::tracking::runs_root` (the old-name sibling exists). The silent readers sit downstream of those: `plan/store.rs:319`, `plan/lane.rs:494`, `plan/view.rs:354` and `review/stats.rs:273`. A single check before `cli/dispatch.rs:226` would also work, but it misses glimpse's library entry points (`lib.rs:99`, `lib.rs:155`).

## Findings

- **Library/API or file**: `tomlctl/src/tasks/schema.rs:853` `from_toml`
- **Source**: file read; `checkpoints` is read at 872 and `policy` at 948, and nothing else reads unnamed root keys
- **Evidence-grade**: high
- **Finding**: Once D3 removes these reads, the new binary would silently drop an unmigrated store's `[[checkpoints]]` and `[policy]`, and its next write would erase them. `from_toml` must refuse an old-shape store with an error that names the migration call.
- **Details**: `to_toml` stamps `schema_version` from the store's content, so an old binary already refuses a newer store (line 865). There is no reverse guard. The simplest refusal is a new floor version that the migration stamps unconditionally; checking for the `checkpoints`, `policy` or `plan_path` key also works. glimpse's `snapshot_if_changed` (`lib.rs:99`) reaches the same parse, so this one site covers glimpse.
- **Counter**: This is wrong if the D3 work keeps a typed reader for `[[checkpoints]]` and `[policy]` that errors on their presence, rather than deleting it.
- **Impact on plan / report**: The rename milestone adds an explicit old-shape refusal in `tasks/schema.rs`, and the migration must transform raw `toml::Value`, never the new `from_toml`.

- **Library/API or file**: `tomlctl/src/review/store.rs:1286` `resolve`, `:1616` `OnMissing::Create`
- **Source**: file read
- **Evidence-grade**: high
- **Finding**: In an unmigrated repo, a review write (`review run start`, `add`) would auto-create an empty `review.toml` next to the old `review-v2.toml`, splitting the findings between two files. `resolve` must refuse when the old-name sibling exists.
- **Details**: `mutate_minting` seeds a missing store unless `--no-create` is passed. A refusal on reads alone (`load` returns `not_found`) leaves the writers silent. Five more copies of the name repeat the hazard as silent absences that refuse nothing:
  - `plan/store.rs:33`, which `plan_review_state` uses at 319 (an absent store means never reviewed);
  - `plan/lane.rs:44` and `:494` (`.ok()`);
  - `plan/emit.rs:554-557`;
  - `plan/claims.rs:124`;
  - `store_guard.rs:145,165`.

  One shared constant and resolver lets a single check cover all of them.
- **Counter**: This is wrong if every review writer is called with `--no-create`. The engines do not pass it; checked by reading `review/store.rs:1611-1617`.
- **Instances**: the sites listed in Details, found with `rg 'review-v2' tomlctl/src`. The list is complete for non-test code.
- **Impact on plan / report**: The refusal belongs in the one review-store resolver, which the name-constant consolidation in W6 creates anyway.

- **Library/API or file**: `tomlctl/src/integrity.rs:234` `verify_integrity`
- **Source**: file read
- **Evidence-grade**: high
- **Finding**: S3 §6 claims that a `git mv`'d sidecar fails `--verify-integrity` because it embeds the basename. That is wrong: only the first whitespace token, the hex digest, is compared.
- **Details**: Sidecars still need regenerating, because the content rewrites (`command`, `store`, D3) change the hash. The stale basename (`76fd…  review-v2.toml`) is cosmetic. Writing each store through tomlctl's own writer (`io::write_sidecar_for`) keeps CRLF handling identical; a `sha256sum` rebuild does not.
- **Counter**: This is wrong if some other verifier, such as the pre-commit sidecar check, compares the basename; `.githooks/pre-commit` was not read.
- **Impact on plan / report**: The basename rewrite is not a correctness requirement. The sidecar is regenerated from the rewritten bytes.

- **Library/API or file**: v1 plan docs, `docs/plans/` in 6 repos
- **Source**: `git ls-files docs/plans` against every `.claude/flows/*/context.toml` `plan_path`, per repo
- **Evidence-grade**: high
- **Finding**: Deleting `docs/plans/` wholesale would destroy user documents in other repos, such as reportdesignkit's `Notes.md` and `architecture-gaps-deep-dive.md` and strapi-server's `SemanticEmbeddingInitialResearch.md`. Discard only each v1 flow's `plan_path` and its `.premerge.md` and `.revised.md` siblings, and report the rest.
- **Details**: Tracked files not named by any `plan_path`, by repo:

  | Repo | Unreferenced files |
  |---|---|
  | dev-tools | 28 |
  | reportdesignkit | 21 (including `archive/`) |
  | strapi-server | 9 |
  | partnerhub_pages | 6 |
  | my-advantage-tech | 1 |

  The sibling suffixes are v1 `/review-plan` outputs. dev-tools also moves its D19 keepers first.
- **Counter**: This is wrong if the user rules that D25's "same rule as here" means deleting the whole directory in every repo.
- **Impact on plan / report**: The discard rule for plan docs is keyed on `plan_path`, not on the directory.

- **Library/API or file**: blocked-repo detection, `tomlctl/src/plan/schema.rs:456` `Run::state`, `plan/stage.rs:63`
- **Source**: `tomlctl plan stage --slug <s>` over all 44 v2 flows. The only open run is `dev-tools/harness-consolidation` `["investigate"]`. A raw count of `finished = ""` reports 7 in dev-tools, because skipped rows carry it too.
- **Evidence-grade**: high
- **Finding**: Test for an open run with `RunState`, through `plan stage` or `store::open_runs`, never by text match. Plan A's own flow will hold an open `implement:` run while its rename milestone runs the migration, so dev-tools blocks itself unless the rule exempts the calling flow or the migration runs after the run closes.
- **Details**:
  - Review runs are open while `finished` is empty (`review/survey.rs:71`); there are 0 today.
  - Dirty stores today: advantage-portal-feeds and partnerhub_pages each have 2 `context.toml` closures with sidecars. reportdesignkit has those plus `csharp-print-runtime/agents.toml`.
  - In local mode, tradewinds-portal's stores show as `!!` (ignored), so it can never look dirty.
  - All 37 review stores and 44 task stores pass `--verify-integrity`.
  - tieout holds a stale `tomlctl gate base` worktree under `~/.cache/tomlctl/base/`.
- **Counter**: This is wrong if the rename milestone closes Plan A's implement run before migrating dev-tools; `implement-v2-engine`'s run-milestone order was not read, since that is the engine-self-edit lens.
- **Impact on plan / report**: The migration's blocked rule and the order of Plan A's last milestone have to be decided together.

- **Library/API or file**: D3 data, the `tasks.toml` of all 44 v2 flows
- **Source**: id lists of `[[checkpoints]]` and `[[milestones]]` compared per store, with no mismatch. A non-default scan of the row fields found 1 hit. `grep -c` counted the arrays.
- **Evidence-grade**: high
- **Finding**: The merge of `[[checkpoints]]` into `[[milestones]]` is a lossless zip that adds `rationale` to each milestone row. The strip loses exactly one authored value, a `deps_note` in `reportdesignkit/.claude/flows/plan-route/tasks.toml`, which `plan view` still prints (`plan/view.rs:832`).
- **Details**: There are 122 checkpoint rows. Every `plan_path`, `last_import_refs`, `minted_refs` and `import_overrides` value is empty, so the strip loses nothing there. `file_notes` (1,632 rows) and `backlog_links` (137 rows) are written by v2 (`review/schedule.rs:1041`, `plan/approve.rs:548`) and must not be on the strip list. Whether the row key `checkpoint` and the `--checkpoint` flag become `milestone` is a separate call for the planner.
- **Counter**: This is wrong if a v2 store exists outside these 8 repos, for example in csharp-print-runtime if that is a separate clone; the scan covered only `~/dev/*`.
- **Impact on plan / report**: D3 can ride the same migration without risk. Report the single `deps_note` to the user.

Coverage: The following were read in full or in the relevant part:
- `README.md`, `plan-input.md`, `survey-3` §3–§8 and `survey-5` §0–§1.8;
- `store_guard.rs`, `review/store.rs` (constants, `resolve`, `load`, `mutate`), `tasks/store.rs` (resolver), `tasks/schema.rs` (`Store`, `from_toml`, `to_toml`), `plan/store.rs` (`resolve`, review state, `open_runs`);
- `plan/schema.rs` (`Run`, `RunState`), `flow/tracking.rs` (`PATTERNS`, `runs_root`, block), `integrity.rs` (`verify`), `cli/dispatch.rs` (`run`), `lib.rs` (entry points), `review/facade.rs` (`resolve_store`).

Checks run: a filesystem and git census of the 8 repos under `~/dev` (v1 and v2 flow counts, file kinds, review commands, `finding_links`, checkpoints, dirty paths, ignore rules, exclude blocks, worktrees), `tomlctl plan stage` on every v2 flow, and `tomlctl validate --verify-integrity` on every v2 store. Ruled out:
- context `[artifacts]` and `[tasks]` rewrites, which depend on which readers W7 cuts (`flow/resolve.rs:671`, `flow/doctor.rs:559`), so they belong to the planner, not the inventory;
- historical free-text name hits, which no code reads;
- `agents.toml` hits, which are summaries only;
- `.claude/plans/`, which is Claude Code's plan-mode output and not flow data (tw-orchestrator has it with no flows).

Tangential: repo `.gitignore` lines naming the old run dirs (advantage-portal-feeds:42, partnerhub_pages:127, tieout:20, dev-tools:50) become dead after the rename; the new dirs ignore themselves.
