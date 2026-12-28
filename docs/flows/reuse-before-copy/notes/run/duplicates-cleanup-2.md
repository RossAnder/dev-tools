Verdict: The change writes two rules again, the `:(literal)` prefix for git paths (`xtask/src/migrate/classify.rs:172`) and the `.sha256` sidecar name (`xtask/src/migrate/apply.rs:332`), and all 13 reported copies are still there, `is_not_found` in F489 excepted.

```toml sources
read_at = "e12b9d0b9c1d31f22c6cb2f2090b90cfc9a13ab6"
dirty = ["tomlctl/src/io.rs", "tomlctl/src/json.rs", "tomlctl/src/migrate_support.rs", "tomlctl/src/plan/worktree.rs", "xtask/src/migrate/apply.rs", "xtask/src/migrate/classify.rs"]

[[source]]
path = "xtask/src/migrate/classify.rs"
line = 172
claim = "the migration puts :(literal) before each path it hands to the status read"

[[source]]
path = "tomlctl/src/plan/commit_paths.rs"
line = 263
claim = "the flow commit puts the same prefix before each path it hands to git_status"

[[source]]
path = "tomlctl/src/plan/worktree.rs"
line = 21
claim = "git_status is the one status read both reach, and takes pathspecs as given"

[[source]]
path = "tomlctl/src/integrity.rs"
line = 36
claim = "SIDECAR_SUFFIX and sidecar_path are the recorded home (O113) of the sidecar file's name"

[[source]]
path = "xtask/src/migrate/apply.rs"
line = 332
claim = "the change builds the plan store's sidecar name with a literal .sha256"

[[source]]
path = "tomlctl/src/migrate_support.rs"
line = 257
claim = "read_settings reads and parses settings.json itself; lines 314-315 format it for disk"

[[source]]
path = "tomlctl/src/json.rs"
line = 220
claim = "read_json_file, with format_json_for_disk at 261, the verified read at 281 and the hand-written path walk at 180"

[[source]]
path = "tomlctl/src/io.rs"
line = 668
claim = "the first of the three tagged file reads; the other io.rs copies named below are in the same file"

[[source]]
path = "tomlctl/src/ledgers.rs"
line = 122
claim = "with_borrowed_doc builds the invalid UTF-8 error parse_toml_bytes builds"

[[source]]
path = "tomlctl/src/flow/resolve.rs"
line = 364
claim = "a further verified read under the shared lock, not named in F487"

[[source]]
path = "tomlctl/src/backlog/add.rs"
line = 768
claim = "preview_doc repeats read_or_seed's match, now through the shared is_not_found"

[[source]]
path = "tomlctl/src/cli/dispatch/doc.rs"
line = 145
claim = "the live set closure; the dry run is at 115-118 and the live set-json at 201-206"

[[source]]
path = "tomlctl/src/tasks/update.rs"
line = 206
claim = "the parent-or-working-directory chain outside io.rs"

[[source]]
path = "tomlctl/src/review/verdict.rs"
line = 197
claim = "review verdict resolves --rationale by hand, and --fix-sketch at 207"

[[source]]
path = "tomlctl/src/output.rs"
line = 456
claim = "json_path_mut walks a dotted path to a mutable value; detach at 476 removes the value at one"

[[source]]
path = "tomlctl/src/inputs.rs"
line = 571
claim = "the inputs store stamps last_updated by hand, always as a date"

[[source]]
path = "tomlctl/src/concern_owners.rs"
line = 350
claim = "the owner record stamps last_updated by hand, always as a date"
```

