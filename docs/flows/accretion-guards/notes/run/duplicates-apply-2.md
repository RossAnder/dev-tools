Verdict: Yes, eight duplicates: three in Rust logic worth fixing (the cell-return entry at `tomlctl/src/review/add.rs:290` and `:865`, the folder guess at `tomlctl/src/concern_owners.rs:177`, the exclude-block reader at `xtask/src/migrate/apply.rs:169`), three in engine prose, and two minor ones in `xtask/src/migrate/apply.rs`; no owner-record entry is written again.

```toml sources
read_at = "16e2b8369e09b762c897e44ae8fdf186c0b83812"
dirty = ["claude/skills/implement-engine/references/duplicate-check.md", "claude/skills/implement-engine/references/replan.md", "claude/skills/plan-engine/references/elaborate.md", "claude/skills/review-engine/references/agent-waves.md", "claude/skills/review-engine/references/triage-and-close.md", "claude/skills/tomlctl/references/review-dispositions.md", "claude/skills/tomlctl/references/review.md", "tomlctl/src/concern_owners.rs", "tomlctl/src/generated.rs", "tomlctl/src/review/add.rs", "xtask/src/migrate/apply.rs", "xtask/src/migrate/classify.rs"]

[[source]]
path = "tomlctl/src/review/add.rs"
line = 290
claim = "refuse_sealed builds the id, kind, severity, route, summary entry by hand"

[[source]]
path = "tomlctl/src/review/add.rs"
line = 865
claim = "cell_return_entry builds the same entry and also sets same_as"

[[source]]
path = "tomlctl/src/concern_owners.rs"
line = 177
claim = "path_globs re-derives when is_folder guessed"

[[source]]
path = "tomlctl/src/generated.rs"
line = 76
claim = "is_folder owns the slash, disk, then extension rule"

[[source]]
path = "xtask/src/migrate/apply.rs"
line = 169
claim = "block_patterns is a new reader of the exclude block's markers"

[[source]]
path = "xtask/src/migrate/classify.rs"
line = 683
claim = "exclude_block already locates the same block; walk_files at line 281 already walks a tree for repo-relative files"

[[source]]
path = "xtask/src/migrate/discard.rs"
line = 65
claim = "remove_path already removes a file and tolerates a missing one"

[[source]]
path = "claude/skills/implement-engine/references/replan.md"
line = 126
claim = "states which holders a minted row needs, and line 132 the edge a later holder gains"

[[source]]
path = "claude/skills/implement-engine/references/duplicate-check.md"
line = 40
claim = "states the same two rules in full"

[[source]]
path = "claude/skills/implement-engine/references/apply-rows.md"
line = 153
claim = "points at the needs rule instead of restating it"

[[source]]
path = "claude/skills/tomlctl/references/review.md"
line = 169
claim = "the Routing section states that a converted finding never goes to the checker"

[[source]]
path = "claude/skills/tomlctl/references/review-dispositions.md"
line = 95
claim = "states the converted row's route again"

[[source]]
path = "claude/skills/review-engine/references/triage-and-close.md"
line = 153
claim = "states it again"

[[source]]
path = "claude/skills/review-engine/references/agent-waves.md"
line = 172
claim = "states it twice in one paragraph"

[[source]]
path = "claude/skills/plan-engine/references/elaborate.md"
line = 244
claim = "states how to settle plan/spec-no-precedent"

[[source]]
path = "claude/skills/plan-engine/references/prove.md"
line = 15
claim = "already states how to settle plan/spec-no-precedent"
```

## Answer

1. Cell-return entry: `add.rs:290-296` and `add.rs:865-885`. Home: `cell_return_entry`.
2. Folder guess: `concern_owners.rs:177` repeats the rule of `generated.rs:76-82`. Home: `generated.rs`.
3. Exclude-block reader: `apply.rs:169-175` and `classify.rs:688-695`. Home: one function in `xtask/src/migrate/mod.rs`, beside the marker constants.
4. `needs` follows the files: `replan.md:126,132` and `duplicate-check.md:40`. Home: `replan.md`.
5. A converted finding never goes to the checker: `review.md:169`, `review-dispositions.md:95`, `triage-and-close.md:153`, `agent-waves.md:172`. Home: `review.md`, Routing.
6. Settling `plan/spec-no-precedent`: `elaborate.md:244` repeats `prove.md:15`. Home: `prove.md`, 4a.
7. Failing-migration test fixture: `apply.rs:912-930` and `:948-965`. Home: one helper in that test module.
8. File walk and tolerant remove: `apply.rs:111-136` beside `classify.rs:281-297`, and `apply.rs:87-93` beside `discard.rs:65-85`. Minor; the walk's error handling differs.

