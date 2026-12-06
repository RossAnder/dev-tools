Verdict: Add an ignored-only overlay to `gate base add` (git lists the files, wholly ignored dirs linked, files copied), check every link/overlay against the rev before `git worktree add` (base.rs:35 runs before the refusal at base.rs:69), default the tree to a per-repo user-cache root, record a milestone `base_cleanup` the engine runs before `remove`, expose the pre-flight as `--dry-run` for Prove; skip a base rerun mechanically only when every failure sits in a file absent at HEAD, never merely "changed".

```toml sources
read_at = "923b8f4ae4f2becf50f0bdd93e4df83dbd17ed36"
dirty = []

[[source]]
path = "tomlctl/src/gate/base.rs"
line = 35
claim = "add runs git worktree add before any link or copy is checked"

[[source]]
path = "tomlctl/src/gate/base.rs"
line = 69
claim = "a --link whose path the checkout already holds is refused, after the worktree exists, with no rollback"

[[source]]
path = "tomlctl/src/gate/base.rs"
line = 332
claim = "remove unlinks every symlink/junction under the tree without descending, so linked subdirectories inside an overlay are safe to remove"

[[source]]
path = "tomlctl/src/gate/base.rs"
line = 366
claim = "directories are linked as junctions on Windows (no privilege); files are only ever copied"

[[source]]
path = "tomlctl/src/plan/milestone.rs"
line = 145
claim = "base_paths checks only repo-relative form and duplicates; nothing checks a base declaration against git at plan time"

[[source]]
path = "tomlctl/src/plan/emit.rs"
line = 299
claim = "gate-list prints base.links and base.copies from the milestone spec; the place a new overlay/cleanup field would surface"

[[source]]
path = "tomlctl/src/plan/gate/record.rs"
line = 495
claim = "a base Fail with no ids marks every failed id base-failing and, for a gate, base_whole_failed: a rerun of a test file absent at base that errors whole is misread as a base failure"

[[source]]
path = "tomlctl/src/plan/gate/record.rs"
line = 513
claim = "is_base_failure returns false when base_checked is false, so a skip: line already records a failure as the milestone's own"

[[source]]
path = "claude/skills/implement-v2-engine/references/gate-fix.md"
line = 23
claim = "the base tree is provisioned at <scratch>/base-<id>-<n>, i.e. on the session scratchpad"

[[source]]
path = "claude/skills/implement-v2-engine/references/gate-fix.md"
line = 28
claim = "step 4 already turns a rerun that failed before its tests into a skip: line by judgement"

[[source]]
path = "claude/skills/implement-v2-engine/references/gate-fix.md"
line = 37
claim = "remove is the only cleanup step; it knows nothing outside the tree"

[[source]]
path = "claude/skills/plan-v2-engine/references/prove.md"
line = 71
claim = "gate probes run at Prove, and tomlctl never runs a stored command itself"

[[source]]
path = "claude/skills/plan-v2-engine/references/write-and-prove.md"
line = 74
claim = "planner guidance for --base-link / --base-copy, which names no overlay"

[[source]]
path = ".implement-v2-runs/postmortem-2026-12/01-gates.md"
line = 151
claim = "section 1.5: base reruns per milestone; A, C, F failing files were new; E needed a hand skip for a spec absent at base"

[[source]]
path = ".implement-v2-runs/postmortem-2026-12/01-gates.md"
line = 382
claim = "section 4.3: samples link refused, tmpfs quota on cold build, nine test databases left behind, proposed overlay and skip rule"

[[source]]
url = "https://github.com/git/htmldocs/blob/gh-pages/git-ls-files.adoc"
claim = "--ignored shows only ignored files and needs an --exclude* option; --directory collapses a wholly-other directory to its name with a trailing slash"
```

## Answer

