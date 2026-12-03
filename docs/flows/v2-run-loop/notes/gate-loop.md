Verdict: A fix round reruns the whole gate because `plan emit gate-list --after-round` narrows only after a whitespace-only change (tomlctl/src/plan/emit.rs:291) and `plan run gate` refuses a round missing any owed command (tomlctl/src/plan/run_gate.rs:116). The base worktree is set up by hand-improvised steps (gate.md:84), stopped gates are hard-killed so the project's lock outlives them (gate.md:74, verification.md:160), and the commit message is drafted from the staged tree alone (finish.md:76).

```toml sources
read_at = "2c3bef587bdd23fe1941e58da78365d8990341ca"
dirty = []

[[source]]
path = "tomlctl/src/plan/emit.rs"
line = 291
claim = "gate-list --after-round narrows only through whitespace_round"

[[source]]
path = "tomlctl/src/plan/emit.rs"
line = 214
claim = "whitespace_round requires every milestone file unchanged or whitespace-only"

[[source]]
path = "tomlctl/src/plan/emit.rs"
line = 332
claim = "owed_commands applies the carry only when round > 1"

[[source]]
path = "tomlctl/src/plan/run_gate.rs"
line = 116
claim = "a normal gate record must name every owed command (check_complete)"

[[source]]
path = "tomlctl/src/plan/schema.rs"
line = 536
claim = "gate rounds count from 0"

[[source]]
path = "claude/skills/implement-v2-engine/references/gate.md"
line = 154
claim = "fix rounds re-gate the full list unless narrowed"

[[source]]
path = "claude/skills/implement-v2-engine/references/gate.md"
line = 84
claim = "base rerun setup names no provisioning or teardown commands beyond worktree add/remove"

[[source]]
path = "claude/skills/implement-v2-engine/references/gate.md"
line = 74
claim = "stopped-gate recipe leaves project lock files alone"

[[source]]
path = "claude/skills/implement-v2-engine/references/visual.md"
line = 229
claim = "visual fix rounds go back through the full gate"

[[source]]
path = "claude/agents/verification.md"
line = 160
claim = "MSYS kill recipe: ps descendants then taskkill //F"

[[source]]
path = "claude/agents/verification.md"
line = 178
claim = "no EXIT line classifies as timeout with no kill step"

[[source]]
path = "claude/skills/implement-v2-engine/references/finish.md"
line = 76
claim = "commit message drafted by commit-conventions from the staged tree"

[[source]]
path = "claude/skills/implement-v2-engine/references/drain.md"
line = 31
claim = "a done row needs nothing from the drain"

[[source]]
path = "claude/agents/plan-worker-deep.md"
line = 140
claim = "worker notes record checks as pass, fail or not-run"

[[source]]
path = "docs/ideas/v2-usage-audit-2026-12.md"
line = 31
claim = "audit rows R3, R4, R5 and R10 with session evidence"
```

## Answer