```toml duplicates
[[duplicate]]
what = "That the paths handed to the shared git status read are names, not patterns: each caller puts :(literal) before every path"
copies = ["xtask/src/migrate/classify.rs:172", "tomlctl/src/plan/commit_paths.rs:263"]
home = "tomlctl/src/plan/worktree.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "The name of a store's sidecar: the store's name with .sha256 added"
copies = ["tomlctl/src/integrity.rs:36", "xtask/src/migrate/classify.rs:454", "xtask/src/migrate/classify.rs:316", "xtask/src/migrate/classify.rs:337", "xtask/src/migrate/classify.rs:386", "xtask/src/migrate/apply.rs:238", "xtask/src/migrate/apply.rs:332", "xtask/src/migrate/apply.rs:355", "xtask/src/migrate/apply.rs:379", "xtask/src/migrate/apply.rs:399", "xtask/src/migrate/apply.rs:454", "xtask/src/migrate_transcripts.rs:208"]
home = "tomlctl/src/integrity.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "F358: reading a JSON file with its parse error tagged, and the two-space, newline-ended form it is written in"
copies = ["tomlctl/src/json.rs:220", "tomlctl/src/json.rs:261", "tomlctl/src/migrate_support.rs:259", "tomlctl/src/migrate_support.rs:314"]
home = "tomlctl/src/json.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "F359: reading a file's text with a missing file tagged not_found, and the error for bytes that are not UTF-8"
copies = ["tomlctl/src/io.rs:668", "tomlctl/src/io.rs:758", "tomlctl/src/json.rs:221", "tomlctl/src/io.rs:689", "tomlctl/src/ledgers.rs:122"]
home = "tomlctl/src/io.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "F360: the real path of .claude that a containment check compares with, or the joined path when it does not resolve"
copies = ["tomlctl/src/io.rs:1394", "tomlctl/src/io.rs:1666", "tomlctl/src/io.rs:1843", "tomlctl/src/io.rs:2221"]
home = "tomlctl/src/io.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "F486: the locked read, change and write of a TOML store"
copies = ["tomlctl/src/io.rs:1140", "tomlctl/src/io.rs:1268"]
home = "tomlctl/src/io.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "F487: checking the sidecar and reading the file under one shared lock when verification is asked for, else a plain read"
copies = ["tomlctl/src/io.rs:813", "tomlctl/src/io.rs:831", "tomlctl/src/json.rs:281", "tomlctl/src/flow/resolve.rs:364"]
home = "tomlctl/src/io.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "F488: opening a lock file and waiting for it, with the timeout, the jitter and the interrupted-call rule"
copies = ["tomlctl/src/io.rs:1465", "tomlctl/src/io.rs:1559"]
home = "tomlctl/src/io.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "F489: a missing store starts from its seed, or stays an error under --no-create"
copies = ["tomlctl/src/io.rs:1188", "tomlctl/src/backlog/add.rs:768"]
home = "tomlctl/src/io.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "F490: what one set or set-json assignment writes: parse or coerce the value, then set it at its path"
copies = ["tomlctl/src/io.rs:1331", "tomlctl/src/io.rs:1368", "tomlctl/src/cli/dispatch/doc.rs:117", "tomlctl/src/cli/dispatch/doc.rs:147", "tomlctl/src/cli/dispatch/doc.rs:201"]
home = "tomlctl/src/io.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "F491: the real path of something that may not exist yet, found from its nearest existing ancestor"
copies = ["tomlctl/src/io.rs:2115", "tomlctl/src/io.rs:1720", "tomlctl/src/io.rs:1953"]
home = "tomlctl/src/io.rs"
class = "differs"
shipped = true
older = true

[[duplicate]]
what = "F492: the folder of a path, or the working directory when it names none"
copies = ["tomlctl/src/io.rs:1384", "tomlctl/src/io.rs:1710", "tomlctl/src/io.rs:1772", "tomlctl/src/io.rs:2411", "tomlctl/src/tasks/update.rs:206"]
home = "tomlctl/src/io.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "F494: the value of a prose flag or its -file twin, CRLF folded and trimmed"
copies = ["tomlctl/src/io.rs:460", "tomlctl/src/review/verdict.rs:197", "tomlctl/src/review/verdict.rs:207"]
home = "tomlctl/src/io.rs"
class = "differs"
shipped = true
older = true

[[duplicate]]
what = "F500: walking a dotted path to a mutable JSON value, and removing the value at such a path"
copies = ["tomlctl/src/output.rs:456", "tomlctl/src/output.rs:476", "tomlctl/src/json.rs:171"]
home = "tomlctl/src/convert.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "F502: stamping a store's last_updated with today"
copies = ["tomlctl/src/io.rs:999", "tomlctl/src/inputs.rs:570", "tomlctl/src/concern_owners.rs:349"]
home = "tomlctl/src/io.rs"
class = "differs"
shipped = true
older = true
```

## Answer

