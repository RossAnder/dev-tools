Verdict: Use local-only ignored stores: a per-clone `git config tomlctl.flowStores=local` plus a `.git/info/exclude` block, chosen once at first use. The one hard blocker is `plan approve`'s `--ignored` refusal (tomlctl/src/plan/approve.rs:424). Beyond that, the engines need to skip the plan commit and the flow-store commit in local mode, and the settings.json key has to move. Reject the side ref and the worktree as the primary design.

```toml sources
read_at = "cad29023c8a9b96f822aac007d7d1fd84a8fbf44"
dirty = []

[[source]]
path = "tomlctl/src/plan/approve.rs"
line = 424
claim = "refuse_uncommitted runs git status --porcelain --untracked-files=all --ignored over tasks.toml, plan.toml, brief.md and design/, and refuses on any entry, ignored files included"

[[source]]
path = "tomlctl/src/plan/approve.rs"
line = 312
claim = "plan approve calls refuse_uncommitted before stamping HEAD"

[[source]]
path = "claude/skills/plan-v2-engine/references/open-and-challenge.md"
line = 46
claim = "Open never records flowStoresTracked=false, because plan approve refuses ignored plan files, so a project with untracked flow stores cannot finish a plan today"

[[source]]
path = "claude/skills/plan-v2-engine/references/approve.md"
line = 128
claim = "Approve step 4 commits the plan before the stamp and step 7 makes a second commit of what the stamp wrote, including active-flow.toml and backlog.toml"

[[source]]
path = "tomlctl/src/plan/drift.rs"
line = 69
claim = "drift needs approval.commit to resolve (cat-file -e) and walks approval..HEAD, treating rows' commit stamps as owned and skipping paths under .claude/flows/<slug>/"

[[source]]
path = "tomlctl/src/plan/drift.rs"
line = 232
claim = "uncommitted_files skips both flow directories, so ignored or not, flow stores never count as drift"

[[source]]
path = "tomlctl/src/plan/worktree.rs"
line = 16
claim = "lane-check and drift read git status without --ignored, so ignored stores never appear as out_of_lane or uncommitted"

[[source]]
path = "claude/skills/tomlctl/references/plan-engine.md"
line = 444
claim = "commit-paths --for flow lists changed flow stores as paths, and lists ignored ones under ignored (from a second --ignored=matching read)"

[[source]]
path = "claude/skills/implement-v2-engine/references/finish.md"
line = 84
claim = "a failed commit stops the engine; the flow-store commit at line 101 always runs git commit with the --for flow path list, which would be empty in local mode"

[[source]]
path = "tomlctl/src/plan/run_report.rs"
line = 514
claim = "flow_stores_tracked reads only .claude/settings.json tomlctl.flowStoresTracked; a false or absent value builds one reconcile line per ignored path in each milestone report"

[[source]]
path = "tomlctl/src/plan/stage.rs"
line = 204
claim = "a deleted brief on an approved plan is restored with git restore --source <approval.commit>, which assumes the approval commit holds the brief"

[[source]]
path = "tomlctl/src/gates_config.rs"
line = 124
claim = "load_at_head reads .claude/gates.toml from HEAD for a milestone that edits it and returns an empty config when HEAD lacks the file"

[[source]]
path = "tomlctl/src/io.rs"
line = 1474
claim = "tomlctl's advisory locks live under .claude/.locks/"

[[source]]
path = "docs/flows/v2-run-loop/design/verbs.md"
line = 28
claim = "the flow-store tracking answer is recorded once per project in .claude/settings.json as tomlctl.flowStoresTracked"

[[source]]
url = "https://github.com/git/htmldocs/blob/gh-pages/gitignore.adoc"
claim = "repository-specific, unshared ignore patterns go in $GIT_COMMON_DIR/info/exclude (Context7 /git/htmldocs, fetched 2026-12-09)"

[[source]]
url = "https://github.com/git/htmldocs/blob/gh-pages/git-worktree.adoc"
claim = "the repository config file and refs/ are shared across linked worktrees, while HEAD is per-worktree (Context7 /git/htmldocs, fetched 2026-12-09)"

[[source]]
url = "https://github.com/git/htmldocs/blob/gh-pages/git-clean.adoc"
claim = "git clean -x also removes ignored files (Context7 /git/htmldocs, fetched 2026-12-09)"
```

## Answer

