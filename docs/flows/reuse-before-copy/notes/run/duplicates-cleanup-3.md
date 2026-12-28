Verdict: Five duplicates: `backlog check` reads a call's kind and tags by an older rule than the stores now keep (`tomlctl/src/backlog/check.rs:133`), a registry row is dropped by slug in three ways, the edit target is worked out twice, and two test helpers are written again

```toml sources
read_at = "93e2ca77bf4c0b4251575aa6727bb713c31252f0"
dirty = ["tomlctl/src/backlog/add.rs", "tomlctl/src/backlog/edit.rs", "tomlctl/src/backlog/fields.rs", "tomlctl/src/flow/active.rs", "tomlctl/src/flow/doctor.rs", "tomlctl/src/flow/init.rs", "tomlctl/src/plan/view.rs", "tomlctl/src/review/fields.rs", "tomlctl/src/review/schedule.rs", "tomlctl/src/review/store.rs", "tomlctl/tests/layout_stamp.rs", "tomlctl/tests/plan_view.rs"]

[[source]]
path = "tomlctl/src/backlog/check.rs"
line = 133
claim = "the probe compares the given kind as written, and line 139 keeps the given tags as written"

[[source]]
path = "tomlctl/src/backlog/add.rs"
line = 69
claim = "settle_kind now ignores outer spaces"

[[source]]
path = "tomlctl/src/backlog/fields.rs"
line = 226
claim = "settled_entries trims list entries and drops blank ones"

[[source]]
path = "tomlctl/src/flow/doctor.rs"
line = 480
claim = "the prune drops every registry row naming a stale slug, reading the slug itself"

[[source]]
path = "tomlctl/src/flow/active.rs"
line = 549
claim = "flow active remove drops the first row find_slug_index gives"

[[source]]
path = "tomlctl/src/flow/init.rs"
line = 152
claim = "deregister drops the first row find_slug_index gives"

[[source]]
path = "tomlctl/src/review/store.rs"
line = 359
claim = "Finding::edited_paths puts the edit target first, a blank target_file counting as absent"

[[source]]
path = "tomlctl/src/review/fields.rs"
line = 1438
claim = "the edit target rule edited_paths rests on"

[[source]]
path = "tomlctl/src/review/schedule.rs"
line = 725
claim = "interactions works the edit target out by hand; split at line 624 takes the first edited path"

[[source]]
path = "tomlctl/tests/layout_stamp.rs"
line = 87
claim = "contents walks a tree into a map of paths and bytes, folders included"

[[source]]
path = "tomlctl/tests/plan_view.rs"
line = 271
claim = "walk does so for files alone"

[[source]]
path = "tomlctl/tests/plan_task_check.rs"
line = 255
claim = "the same walk as plan_view.rs"

[[source]]
path = "tomlctl/src/flow/doctor.rs"
line = 809
claim = "a new test spells out the default write flags"

[[source]]
path = "tomlctl/src/cli/types/shared.rs"
line = 157
claim = "WriteIntegrityArgs derives no Default"

[[source]]
path = "tomlctl/src/plan/view.rs"
line = 734
claim = "bind_names calls claims::overlaps and claims::owns, and holds no path rule of its own"

[[source]]
path = "docs/flows/reuse-before-copy/notes/run/survey-tomlctl-src-review.md"
line = 213
claim = "the second edit target is on record already"
```