- **R3, why the whole gate reruns.** After a failed gate, gate.md:154-160 calls `gate-list --after-round <n>`. That list narrows only when every file in the milestone's `files` is byte-identical or differs only in whitespace (`whitespace_round`, emit.rs:214-249). A real fix changes content, so `narrowed` is `false` and the full list runs. `plan run gate` then enforces it: a normal record must hold a row for every owed command (`check_complete`, run_gate.rs:115-118 and 178-197), and the owed list is narrowed only by the same whitespace rule (`owed_commands`, emit.rs:324-341). The only way to record a failed-ids-only round is `--rerun`, which merges it into the previous round. The visual pass's fix rounds also go back through the full gate (visual.md:229). The fix rows' own reproducers already run in the worker (`run_by = "worker"`, gate.md:133). The `rerun:` template that turns failed ids into a command lives only in the orchestrator's prompt (gate.md:40, 44). No store holds it, so no verb can build the narrowed gate.
- **R4, the base rerun.** gate.md:84-97 says to make a worktree, "link or install the dependencies" and "copy in the untracked or ignored env files", but gives no command for either step. In rdk `0a82a535` the orchestrator ran `git status --ignored --porcelain` in the main tree to find env files. That call took from 04:54:38 to 05:04:39 (10 minutes), walking the bun workspace links in a cycle under `packages/set-reference/node_modules/@reportdesignkit/core/node_modules/@reportdesignkit/set-sample/node_modules/...` until it hit "Filename too long". The same session then ran `bun install --frozen-lockfile` inside the worktree. That populated `node_modules`, and step 4's `git worktree remove --force` could not delete it: "failed to delete …/base-C-0: Filename too long" in `4ab59a33`, and the same for `base-apply-1-0` in `4da939bf`. `core.longpaths` is unset on this machine. The CRLF comes from the system gitconfig, which sets `core.autocrlf=true` (`C:/Program Files/Git/etc/gitconfig`, read with `git config --show-origin`). A fresh worktree checkout therefore writes CRLF, while the main tree's files, written by agents, are LF. strapi `c898c310` shows the result: a base test failed with "Expected −0 / Received +0".
- **R5, leftovers.** A stopped agent is cleaned up by gate.md:74 with the verification.md:157-161 recipe, which ends in `taskkill //F`. That hard kill never lets the project's own lock release run, and gate.md:74 says "a lock file the project keeps stays the project's". In rdk `0a82a535` the kill named pid 21380 at 05:31Z, and the orchestrator reported "`.rdk/gates.lock` is still there; I'm leaving it". The next session, `fbaeb4bd`, found the lock "held by pid 21380" and deleted it by hand. The same session showed a second gap: "The launcher process had already exited, but its `gates` tree kept running". The recipe finds the tree through MSYS `ps` descendants of the launch, so once the launcher exits it finds only the dead pid (the `END{if(r=="") print w}` branch). A timeout has a separate gap: verification.md:166-178 classifies a final `PENDING` as `timeout` and moves on, with no step that kills the still-running launch.
- **R10, the commit body.** finish.md:76 builds the message from the `commit-conventions` skill applied to the staged tree. No step reads the run notes or the attempts' `[[checks]]` with `result = "not-run"` (plan-worker-deep.md:140). The drain treats a `done` row as needing nothing (drain.md:31). In advantage-portal-feeds, commit `6f712ea` says the tests were "each shown failing with its rule removed". Its own flow commit `2baa127` holds notes saying otherwise: task-19 "I did not run … the remove-the-rule failure demonstration; the accept check is the gate's", and task-20 "I did not run the fail-with-rule-removed demonstration". The gate runs commands only, so a proof the project requires, from its AGENTS.md, has no owner: the worker defers it to the gate, and the gate cannot do it.

## Findings

- **Library/API or file**: tomlctl/src/plan/emit.rs:291 `gate_list` / emit.rs:214 `whitespace_round`; tomlctl/src/plan/run_gate.rs:116 `check_complete`
- **Source**: file:line, read at HEAD; tomlctl/tests/plan_emit.rs:1966-1987 (the whitespace-only test); `.claude/flows/v2-usage-audit-gaps/plan.toml` decision D12
- **Evidence-grade**: high
- **Finding**: A fix round can narrow only on a whitespace-only change, and the record verb refuses any other narrowed round. R3 needs failed-ids narrowing in both verbs. `needs-plan`
- **Details**: D12 chose whitespace-only narrowing on purpose for B-95a60315. The user's later rule, "only failed test runs and move on" (audit Decisions, line 23), goes further, so D12's reasoning no longer covers it. A failed-ids narrowing needs the `rerun:` template stored somewhere, such as on the milestone or on `GateCommand` (schema.rs:559). It needs `owed_commands` to accept a narrowed command string in place of the full one. And it needs a rule for when the full gate runs once, before the commit.
- **Counter**: It would not hold if a `plan emit gate-list` flag already printed failed-id commands. None appears in plan-engine.md:176-199 or emit.rs:274-320.
- **Instances**: gate.md:154-160 (gate fix rounds); visual.md:229 (visual fix rounds re-gate in full); emit.rs:324-341; run_gate.rs:115-118. Searched for `after-round|after_round|owed_commands|check_complete` across `tomlctl/src` and `claude/skills`. Complete.
- **Impact on plan / report**: This is the core design of the R3 milestone. It touches the tomlctl gate verbs, gate.md and visual.md together.