**Recommended design: local-only ignored stores.** On first use the user picks `tracked` or `local`. The choice is recorded per clone with `git config --local tomlctl.flowStores <tracked|local>`. In `local` mode the ignore rules go in a marked block of `.git/info/exclude`, and the patterns are `/.claude/flows/`, `/docs/flows/`, `/.claude/backlog.toml*`, `/.claude/backlog-evidence/`, `/.claude/inputs.toml*`, `/.claude/agents.toml*`, `/.claude/active-flow.toml*`, `/.claude/review-v2/`, `/.claude/.locks/`, `/.implement-v2-runs/` and `/.review-v2-runs/`. Both files live in `.git`, so nothing tracked changes. The current record is the `tomlctl.flowStoresTracked` key in tracked `.claude/settings.json`, which is itself a tracked edit and so cannot serve a project that wants no tomlctl footprint. Keep reading that key as a legacy `tracked`. A tomlctl verb could write both files, such as `tomlctl flow tracking set local` (the name is only a suggestion). Every entry point that first writes a store asks when the key is unset: plan Open, flow-less `/review-v2`, and backlog capture.

**What keeps working unchanged.** Lane-check and drift read `git status` without `--ignored` (worktree.rs:16), so ignored stores are invisible to both. Drift's uncommitted read also skips both flow directories (drift.rs:232). Commit stamps (`tasks update --commit`) are plain store writes. Drift still measures `approval.commit..HEAD` and treats rows' stamps as owned, and it works better here, because there are no unstamped flow-store commits to filter.

**What has to change.** These form one plan item (`needs-plan`):
1. `plan approve` refuses ignored plan files (approve.rs:424). In local mode it must skip that refusal, and the stamp then means "the code base approved against", not "the commit holding the plan".
2. Approve step 4 and step 7 need a local-mode skip (approve.md:128). So do Open's "never record false" rule (open-and-challenge.md:46) and the milestone's flow-store commit (finish.md:101). Its `paths` list is empty in local mode, and a failed commit stops the engine (finish.md:84).
3. `run_report.rs:514` must read the new key, or every milestone close prints one reconcile line per ignored store.

**Rejected designs.** A side ref (plumbing commits to `refs/tomlctl/flows` through a temporary index) and an orphan-branch worktree each move the stores away from the paths that every tomlctl verb resolves relative to the repo root. Both would need store-path redirection through the whole CLI. A side-ref snapshot is still worth keeping as an optional later backup verb.

**Failure modes in local mode.**
- `git clean -x` and deleting the clone destroy the stores, and nothing else holds them.
- A branch switch leaves one set of stores bound to another branch. No v2 pre-flight compares the current branch with the `--branch` that `plan open` recorded.
- A second clone has no flows and asks the question again, which is correct. Linked worktrees share the exclude block and the config but start with no stores.
- A rebase dangles the approval and the stamps. The same is true in tracked mode.
- Restoring a deleted brief from the approval commit fails (stage.rs:204), because that commit no longer holds the brief.
- An ignored `.claude/gates.toml` is invisible to `load_at_head` (gates_config.rs:124).
- Ignore rules do not untrack files a repo already tracks, so switching a repo that already tracks its stores to local needs a `git rm --cached` step.

## Findings

- **Library/API or file**: tomlctl/src/plan/approve.rs:424 `refuse_uncommitted`
- **Source**: tomlctl/src/plan/approve.rs:420-457; claude/skills/plan-v2-engine/references/open-and-challenge.md:46
- **Evidence-grade**: high
- **Finding**: `plan approve` refuses any ignored plan file, which is what makes untracked flow stores impossible today. It needs a local-mode branch that skips the check (needs-plan).
- **Details**: The status read passes `--ignored`, so a `!!` entry for `plan.toml`, `tasks.toml`, `brief.md` or `design/` refuses the approval. Open's procedure states the consequence: "a project that keeps its flow stores untracked cannot finish a plan at all". In local mode the stamp's `commit` becomes HEAD at approval, which drift (drift.rs:40-42) and `plan view` already handle as a plain sha. Approval already records `brief_sha256`, so content identity does not depend on the commit.
- **Counter**: The finding is wrong if some other verb also needs the approval commit to contain the plan. The only such reader found is stage.rs:204's brief-restore hint.
- **Impact on plan / report**: This is the core change. It touches approve.rs, approve.md steps 4 and 7, and open-and-challenge.md.

- **Library/API or file**: claude/skills/implement-v2-engine/references/finish.md:101 (flow-store commit)
- **Source**: finish.md:84, :101-107; claude/skills/tomlctl/references/plan-engine.md:444-470
- **Evidence-grade**: high
- **Finding**: In local mode, `commit-paths --for flow` returns empty `paths` and lists every store under `ignored`. The flow-store commit would then run `git commit` with an empty pathspec file, and a failed commit stops the engine. The engine must skip that commit when `paths` is empty or the mode is local.
- **Details**: The milestone work commit, the stamp and "Stamping on re-entry" (finish.md:109) need no change, since they read only HEAD and the row files. approve.md:128-147 likewise commits the plan first and fails the same way.
- **Counter**: The finding is wrong if `git commit --pathspec-from-file` with an empty list exits 0 without committing. That was not run here, because it mutates the tree.
- **Impact on plan / report**: It adds the local-mode skip to finish.md and approve.md.