- The change removes four copies (the migration's git status read, the gates' glob set, the JSON read before a write, the store names) and leaves no second version of any of them.
- It writes two rules again: `:(literal)` before each path for `git_status`, and `.sha256` for a sidecar's name. Both were also there before it.
- The 13 reported copies all stand, and none is on a line this change wrote. Only part of one has gone: `backlog/add.rs` now imports `is_not_found`, so what is left of F489 is the match around it.
- Three of them already behave differently: F491, where a `..` in the missing part gets past two of the three; F494; and F502, only for a date held as text.
- Two reach further than reported: F487 has a fourth copy in `flow/resolve.rs:364`, and F500 covers the removal as well as the walk, since `output::detach` does all that `unset_at_path_json` does.
- `layout.rs` is unchanged, and `generated.rs` gains only a `Debug` derive. Neither adds a copy.

## Findings

- **Library/API or file**: `xtask/src/migrate/classify.rs:172` `classify`
- **Source**: `tomlctl/src/plan/commit_paths.rs:263`; `tomlctl/src/plan/worktree.rs:21`; `git --literal-pathspecs status … -- 'tomlctl/src/io.rs' 'tomlctl/src/*.rs'` listed `io.rs` alone, though other changed files match the pattern
- **Evidence-grade**: high
- **Finding**: Both callers that narrow `git_status` add the same prefix to each path; have `git_status` take plain paths and read them literally itself.
- **Details**: Neither copy is better: a third caller that forgets the prefix gets patterns without a word, and `uncommitted_paths` needs a doc sentence to warn of it. Passing git's `--literal-pathspecs` before `status` in `git_status` settles it, as `plan/check.rs:1276` and `gate/base.rs:358` do for `ls-files`. Both maps and that sentence then go. `FlowCommit::pathspecs` has no other reader.
- **Counter**: A caller that wants a pattern would invalidate this; the two others pass no path at all.
- **Instances**: `classify.rs:172`, `commit_paths.rs:263`; swept `git_status(` and `:(literal`; complete
- **Impact on plan / report**: small fix in `worktree.rs`, `commit_paths.rs`, `migrate_support.rs` and `classify.rs`.

- **Library/API or file**: `xtask/src/migrate/apply.rs:332` `verify`
- **Source**: `tomlctl/src/integrity.rs:36`, owner record O113; `xtask/src/migrate/classify.rs:453` `sidecar`
- **Evidence-grade**: high
- **Finding**: The change rebuilds the plan store's sidecar name from a literal `.sha256`; the migration should take the name from `integrity.rs`.
- **Details**: `SIDECAR_SUFFIX` is the better copy, being the recorded home, but `integrity` is a private module, so xtask cannot reach it. A public function from a repo-relative name to its sidecar's, built on the constant and exported through `migrate_support`, serves every site. `classify.rs` already has that function, `sidecar`, and passes over it itself at three lines.
- **Counter**: F370 fixed this name inside tomlctl only, and its record does not say whether xtask was left out on purpose.
- **Instances**: `classify.rs` 316, 337, 386, 454; `apply.rs` 238, 332, 355, 379, 399, 454; `migrate_transcripts.rs` 208; swept `.sha256` in the Rust sources of xtask, tomlctl and glimpse; complete for xtask outside tests. `glimpse/src/watch.rs:155` tests for the same suffix.
- **Impact on plan / report**: mechanical fix in five files.

- **Library/API or file**: `tomlctl/src/migrate_support.rs:257` `read_settings`, and `:298` `remove_settings_keys` (F358)
- **Source**: `tomlctl/src/json.rs:220` and `:261`
- **Evidence-grade**: high
- **Finding**: Stands; call `read_json_file` and `format_json_for_disk`, made `pub(crate)`.
- **Details**: The parse error has the same text and tag in both, and the disk form is the same two steps. json.rs has the better copy, since it also tags a missing file, which `read_settings` can turn into `None` with `is_not_found`.
- **Counter**: A settings file that must be written in another form than `json set` writes it would invalidate this; none is documented at either site.
- **Impact on plan / report**: as F358 says; its line is now 257.

- **Library/API or file**: `tomlctl/src/io.rs:668` `read_toml_with_source` (F359)
- **Source**: `tomlctl/src/io.rs:758`, `tomlctl/src/json.rs:221`, `tomlctl/src/io.rs:689`, `tomlctl/src/ledgers.rs:122`
- **Evidence-grade**: high
- **Finding**: Stands; keep the read in `read_toml_str`, renamed, and give the UTF-8 error one function.
- **Details**: The three reads give the same tag and text. `read_toml_str` is the better, since it does nothing else. `ledgers.rs` promises in its comment to fail as `parse_toml_bytes` does, which one function would guarantee.
- **Counter**: `read_optional_table` and `read_toml_reason` also read a file, but report a one-line reason on purpose, so they are not copies.
- **Impact on plan / report**: as F359 says.