Owner record: O1 and O2 were checked; the change repeats neither.

## Findings

- **Library/API or file**: `tomlctl/src/review/add.rs:290` `refuse_sealed`, and `:865` `cell_return_entry`
- **Source**: both functions read; `git diff HEAD -- tomlctl/src/review/add.rs` adds `summary` to each
- **Evidence-grade**: high
- **Finding**: One entry shape is built in two places, so this change had to add `summary` twice; build the sealed entry through `cell_return_entry`.
- **Details**: The copies already differ: `cell_return_entry` sets `same_as: true` and `refuse_sealed` never does. The home takes a JSON row and the sealed path holds a store `Finding`, so the home needs plain arguments or a small adapter.
- **Counter**: Invalid if a sealed cell's reply is meant to omit `same_as`; no comment at either site says so.
- **Instances**: `add.rs:refuse_sealed`, `add.rs:cell_return_entry`; sweep `cell_return_entry|refuse_sealed` and a read of the file's diff; complete for this file
- **Impact on plan / report**: one fix row, one file

- **Library/API or file**: `tomlctl/src/concern_owners.rs:177` `path_globs`
- **Source**: `tomlctl/src/generated.rs:73-82`
- **Evidence-grade**: high
- **Finding**: `path_globs` tests for no trailing slash and nothing on disk to learn that `is_folder` guessed; have `generated.rs` report the guess.
- **Details**: `is_folder` decides by slash, then disk, then extension. The new condition restates its first two steps, so a change to that order would silently break the caller. A function there returning file, folder or guessed folder, with `is_folder` built on it, holds the rule once.
- **Counter**: Invalid if the caller's condition is meant to differ from `is_folder`'s; its comment, "the folder is a guess", says it is the same rule. The two disk calls also differ on a metadata error other than not found.
- **Instances**: `concern_owners.rs:path_globs`, `generated.rs:is_folder`; sweep `is_folder\(`; complete
- **Impact on plan / report**: one fix row, two files

- **Library/API or file**: `xtask/src/migrate/apply.rs:169` `block_patterns`
- **Source**: `xtask/src/migrate/classify.rs:683-707`; `tomlctl/src/flow/tracking.rs:338-362`
- **Evidence-grade**: high
- **Finding**: The change adds a second reader of the local-mode exclude block to the migrate module; share one.
- **Details**: `block_patterns` yields the lines between the markers, while `classify::exclude_block` finds the same block by substring and then tests it with `contains`. Move `block_patterns` to `xtask/src/migrate/mod.rs`, which holds both marker constants, and have `exclude_block` test its lines. `tracking.rs:strip_block` does the inverse job inside tomlctl and is not a copy.
- **Counter**: Invalid if `exclude_block` must match a marker that is not a whole line; nothing at the site says so.
- **Instances**: `apply.rs:block_patterns`, `classify.rs:exclude_block`; sweep `EXCLUDE_BLOCK_|BLOCK_START|BLOCK_END`; complete
- **Impact on plan / report**: one fix row, files `apply.rs`, `classify.rs`, `mod.rs`

- **Library/API or file**: `claude/skills/implement-engine/references/duplicate-check.md:40`
- **Source**: `claude/skills/implement-engine/references/replan.md:126-132`
- **Evidence-grade**: high
- **Finding**: Both files gained the same two rules in this change; keep them in `replan.md` and point to them.
- **Details**: The rules are to count only holders in this milestone or already `done`, and to give each unfinished later holder the new row in its `needs`. `apply-rows.md:153` and `visual.md:228` already write only that `needs` follows the files as that section says. `requests.md:141` holds an older statement of the second rule for granted rows, which was there before.
- **Counter**: Invalid if the duplicate check needs a different rule from other minted rows; the two texts agree in substance.
- **Instances**: `duplicate-check.md:40`, `replan.md:126`, `replan.md:132`; sweep `later milestone|later-milestone|latest holder|latest row already|needs. follows` over `claude/`; complete
- **Impact on plan / report**: one prose fix