- **Library/API or file**: tomlctl/src/plan/emit.rs:332 `owed_commands`
- **Source**: emit.rs:332 `if round > 1`; schema.rs:536 "0 for the first gate run, n for the run after fix round n"; the task-9 note in docs/flows/tomlctl-audit-fixes/notes/run/task-9.md:27
- **Evidence-grade**: medium
- **Finding**: Probable off-by-one: a whitespace-narrowed round 1 is held to the full list, so recording it is refused unless `--rerun` is passed.
- **Details**: Rounds count from 0, so the gate after the first fix round is round 1, and its carry comes from round 0. The guard `round > 1` skips that case. The only tests are unit tests that use a stub `owed()` (run_gate.rs:941), with no integration test of a narrowed round 1.
- **Counter**: The finding is void if the engine records the first fix round's gate as round 2. gate.md:64 says `<n>` is 0 first and then the fix round's number, so it does not.
- **Impact on plan / report**: Fix this inside whatever replaces the narrowing. Otherwise it is a one-line apply item, plus a test, in emit.rs and tests/plan_run_records.rs.

- **Library/API or file**: claude/skills/implement-v2-engine/references/gate.md:84-97 "Rerun at base"
- **Source**: gate.md:84-97; rdk transcripts `0a82a535` (`git status --ignored` from 04:54:38 to 05:04:39, warnings "could not open directory … Filename too long"), `4ab59a33` and `4da939bf` ("failed to delete …/base-*: Filename too long"); strapi `c898c310` ("identical text that differs only in line endings"); `git config --show-origin --get core.autocrlf` returned `C:/Program Files/Git/etc/gitconfig true`, and `core.longpaths` was unset
- **Evidence-grade**: high
- **Finding**: Base-tree setup and teardown are left to the orchestrator's improvisation. A verb should own them: check out with `core.autocrlf=false`, provision with no `--ignored` walk of the main tree, and tear down without git recursing into installed `node_modules`. `needs-plan`
- **Details**: Each Windows failure traces to an unnamed step: the env-file hunt (the `--ignored` walk), the dependency install (real `node_modules` holding workspace link cycles inside the worktree), the checkout (system `autocrlf=true`), and `git worktree remove --force` over that tree. Base reruns happen only for commands that still `fail`, and a test that passes on verification's narrow rerun is already `flaky` (verification.md:183). So the audit's "skip the base rerun when the failures pass alone" is already met for runners that have a `rerun:` template. The remaining case is a whole-command failure.
- **Counter**: It would not hold if gate.md, or a verb it names, already gave the provisioning commands. A sweep for `worktree add|worktree remove|autocrlf|longpaths` in `claude/` and `tomlctl/src` finds only gate.md:87 and gate.md:97. How `-c core.autocrlf=false worktree add` propagates to the checkout's child process is unverified, so probe it before writing it into a verb.
- **Instances**: gate.md:84-97 is the only site. tomlctl/src/plan/worktree.rs reads `git status` but sets up no worktree.
- **Impact on plan / report**: This is either a new `tomlctl plan base` setup/teardown verb or a rewritten gate.md step. The provisioning rule (link `node_modules` versus install, which env files to copy) needs a user decision for each stack.