1. **Overlay.** Add `gate base add --overlay <dir>` (milestone `base_overlays`, `--base-overlay`). For each one, in the main tree run `git ls-files -z --others --ignored --exclude-standard --directory -- <dir>`. Use **ignored only**: untracked files that are not ignored are probably the milestone's own new files and must never reach the base. Entries ending in `/` are directories that are wholly ignored: link them with the existing `link_dir`, which makes a junction on Windows, so no file-symlink privilege is needed. Copy each listed file. `remove` needs no change, because `unlink_all` drops nested links and the copies are plain files. Probed on git 2.56.1 against a similarly shaped `samples/` layout.
2. **Check before the worktree exists.** Before `git worktree add` (base.rs:35), resolve every `--link` against `git cat-file -e <rev>:<path>`. A link path that is present at the rev is refused, and the message names `--overlay`. An overlay path that is absent at the rev is refused, and the message names `--link`. Check source existence and kind the same way. That ordering is the rollback: nothing is created before a refusal. A worktree-step failure after that point still runs the `remove` path. `--dry-run` is the same pre-flight with no worktree, and it prints `{linked, overlaid, copied, missing, refused}`. Prove runs it as a gate probe for each milestone that has base paths, as `--rev HEAD`. Because the real base is a later commit, the gate-time pre-flight still has to run. `plan milestone add|update` can make the cheap version of the check (`git ls-files -- <link>` non-empty means refuse) at write time.
3. **Off tmpfs.** When `--at` is omitted, tomlctl picks `<cache>/tomlctl/base/<repo-hash>/<name>`, where `<cache>` is `$XDG_CACHE_HOME`, else `$HOME/.cache`, and on Windows `%LOCALAPPDATA%`. No new crate is needed, since tomlctl has no `dirs` dependency. In `gate-fix.md` step 2, change `<scratch>/base-…` to that default. Do not put the tree under the repo's `.implement-v2-runs/`: node and cargo walk up parent directories and would find the main tree's `node_modules` and workspace. For compiled stacks, a persistent `CARGO_TARGET_DIR=<cache>/…/target` placed beside the trees makes the second base rerun incremental. Using the main tree's `target/` would invalidate its fingerprints.
4. **State left outside the tree.** Add a milestone `base_cleanup` command string, printed by `gate-list` under `base`. The engine runs it from the tree after the base dispatch and before `gate base remove`, whatever the outcome, because tomlctl never runs stored commands (prove.md:71). `gate-fix.md` should say that a base run of a suite with external state leaves that state behind unless a cleanup is declared.
5. **Mechanical skip.** This is sound only for files **absent at `HEAD`**, i.e. new in the milestone. A failure in a file the milestone *modified* can predate the milestone, so the postmortem's "untracked or modified" rule is wrong for modified files. Attribution of failures to files is the hard part, because nothing records a file per failed id. Two cases are mechanical:
   - A failed id that embeds a repo path, as vitest, jest and pytest ids do.
   - A whole-command format or lint failure whose tail names only repo paths.

   If every such path fails `git cat-file -e HEAD:<path>` while existing on disk, emit `skip:`. A skip already makes the failure the milestone's own (record.rs:513). Nextest ids do not name files and never qualify. This also stops the E hazard: rerunning an absent spec errors as a whole, and record.rs:495 would misread that as a base failure. A command with mixed failures reruns only its ids that are not new.

## Findings

- **Library/API or file**: tomlctl/src/gate/base.rs:69 `add`
- **Source**: base.rs:35 and base.rs:69. The postmortem §4.3 log shows B and D were refused.
- **Evidence-grade**: high
- **Finding**: A `--link` to a folder whose checkout already holds tracked files can never succeed, and the refusal leaves a worktree behind. Add the ignored-only `--overlay` and move every validation ahead of `git worktree add`. needs-plan
- **Details**: `refuse_occupied` checks only `--at`. The link check `fs::symlink_metadata(&dst).is_ok()` runs after the checkout exists. The overlay listing is `git ls-files -z --others --ignored --exclude-standard --directory -- <dir>`. Wholly ignored directories (trailing `/`) go through `link_dir`, and files go through `fs::copy`. The change touches `tomlctl/src/gate/base.rs`, `tomlctl/src/cli/types/cmd.rs` (`GateBaseAddArgs`), `tomlctl/src/plan/milestone.rs`, `tomlctl/src/tasks/schema.rs` (a `base_overlays` field), `tomlctl/src/plan/emit.rs`, `claude/skills/tomlctl/references/plan.md`, `claude/skills/implement-v2-engine/references/gate-fix.md` and `claude/skills/plan-v2-engine/references/write-and-prove.md`.
- **Counter**: Overlay is unsafe if a git version lists files that are *not* ignored under `--ignored`. Probed on 2.56.1, the scratch repo listed only ignored entries, and the git-ls-files docs say "Show only ignored files".
- **Impact on plan / report**: This is one milestone covering the schema field, the verb and the doc. The dry-run and the plan-time refusal ride on the same pre-flight function.

