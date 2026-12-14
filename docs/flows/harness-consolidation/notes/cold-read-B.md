Verdict: a worker could carry out milestone B as written except at 2 points: task 36 asks for git writes that the worker's own standing rules forbid, and task 33 lists elaborate.md with no instruction for it. No false premises were found.

```toml sources
read_at = "86f3e39f52ed4e788c854f094a322032594d8ce6"
dirty = [".claude/gates.toml"]

[[source]]
path = "claude/agents/plan-worker-deep.md"
line = 191
claim = "plan-worker-forbidden-ops shared block: no git writes (never commit, merge, ...), which task 36's archive build requires"

[[source]]
path = "claude/agents/plan-worker-deep.md"
line = 194
claim = "No edits outside the task's files; ~/dev/lumina-archive is not among task 36's files"

[[source]]
path = "claude/agents/plan-worker-deep.md"
line = 193
claim = "No Write/Edit under .claude/; tasks 37 and 39 must go through the staged-copy request route"

[[source]]
path = "claude/skills/plan-v2-engine/references/elaborate.md"
line = 322
claim = "elaborate commits through commit-conventions; the only plausible reason task 33 lists this file"

[[source]]
path = "claude/skills/plan-v2-engine/references/open-and-challenge.md"
line = 67
claim = "a further plan-engine commit site through commit-conventions, outside every B task's files"

[[source]]
path = "claude/skills/review-v2-lenses/checks/falsifiability.md"
line = 24
claim = "break-set prediction concept (step 3, v2 flow section, fence mapping) that task 23's check forbids by the token 'break-set'"

[[source]]
path = "tomlctl/src/cli/dispatch/tests/skills.rs"
line = 1646
claim = "carrier_invokes_required_skills rows for review-v2, optimise-v2, review-plan-v2 and test-bootstrap list the skills tasks 15, 16, 32 drop; milestone A task 1 moves them to carriers.rs"

[[source]]
path = "tomlctl/src/review/catalogue.rs"
line = 1877
claim = "v1_category absent parses as empty: the key is optional, as task 26 says"

[[source]]
path = "claude/skills/review-v2-lenses/SKILL.md"
line = 35
claim = "lens version is display only and never hashed, so the conditional version bumps in tasks 18 and 26 resolve to no bump"

[[source]]
path = "claude/plugins/.claude-plugin/marketplace.json"
line = 8
claim = "metadata.description names lumina; task 37's check forbids it though the action names only the plugin entry"

[[source]]
path = "claude/agents/review-surveyor.md"
line = 55
claim = "import-plan sits inside the review-v2-store-writer shared block, which explains why task 17's surveyor check covers only check --plan"

[[source]]
path = "docs/ideas/consolidation/survey-5-docs-data.md"
line = 327
claim = "section 4 lists the 29 lumina flow dirs, the plans, the six ADRs and the *.sql / *.db stanzas that tasks 36 to 39 act on"

[[source]]
path = "docs/ideas/consolidation/survey-1-commands-skills.md"
line = 626
claim = "section 3 holds R1..R10 cited by tasks 15, 24, 27, 29, 32, 34, 35"

[[source]]
path = ".claude/gates.toml"
line = 60
claim = "verifier gate entry matches verify-(shared|plan-story)-blocks; the files form (D16) is an uncommitted working-tree edit"
```

## Unactionable points

1. **Task 36: the archive build conflicts with the worker's standing rules.** The Detail has the worker run `git clone --no-local`, `git subtree split -b crate|plugin` (which creates branches), `git init ~/dev/lumina-archive` with an initial commit, `git subtree add` (merge commits) and a snapshot commit there. Task 36 is `Executor: deep`. The plan-worker-forbidden-ops block in `claude/agents/plan-worker-deep.md:191` says "Never commit, stage, ... merge, tag or push" and gives no exemption for a repository other than this one. Line 194 forbids edits outside the task's files, and `~/dev/lumina-archive` and the scratch clone are not among task 36's files (`lumina`, `claude/plugins/lumina-story-blocks`, `docs/adr`). The plan never says whether these rules lift for an outside repo, or whether the orchestrator or a handover does the history work instead. A worker must either break its contract or park the task. This needs one of the following: an explicit grant in the task's constraints, a move of the archive build into a handover or orchestrator step, or a split so that the worker only runs `rm -r`.

2. **Task 33: `elaborate.md` is listed as an edit with no instruction.** The Action and Detail name approve.md, SKILL.md, write-and-prove.md and fanout-check.sh, and say "When approve invokes commit-conventions" for the marker. None of them names `claude/skills/plan-v2-engine/references/elaborate.md`. The only v1 or marker-related spot in it is its own commit through commit-conventions (`elaborate.md:322`), so the likely intent is to state `ENGINE-AUTOCOMMIT: plan` there too. The worker has to guess. Also, `open-and-challenge.md:67` is another plan-engine commit site through commit-conventions, and it is in no B task's files. If the overarching rule ("Engine commits are marked") is meant for every engine commit, that site stays unmarked, and C2's check would not notice.

## False premises