```toml duplicates
[[duplicate]]
what = "reading the kind and tags a backlog call gives: add, edit and seen now ignore outer spaces and blank tags, check compares them as written"
copies = ["tomlctl/src/backlog/add.rs:69", "tomlctl/src/backlog/fields.rs:226", "tomlctl/src/backlog/check.rs:133", "tomlctl/src/backlog/check.rs:139"]
home = "tomlctl/src/backlog/fields.rs"
class = "differs"
shipped = true
older = true

[[duplicate]]
what = "dropping a slug's row from the flow registry: the doctor's prune drops every row naming it, remove and deregister only the first"
copies = ["tomlctl/src/flow/doctor.rs:480", "tomlctl/src/flow/active.rs:549", "tomlctl/src/flow/init.rs:152"]
home = "tomlctl/src/flow/active.rs"
class = "differs"
shipped = true
older = true

[[duplicate]]
what = "a finding's edit target: target_file unless blank, else file"
copies = ["tomlctl/src/review/store.rs:361", "tomlctl/src/review/fields.rs:1438", "tomlctl/src/review/schedule.rs:725"]
home = "tomlctl/src/review/store.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "a test helper that reads a folder tree into a map of paths and bytes, to show a command changed nothing"
copies = ["tomlctl/tests/layout_stamp.rs:87", "tomlctl/tests/plan_view.rs:271", "tomlctl/tests/plan_task_check.rs:255"]
home = "tomlctl/tests/common/mod.rs"
class = "other"
shipped = false
older = true

[[duplicate]]
what = "the default write flags, all five fields spelled out as false in each test module that needs them"
copies = ["tomlctl/src/flow/doctor.rs:809", "tomlctl/src/flow/schema.rs:281", "tomlctl/src/plan/store.rs:536", "tomlctl/src/tasks/store.rs:147", "tomlctl/src/tasks/add.rs:1030", "tomlctl/src/tasks/update.rs:1895", "tomlctl/src/review/store.rs:1632", "tomlctl/src/review/reproduce.rs:422", "tomlctl/src/review/apply.rs:969", "tomlctl/src/backlog/add.rs:819", "tomlctl/src/backlog/add_many.rs:189", "tomlctl/src/backlog/relate.rs:828", "tomlctl/src/backlog/reconcile.rs:572", "tomlctl/src/backlog/triage.rs:1369", "tomlctl/src/backlog/compact.rs:238", "tomlctl/src/agents/record.rs:1347", "tomlctl/src/agents/record.rs:1410", "tomlctl/src/agents/record.rs:1479", "tomlctl/src/agents/record.rs:1573", "tomlctl/src/agents/record.rs:1663", "tomlctl/src/agents/record.rs:1709"]
home = "tomlctl/src/cli/types/shared.rs"
class = "other"
shipped = false
older = true
```

## Answer

1. **A call's kind and tags** (differs). `add`, `edit` and `seen` now ignore outer spaces; `backlog check` does not, so it can miss what `add` would store. The new helpers are better.
2. **Dropping a registry row** (differs). With two rows of one slug, `flow active remove` leaves one and the doctor's prune leaves none. The prune's closure is better.
3. **The edit target** (rule twice, on record in the review survey). `schedule.rs:725` works out what `edited_paths` now gives first. `edited_paths` is better.
4. **The test tree walk** (tests only). `layout_stamp.rs` adds a third one. It is the best of them, since it sees folders too.
5. **The default write flags** (tests only). `doctor.rs:809` adds the 21st test copy. A derived `Default` replaces them all.

None of the seven named findings has a side this change wrote. The change removes the copy F434 names, the prune's own lock and write steps.

## Findings

- **Library/API or file**: `tomlctl/src/backlog/check.rs:133` and `:139` `Probe::new`; `tomlctl/src/backlog/add.rs:69` `settle_kind`; `tomlctl/src/backlog/fields.rs:226` `settled_entries`
- **Source**: `target/debug/tomlctl` in a scratch repository. `add --kind " direction " --tag " ci "` stored `direction` and `ci`. `check --kind " direction "` then left out the `directions` list that `--kind direction` prints, and `check --tag " ci "` gave `"shares": []` where `--tag ci` gave `["tags"]`.
- **Evidence-grade**: high
- **Finding**: Settle the probe's kind and tags as the stored row's are.
- **Details**: `Probe::new` is the one place the flag form and the batch form meet. Pass the tags through `settled_entries` and compare the trimmed kind. Evidence can take `settled_entries` too. The kind gap is new with this change, since `settle_kind` compared the word as written before; the tag gap is older for `add` and new for `seen` and `edit`.
- **Counter**: `check` gives advice and writes nothing, and the kind decides no verdict, so the harm is a missed hint; a comment calling the literal comparison deliberate would settle it, and none was found.
- **Instances**: `check.rs` `Probe::new` only; `rg 'settled\(|settled_entries|FIELD_TAGS|settle_kind' tomlctl/src/backlog`; complete
- **Impact on plan / report**: fix row; file `tomlctl/src/backlog/check.rs`.

- **Library/API or file**: `tomlctl/src/flow/doctor.rs:480` `apply_active_prune`; `tomlctl/src/flow/active.rs:549` `remove`; `tomlctl/src/flow/init.rs:152` `deregister`
- **Source**: the same binary on a registry with two rows of slug `gone`: `flow active remove --slug gone` printed `"removed":true` and left one row; `flow doctor --fix` left `active = []`.
- **Evidence-grade**: high
- **Finding**: Put one function in `active.rs` that drops every row naming one of the given slugs and says whether it dropped any, and call it from all three.
- **Details**: The prune's `retain` is better because no row of the slug survives, but it reads the slug field by hand where `find_slug_index` holds that rule. Keep the prune's own `mutate_doc` call with `OnMissing::Error`: `mutate_active` would create a registry that has gone. `remove` also fills in a missing `schema_version` through `active_array_mut`, which the other two do not.
- **Counter**: `upsert_entry` never writes two rows for one slug, so the difference shows only after a hand edit or a merge of the tracked file.
- **Instances**: the three named; `rg 'find_slug_index|\.retain\(|deregister\(' tomlctl/src`; complete
- **Impact on plan / report**: fix row; files `flow/active.rs`, `flow/init.rs`, `flow/doctor.rs`.