- **Library/API or file**: claude/skills/implement-v2-engine/references/gate-fix.md:23 step 2
- **Source**: gate-fix.md:23. The postmortem §4.3 log for B shows "Disk quota exceeded" in `gate-B-0-2/c1.log`.
- **Evidence-grade**: high
- **Finding**: The base tree is placed on the session scratchpad, which is tmpfs on Linux. Default `--at` to a per-repo user-cache root, and give compiled stacks a persistent base `CARGO_TARGET_DIR`.
- **Details**: `resolve_at` (base.rs:156) accepts any path, so the fix can live in the doc alone, or tomlctl can compute the default when `--at` is omitted. The latter keeps Linux and Windows identical. `refuse_main_tree` and `holds_tracked_content` already guard a tree outside the repo.
- **Counter**: The fix is wrong if the user's cache directory is also tmpfs on the target machines. Check with `findmnt -T ~/.cache`, which I did not run against the private project's host.
- **Impact on plan / report**: Doc plus a small default in `resolve_at` or `GateBaseAddArgs`.

- **Library/API or file**: tomlctl/src/plan/gate/record.rs:495 `apply_base`
- **Source**: record.rs:495-499 and record.rs:513. Postmortem §1.5 rows A, C, E and F.
- **Evidence-grade**: medium (attribution of failures to files is a design inference; the soundness argument is high)
- **Finding**: A mechanical skip is sound only when every failure lies in a file absent at `HEAD`. Emit `skip:` for those, and never rerun such an id at base.
- **Details**: When the base result fails with no ids, it copies every failed id into `base_failed_ids` and sets `base_whole_failed`. So rerunning a spec that does not exist at base reads as "predates the milestone", which is the E case the orchestrator patched by hand. Qualifying failures are an id that embeds a repo path, or a format or lint tail that names paths. Nextest-style ids never qualify. A modified file never qualifies, because its failure can predate the milestone.
- **Counter**: The rule needs a per-runner id-to-path rule. If the project's runners are only nextest, the rule never fires, and only the format and lint case (A and C) remains.
- **Impact on plan / report**: Could live in `plan emit gate-list --narrow` as a per-entry `new_only` flag that `gate-fix.md` step 1 drops, writing a `skip:`. It touches `tomlctl/src/plan/gate/list.rs` and `gate-fix.md`.

- **Library/API or file**: claude/skills/implement-v2-engine/references/gate-fix.md:37 step 5
- **Source**: gate-fix.md:34-40. The postmortem §4.3 log records nine `books_test_base_b_0_*` databases dropped by hand.
- **Evidence-grade**: high
- **Finding**: `gate base remove` cannot clean up external state. Add a milestone `base_cleanup` command that `gate-list` emits and the engine runs before `remove`.
- **Details**: tomlctl never runs a stored command (prove.md:71), so the engine runs it, from the tree and through the same dispatch. This adds one schema field beside `base_links` in `tomlctl/src/tasks/schema.rs`, plus `milestone.rs` and `emit.rs`.
- **Counter**: Not worth it if no other project's suite keeps state outside its tree. Then a sentence in `gate-fix.md` suffices.
- **Impact on plan / report**: A small add-on to the overlay milestone.

Coverage: read in full `tomlctl/src/gate/base.rs` and `gate-fix.md`. Read postmortem §1.5 and §4.3, plus `record.rs` `apply_base`, `is_base_failure`, `tree` and `milestone_files`, `list.rs` `whitespace_round`, `milestone.rs` `base_paths`, `emit.rs` base emission, the `GateBaseAddArgs` CLI and the probes in `prove.md`. Ran a scratch-repo git probe of `ls-files --others --ignored --directory`. Ruled out per-file symlinks (they need elevation on Windows), hard links (writes would reach the main tree's files) and reflinks (std has no API; it would need a new dependency).
Searched: Context7 `/git/htmldocs` for git-ls-files `--ignored` and `--directory` (2026-12-06). No dead ends.