None found. These premises were checked and hold:
- carriers.rs is absent at HEAD, but milestone A task 1 creates it by moving `carrier_invokes_required_skills` out of `skills.rs`. The rows quoted by tasks 15, 16 and 32 exist at `skills.rs:1635-1677`.
- `tomlctl plan close` is not in the installed 0.31.0. Milestone A task 7 adds it.
- `flow resolve` prints top-level `resolved` and `slug` and takes `--flow`, `--path` and `--branch`.
- The scope rule `^[a-z0-9][a-z0-9-]{0,63}$` matches `flow::validate_slug`.
- vocabulary.toml:652 holds "declared checkpoint policy". profile-baseline.md:24 holds "the plan's `bench:` key".
- intent-fidelity.md:28 and :54 hold the quoted phrases.
- apply-v2-engine SKILL.md:223 holds the quoted cross-reference.
- Exactly the 26 named lens files carry `v1_category`, and the parser treats the key as optional.
- `schedule.rs` and `export.rs` exist. approve.md's step 6 is the flow record and render-progress-log.
- finish.md step 10's stamp, reconcile and flow-store commit order matches task 30's insertion point.
- `find_plans` defaults to `docs/plans/`.
- `.mcp.json` has lumina as its only server. `~/dev/lumina-archive` does not exist yet.
- `git log -- lumina` counts 374 commits. `.claude/flows/lumina-pty-service` exists, and `docs/adr` holds 6 files.
- LEDGER_DENY is `'[OWTP]'`, and the G4 and G4b specimens use O22 and T7.
- `gnu-awk-resolver` covers doc-diff-gate.sh.
- `git subtree` is available.
- Every task's design field cites `design/direction.md#milestone-b` or `#overarching`, and both sections exist.

## Check commands

I ran every worker-run forward accept, plus contract C4, against HEAD 86f3e39f from the repo root. Each exited 1 (fails before the change), as a forward check should: 15a, 15b, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26a, 26b, 27, 28, 29a, 29b, 30a, 30b, 31a, 31b, 32, 33, 34, 35, 36a, 36b, 37, 38, 39a, 39b and C4 all printed `exit=1`. The commands are exactly as the task views give them.

Task 39's guard `bash scripts/doc-diff-gate.sh --self-test && bash scripts/verify-shared-blocks.sh` passes at HEAD. It printed `doc-diff-gate self-test: OK (17 patterns fire, 10 negative controls clean, tab-indented content reaches the rules)` and `shared-block parity: OK`.

Not run: `cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests::catalogue` (tasks 18 and 26, run by the gate, writes build), because it compiles the crate. The filter names a real module, `tests/catalogue.rs`.

Notes on the checks, not counted as findings:
- **Task 23** forbids the token `break-set` in falsifiability.md. That bans more than the removed `break-set-baseline` check: the kept "break-set prediction" concept appears in step 3 (:24), the v2 flow section (:48) and the fence mapping (:55), so the worker must also rename the concept, which the Detail does not ask for. The same token in task 17 forces survey.md:142 ("a failing break-set test") to be reworded.
- **Task 37's** check forbids `lumina` in marketplace.json, which catches `metadata.description` (:8). The Action names only the plugin entry, but the check and survey-5 section 4 make the edit clear.
- **Task 38's** check only forbids the word lumina, so it cannot tell whether the `*.sql text eol=lf` stanza and the `*.db*` block were removed. The Detail's pointer to survey-5 sections 4 and 5 says CUT for both.
- **Task 17's** surveyor check covers `check --plan` only, because `import-plan` also appears inside the review-v2-store-writer shared block (review-surveyor.md:55), which the task may not touch. That is consistent.
- **Tasks 37 and 39** edit `.claude/settings.json`, `.claude/gates.toml` and `.claude/commit-conventions.toml`. The worker's rule at plan-worker-deep.md:193 sends those edits through a staged copy and a write request. The procedure covers this, but the tasks do not mention it.
- **Task 39's** Action says the rule blocks "the v2 finding and task id forms". The Detail and D20 say `[FU]` and that task ids are not matched. The check pins `[FU]`, so the Detail settles it.

## Coverage

Read the worker views and file lists of tasks 15 to 39. Then checked premises in:
- the files the tasks name
- `skills.rs`, `catalogue.rs`, `find_plans.rs`, `dispatch.rs`, `flow/init.rs`, `review/stats.rs` and `review/schedule.rs` (schedule.rs only searched, not read)
- `plan-worker-deep.md`
- survey-1 sections 2 and 3, survey-2 headings, survey-5 section 4
- milestone B's gates in tasks.toml
- `design/direction.md` (through the views)
- the doc gate and shared-block verifier, run read-only
- the installed tomlctl help for `flow resolve`, `plan close`, `backlog triage` and `backlog reconcile`

Did not read the other notes. Could not check:
- whether the worker sandbox lets a worker write outside the repo at all (task 36)
- whether `plan emit commit-paths --for flow` includes the registry file that `plan close` writes (task 30, a milestone A behaviour)
- the catalogue and dispatch test outcomes after the edits, which need a build