- **Library/API or file**: `claude/skills/tomlctl/references/review.md:169`
- **Source**: the diff of the four files; the code that decides it is `tomlctl/src/review/triage.rs:1263`
- **Evidence-grade**: high
- **Finding**: The change writes the converted finding's route in four documents; state it in `review.md`, Routing, and trim the rest.
- **Details**: `agent-waves.md:172` says it twice, since "one verifier ... always" already covers "never a checker". `review-dispositions.md:95` and `triage-and-close.md:153` each restate it, and neither instruction there depends on it.
- **Counter**: Invalid if each reader sees only its own file and must know the route; the engine steps say to dispatch a verifier without it.
- **Instances**: `review.md:169`, `review-dispositions.md:95`, `triage-and-close.md:153`, `agent-waves.md:172`; sweep `never (routed )?(to )?(the|a) checker|converted_from` over `claude/`; complete
- **Impact on plan / report**: one prose fix, low priority

- **Library/API or file**: `claude/skills/plan-engine/references/elaborate.md:244`
- **Source**: `claude/skills/plan-engine/references/prove.md:15`, unchanged by this work
- **Evidence-grade**: high
- **Finding**: The added sentence restates how to settle a `plan/spec-no-precedent` warning; point to `prove.md`, section 4a.
- **Details**: Both say to name what the task extends, or that none was found with the search that was run. `elaborate.md` already links to `prove.md` sections 4a, 4b and 4d for other steps.
- **Counter**: Invalid if elaboration settles the warning differently; the two texts agree.
- **Instances**: `elaborate.md:244`, `prove.md:15`; sweep `spec-no-precedent` over `claude/`; complete
- **Impact on plan / report**: one-line prose fix

- **Library/API or file**: `xtask/src/migrate/apply.rs:912` and `:948`, two new tests
- **Source**: both tests read
- **Evidence-grade**: high
- **Finding**: Both new tests build the same local-mode repository with a good `a.toml` and a refused `b.toml`; extract one fixture helper.
- **Details**: The config call, exclude text, both scope stores and the `with_flow` switch are the same; the second test also adds two flow stores. The older test at `:873` holds the same exclude text and refused-store literal and could use the helper's constants.
- **Counter**: Invalid if the first test must run without the extra flow stores; nothing in its name or assertions says so, but it was not run with them.
- **Instances**: `apply.rs:912-930`, `apply.rs:948-965`; sweep `flowStores|id = 4`; complete
- **Impact on plan / report**: test-only fix, one file

- **Library/API or file**: `xtask/src/migrate/apply.rs:111` `created_files`, and `:87` in `apply`
- **Source**: `xtask/src/migrate/classify.rs:281-297` `walk_files`; `xtask/src/migrate/discard.rs:65-85` `remove_path`
- **Evidence-grade**: medium
- **Finding**: `created_files` walks a tree for repo-relative regular files as `walk_files` does, and the stamp removal repeats the missing-is-fine match of `remove_path`; reuse both if the fix stays small.
- **Details**: `walk_files` skips read errors, while `created_files` returns them so the failure report can say its list is incomplete, so sharing needs a fallible walk that `walk_files` wraps. `remove_path` is private to `discard.rs` and would need wider visibility.
- **Counter**: The error handling of the walk is a real difference, so leaving the two walks apart is defensible.
- **Instances**: `apply.rs:created_files`, `classify.rs:walk_files`; `apply.rs:apply`, `discard.rs:remove_path`; sweeps `fn walk_files|fn copy_tree|fn snapshot` and `NotFound` over `xtask/src`; complete
- **Impact on plan / report**: optional

Coverage: read the full `git diff HEAD` of the listed files, and the cited functions rather than whole files; `stage.rs` and `escalation.rs` have no diff, and none of the listed files is untracked. Ran `tomlctl owners list` once without `--touching`, which prints every entry (O1, O2). Nothing was built or tested. Ruled out: `one_line`, `parse_toml_reason`, `schema_seed`, `in_deferred_milestone`, `directory_rename`, `sign_commits`, `owner_rows` and `OWNERS_STORE`, which remove copies; the `caught` block in `review-pipeline.js`, a registered shared block; `pi` added to `.claude/gates.toml`, the pre-commit hook and `gate-stamp.sh`, three lists with different jobs that existed before; the feature row in `tomlctl/README.md` and `capabilities.md`, the cell-return shape in the review references, and the retry example in `cold-read.md` and `write-and-prove.md`, all repeated before this change; `deferring` and `approved_plan` in `plan_check.rs`, extracted here while older inline copies remain; the schema version set over `schema_seed` in `concern_owners.rs`, which follows `review/store.rs`; the whitespace folds in `glimpse/src/transcript.rs:389` and `glimpse/src/view/inbox.rs:493`, which this change does not touch.