- **Library/API or file**: `tomlctl/src/io.rs:1140` `mutate_doc` (F486)
- **Source**: `tomlctl/src/io.rs:1268` `mutate_doc_conditional`
- **Evidence-grade**: high
- **Finding**: Stands; make `mutate_doc` a call of `mutate_doc_conditional` whose closure always returns `true`.
- **Details**: The steps and their order are the same, and with `true` the returned `created` is too. The conditional one is the better, since it covers both cases; the comments worth keeping are in `mutate_doc`.
- **Counter**: Any step in one and not the other would invalidate this; comparing the two bodies found none.
- **Impact on plan / report**: as F486 says.

- **Library/API or file**: `tomlctl/src/io.rs:813` `read_doc` (F487)
- **Source**: `tomlctl/src/io.rs:831`, `tomlctl/src/json.rs:281`, `tomlctl/src/flow/resolve.rs:364`
- **Evidence-grade**: high
- **Finding**: Stands, with a fourth copy; one `verified_read` in io.rs that takes the reader as a closure serves all four.
- **Details**: None is better as it stands, though `read_doc` holds the comment that says why the lock is needed. `resolve.rs` adds a `verifying <path>` context and skips the check for a missing file, so its reader must keep both. `resolve.rs:149` has the same shape around the registry.
- **Counter**: `inputs list` and `owners list` in `cli/dispatch.rs` look alike but list a missing store as empty, so they are left out.
- **Impact on plan / report**: F487 needs `tomlctl/src/flow/resolve.rs` added to its files, or a reason to leave it.

- **Library/API or file**: `tomlctl/src/io.rs:1465` `with_exclusive_lock_at` (F488)
- **Source**: `tomlctl/src/io.rs:1559` `with_shared_lock`
- **Evidence-grade**: high
- **Finding**: Stands; one function with a lock mode.
- **Details**: The open options, the wait loop and the error handling are the same. Only the lock call and three messages differ. The exclusive one is the better base, since it already takes the lock path as an argument.
- **Counter**: The two would need to differ in timeout or retry for this to be wrong; both use `resolve_lock_timeout` and `jittered_delay_ms`.
- **Impact on plan / report**: as F488 says.

- **Library/API or file**: `tomlctl/src/backlog/add.rs:768` `preview_doc` (F489)
- **Source**: `tomlctl/src/io.rs:1188` `read_or_seed`; `tomlctl/src/backlog/add.rs:33`
- **Evidence-grade**: high
- **Finding**: Half done; the match on `OnMissing` is still written in both.
- **Details**: `is_not_found` is shared now, so F489's instruction to delete a private one is out of date. `read_or_seed` is the better home; the shared `seed_if_missing` F489 proposes still fits. `json::verify_and_read_json_or_empty` follows the same policy for JSON, with a different seed type, and is not counted.
- **Counter**: The two readers under the match differ (`read_for_preview` against `read_toml_with_source`), so only the seeding can be shared.
- **Impact on plan / report**: trim F489's edit before it is scheduled.

- **Library/API or file**: `tomlctl/src/io.rs:1325` `compute_set_mutation` (F490)
- **Source**: `tomlctl/src/cli/dispatch/doc.rs:116`, `:145` and `:201`
- **Evidence-grade**: high
- **Finding**: Stands; one function that applies an assignment and returns its plan, called live and in the dry run.
- **Details**: The dry-run loop parses and sets each pair twice, once in the helper's clone and once in its own. The helper is the better copy, since it also notes the old value.
- **Counter**: The live path would then compute an old value it does not use, a small cost.
- **Impact on plan / report**: as F490 says.

- **Library/API or file**: `tomlctl/src/io.rs:1720` `ensure_parent_under_claude` and `:1953` `path_under_root` (F491)
- **Source**: `tomlctl/src/io.rs:2115` `canonical_anchored`
- **Evidence-grade**: high
- **Finding**: Stands and differs; both should call `canonical_anchored`.
- **Details**: `canonical_anchored` is the better: it gives `None` when a missing part is `..`, because `file_name()` has no name for it. The other two climb past the `..` and judge the ancestor, so `.claude/new/../../outside` reads as inside `.claude/` and `create_dir_all` makes the folder outside.
- **Counter**: The scratch run that showed this is F491's own; here it was confirmed by reading only.
- **Impact on plan / report**: the most useful of the reported copies to fix.