- **Library/API or file**: claude/agents/verification.md:157-161 (MSYS kill recipe) and verification.md:166-178 (poll and timeout); claude/skills/implement-v2-engine/references/gate.md:74
- **Source**: file:line at HEAD; rdk `0a82a535` (`taskkill //PID 21380 //T //F` at about 05:31Z; "`.rdk/gates.lock` is still there; I'm leaving it"; "The launcher process had already exited, but its `gates` tree kept running"), rdk `fbaeb4bd` ("`.rdk/gates.lock` is held by pid 21380 … I deleted the stale `.rdk/gates.lock` myself"); `.claude/flows/v2-usage-audit-gaps/plan.toml` D13
- **Evidence-grade**: high for the stale lock and the orphaned tree; medium for the timeout path, which is read from the procedure and not seen in a transcript
- **Finding**: The kill is forced (`//F`), so the project's lock never releases. The tree is found through MSYS `ps`, which loses native children once the launcher exits. A verification timeout never kills its launch. `needs-plan`
- **Details**: D13 deliberately left project locks to the project. The evidence shows that choice produces a stale lock the next session must delete by hand. Options: kill gracefully first (`taskkill` without `//F`, then `//F`), or have the gate list name the project's lock path so the stop recipe can remove a lock whose pid is dead. To catch the orphans, record the native tree by Windows pid or job object at launch, not by walking MSYS `ps` later. Step 3 should run the recipe on `PENDING` or `EXIT=124` before moving on.
- **Counter**: It would not hold if rdk's gate script removed its lock on SIGTERM and the orchestrator had sent SIGTERM. The transcript shows `//F`, and that script is outside this tree and unread.
- **Instances**: verification.md:157-161, 163 (POSIX `pkill -TERM -s`, which is graceful), 166-178; gate.md:74. Searched for `taskkill|cN.pid|lock file` in `claude/`. Complete.
- **Impact on plan / report**: This revisits D13. Ask the user whether the engine may remove a stale project lock, and how it would learn the lock's path.

- **Library/API or file**: claude/skills/implement-v2-engine/references/finish.md:76 "The message"
- **Source**: finish.md:76; drain.md:31; plan-worker-deep.md:140 (`[[checks]]` `not-run`); advantage-portal-feeds commit `6f712ea` body versus `docs/flows/feed-preview-kit/notes/run/task-19.md:16` and `task-20.md:13` in that repo (committed in `2baa127`)
- **Evidence-grade**: high
- **Finding**: Build the commit body from the records, meaning the attempts' summaries and `not-run` checks, not from the diff and the orchestrator's memory. Mint a fix task when a project-required proof is `not-run`, before the gate. `needs-plan`
- **Details**: The attempt store already keeps each check's `result` (`.claude/flows/*/plan.toml` `[[attempt.checks]]`), but nothing at the drain, the gate or the commit reads `not-run`. A proof like AGENTS.md's rule-removal demonstration is not an accept check, so the gate list never carries it. In apf `3ed80b78` the orchestrator minted such a proof task by hand (task 23), so the route exists but is not written down.
- **Counter**: It would not hold if `commit-conventions` or report.md fed attempt checks into the message. A search for `not-run` in implement-v2-engine/references finds nothing.
- **Impact on plan / report**: This needs a verb, or a `plan emit` view, listing the milestone's `not-run` checks and attempt summaries for the message. It also needs a drain rule for project-required proofs, which depends on R9's AGENTS.md fallback (a sibling lens).

Coverage: read in full gate.md and finish.md. Read in part verification.md (lines 125-204), emit.rs (lines 180-439), run_gate.rs (lines 1-200 and the function map), schema.rs (lines 530-600), plan-engine.md (lines 175-199), visual.md (gate references), drain.md (lines 31 and 283), the D1-D23 decisions of v2-usage-audit-gaps, and the task-9 note. Checked rdk, strapi and apf transcripts by targeted `rg` and the apf git log, and ran `git config` probes. Ruled out: the audit's "skip base rerun when failures pass alone", already covered by the flaky classification for runners with a `rerun:` template; R1's blocks file, which 6d89be2e has the verification agent write; a missing `--rerun` path, which exists but merges rounds.