- **Library/API or file**: tomlctl/src/plan/run_report.rs:514 `flow_stores_tracked`
- **Source**: run_report.rs:85, :512-525; docs/flows/v2-run-loop/design/verbs.md:28
- **Evidence-grade**: high
- **Finding**: The tracking answer lives in tracked `.claude/settings.json`, which is itself a git footprint, and a false value prints reconcile lines for every ignored store at every close. Move the record to `git config --local tomlctl.flowStores` and read the settings key only as a legacy `tracked`.
- **Details**: Readers of the key are run_report.rs, open-and-challenge.md:28-46, approve.md:150-155 and finish.md:64/:109. In local mode, `ignored_entries` should still report ignored row files outside the flow directories, because those are code the project ignores.
- **Counter**: The finding is wrong if the project accepts one tracked line in settings.json. The user's request says no tomlctl-related file is tracked.
- **Impact on plan / report**: It names one new key, its readers, and a setter verb.

- **Library/API or file**: git `$GIT_COMMON_DIR/info/exclude` and `git clean -x` (Context7 /git/htmldocs)
- **Source**: Context7 query /git/htmldocs (gitignore.adoc, git-worktree.adoc, git-clean.adoc), fetched 2026-12-09
- **Evidence-grade**: high
- **Finding**: `info/exclude` is the documented home for per-repository unshared ignore patterns. Both it and the repo config are shared by linked worktrees. `git clean -x` deletes ignored files, so in local mode a single command can lose every flow record.
- **Details**: In local mode a second clone gets neither the rules nor the stores, and a linked worktree gets the rules but no stores, since working files are per worktree. A durability mitigation is an optional snapshot verb: write the stores to a ref under `refs/` through a temporary `GIT_INDEX_FILE`, `commit-tree` and `update-ref`, without touching the user's index or HEAD.
- **Counter**: The finding is wrong if the user's workflows never run `git clean -x`. Whether a custom `refs/tomlctl/*` ref escapes a default `git push` was not verified here.
- **Impact on plan / report**: The first-use prompt should state the durability trade. The snapshot is a follow-up, not part of this change.

- **Library/API or file**: claude/skills/implement-v2-engine/references/run-milestone.md:7 (pre-flight)
- **Source**: run-milestone.md:7-60 (no branch check); open-and-challenge.md:20-21 (`plan open --branch`)
- **Evidence-grade**: medium
- **Finding**: In local mode, ignored stores survive `git checkout`, so a flow's records sit beside a branch that is not the flow's. The pre-flight should compare `git branch --show-current` with the flow's recorded branch and stop on a mismatch.
- **Details**: In tracked mode, checkout swaps the stores along with the branch. In local mode, drift would walk `approval..HEAD` on the wrong branch and lane-check would measure the wrong tree, with no error. The read did not confirm where `plan open` stores `--branch` (context.toml binding assumed).
- **Counter**: The finding is wrong if some pre-flight verb already refuses on a branch mismatch. A grep for `show-current` and `branch` in the implement engine and tomlctl/src found none outside the flow CLI types.
- **Impact on plan / report**: It adds one pre-flight check to the local-mode plan.

Coverage: Read in full approve.md steps 4-7, open-and-challenge.md (ignored-paths section), run-milestone.md:1-80, finish.md:55-110, worktree.rs:1-110, drift.rs:1-252 and the relevant parts of approve.rs (1-60, 405-510), plan-engine.md (commit-paths), stage.rs:180-215, check.rs:390-410, gates_config.rs:120-160, gate/list.rs:185-205 and run_report.rs:80-90 and :510-525. Checks run: Grep for flowStoresTracked, clean-tree, lane-check and git call sites in tomlctl/src, plus `git status` of the cited paths. Candidates ruled out: lane-check (it reads no ignored paths); commit stamps (plain store writes); drift (it works with a HEAD-only approval). An orphan-branch worktree was rejected because every verb resolves stores under the repo root. Moving the record to `.claude/settings.local.json` was rejected because whether Claude Code ignores that file was not verified, and git config needs no claim. Not covered here: `.claude/backlog-evidence/` handling in /backlog-clear's worktree, and review-v2 flow-less stores beyond their path.
Searched: Context7 /git/htmldocs, two queries (info/exclude and worktree sharing; git clean -x), fetched 2026-12-09. No web fetches. Dead end: the default push behaviour of custom refs was not checked.