- **Library/API or file**: `tomlctl/src/review/schedule.rs:725` `interactions`; `tomlctl/src/review/store.rs:359` `Finding::edited_paths`; `tomlctl/src/review/fields.rs:1438` `edited_paths`
- **Source**: the three places read; `split` at `schedule.rs:624` already takes the target as `edited_paths().first()`
- **Evidence-grade**: high
- **Finding**: Take the target in `interactions` from `edited_paths().first()`, as `split` does in the same file.
- **Details**: Both trim and both read a blank `target_file` as absent. A small `edit_target` method on `Finding` would serve both callers and name the rule.
- **Counter**: with a blank `file` and no target, `first()` gives an instance path where `interactions` skips the finding; `file` is a required field, so only a damaged row shows it.
- **Instances**: the three named; `rg 'target_file' tomlctl/src`; complete. `review/add.rs:664` `edit_target` asks a different question, whether the target exists yet, and is no copy.
- **Impact on plan / report**: one-line fix in `review/schedule.rs`, on record in the review survey.

- **Library/API or file**: `tomlctl/tests/layout_stamp.rs:87` `contents`; `tomlctl/tests/plan_view.rs:271` `walk`; `tomlctl/tests/plan_task_check.rs:255` `walk`
- **Source**: the three read side by side; the two `walk` functions differ only in their panic texts
- **Evidence-grade**: high
- **Finding**: Move `contents` to `tests/common/mod.rs` and have the other two files call it.
- **Details**: `contents` records folders and skips `.git`, so it also catches a folder left behind. The two callers compare before with after, so the extra folder entries make them stricter. `plan_view` joins the maps of two folders, which still works.
- **Counter**: a caller whose command rightly creates an empty folder or a lock would then fail; only running those two test files settles it.
- **Instances**: the three named; `rg 'read_dir|fn (contents|snapshot|walk)' tomlctl/tests`; complete. `output_options.rs:2159` masks dates and skips stores, `capture_check.rs:73` reads one flat folder, and `common/mod.rs:504` builds a cache key, so they are apart.
- **Impact on plan / report**: tests only; no user sees it.

- **Library/API or file**: `tomlctl/src/flow/doctor.rs:809` in `a_prune_whose_registry_is_gone_reports_it_and_creates_none`; `tomlctl/src/cli/types/shared.rs:157` `WriteIntegrityArgs`
- **Source**: every struct literal ending `no_create: false,` under `tomlctl/src` printed; all hold five times `false`
- **Evidence-grade**: high
- **Finding**: Derive `Default` on `WriteIntegrityArgs` and use it in the tests.
- **Details**: A new flag would otherwise need an edit at each site. No copy is better than another. One shipped site, `tomlctl/src/lib.rs:411`, spells out the same values and can use it too.
- **Counter**: spelling the flags out makes a new flag stop the build at each site, which someone may want for `lib.rs`; no comment says so.
- **Instances**: the 21 test sites in the block and `lib.rs:411`; `rg 'no_create: false,' tomlctl/src`; complete for `src`
- **Impact on plan / report**: many small edits for a small gain; worth doing only with other work on these files.

Coverage: read the whole diff, the four run notes task-156 to task-159, the changed functions with their callers, `plan/claims.rs`, `layout.rs` from `require_migrated` on, `io::mutate_doc` and its helpers, the seven findings, and the owners entries for all 17 files; searched the survey and earlier duplicate notes by keyword only. Checks run: the `rg` searches above and the debug binary in a scratch repository; no build and no test. The named paths hold no untracked file. Ruled out: the layout checks in `init.rs` and `doctor.rs`, which call the one helper at the points where a write would come first; `mutate_active` and the prune both calling `mutate_doc`, since they differ on a missing registry; the trim-and-drop-blanks chain in `settled_entries`, `Finding::edited_paths` and the id readers, one idiom over fields that change apart; the holder order in `view.rs`, which no other place works out; the merge loop and `Group::take` in `schedule.rs`, whose repeat is older and not written by this change; the prose on `fix_files` in `review-apply.md` and `review.md`, which agrees with the code.