- **Library/API or file**: `tomlctl/src/io.rs:1394`, `:1666`, `:1843`, `:2221` (F360) and `:1384`, `:1710`, `:1772`, `:2411` (F492)
- **Source**: the same lines, and `tomlctl/src/tasks/update.rs:206`
- **Evidence-grade**: high
- **Finding**: Both stand; `canonical_claude_dir` and `parent_or_cwd` in io.rs, as the findings say.
- **Details**: The copies are equal, so none is the better. F492 now has four sites in io.rs, not five, since `lock_path_in` uses `canonical_anchored`. `ensure_parent_under_claude` stops when `.claude` does not resolve, so F360 rightly leaves it out.
- **Counter**: Each is three or four lines, so the gain is small.
- **Impact on plan / report**: F492's mention of `lock_path_in` is out of date.

- **Library/API or file**: `tomlctl/src/review/verdict.rs:197` and `:207` `single` (F494)
- **Source**: `tomlctl/src/io.rs:460` `read_prose`
- **Evidence-grade**: high
- **Finding**: Stands and differs; call `read_prose` for both flags.
- **Details**: `read_prose` is the better: it refuses a blank text by the flag's name and tags a missing file `not_found`. The copies pass a blank on and leave a missing file untagged, through `read_flag_file`.
- **Counter**: A blank rationale that must be accepted would invalidate this; it was not checked whether the row check refuses one later.
- **Impact on plan / report**: as F494 says.

- **Library/API or file**: `tomlctl/src/json.rs:171` `unset_at_path_json` (F500)
- **Source**: `tomlctl/src/output.rs:456` `json_path_mut` and `:476` `detach`
- **Evidence-grade**: high
- **Finding**: Stands, and wider than reported: `detach` and `unset_at_path_json` are the same removal, so move one version to `convert.rs`.
- **Details**: Both walk to the parent, remove a key in order or an array slot in range, and do nothing for anything else. `detach` is the better built, on `json_path_mut`; `unset_at_path_json` is the better contract, since it says whether it removed anything. One function with that return serves both. F500's edit shares the walk and leaves the removal written twice.
- **Counter**: `migrate_support::remove_json_path` is not a third copy: it walks objects only and prunes those it empties.
- **Impact on plan / report**: extend F500's edit to `detach`.

- **Library/API or file**: `tomlctl/src/inputs.rs:570` `write` and `tomlctl/src/concern_owners.rs:349` `mutate` (F502)
- **Source**: `tomlctl/src/io.rs:999` `restamp_today`
- **Evidence-grade**: high
- **Finding**: Stands; call `restamp_today`, made `pub(crate)`.
- **Details**: `restamp_today` is the better: it keeps a date held as text as text, where the other two turn it into a date. Both stores are seeded with a date, so only a file edited by hand shows the difference.
- **Counter**: Turning text into a date could be wanted in these two stores; nothing at either site says so.
- **Impact on plan / report**: as F502 says.

Coverage: read the whole diff; no file in it is untracked. Read in full: `worktree.rs`, `layout.rs`, `json.rs`. Read in part: `io.rs` (each reported site and its surroundings), `migrate_support.rs` and `generated.rs` (shipped code), `classify.rs` and `apply.rs` (shipped code, and the new tests in the diff), `gates_config.rs` and `plan/mod.rs` (the diff only), and the cited lines of the other files. Checks run: the owner record for the ten files, the 13 findings, the four workers' notes, the earlier `duplicates-apply-2` note, searches for each repeated literal and helper, and one read-only git status with `--literal-pathspecs`; no build or test. Ruled out: `uncommitted_paths` beside `worktree::uncommitted`, two one-line calls of the same pair; `dry_run_set` beside `dry_run_unset`, which share their read and their output already; the `paths` error text of the four configs that use `PathGlobs`, which only adds the entry's name; the test-only `parse` wrappers in `gates_config.rs` and `generated.rs`, each over its own type; the literal store names in the seed test of `io.rs`, which are its expected values. Seen but outside this change: `plan/approve.rs:435` runs its own `git status` beside `git_status`; `classify.rs:753` and `apply.rs:465` each read a TOML table; `classify.rs:326` and `:366` spell two store paths that `layout.rs` keeps private; `json set --dry-run` never tries the set, so it can preview a path the live write refuses.
