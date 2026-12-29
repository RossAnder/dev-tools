# dev-tools

## Developer setup

Enable the repo-local hooks directory and the blame-ignore list once per clone. Both live in
`.git/config`, which is never committed, so a fresh clone starts without them:

```bash
git config core.hooksPath .githooks
git config blame.ignoreRevsFile .git-blame-ignore-revs
```

`.githooks/pre-commit` says what a commit is checked for and which staged paths trigger each check, and a blocked commit prints what to fix or rerun. Its cargo steps test the working tree, not the staged snapshot. A tomlctl version bump or a dependency change needs the refreshed root `Cargo.lock` in the same commit, so a plan task that makes one lists `Cargo.lock` in its files: the workspace clippy step runs `--locked` and fails without it.

`scripts/gate-stamp.sh` holds those cargo steps and the stamps that let the hook skip a step already passed on an unchanged tree. Before a train of commits over one tree, run `bash scripts/gate-stamp.sh run` once. A plan in this repo writes each milestone gate that is one of these steps as `bash scripts/gate-stamp.sh run <id>`, one id per gate command and never the step's raw cargo command, so a passing gate leaves the stamp that lets the milestone commit's hook skip that step. `.claude/gates.toml` declares this repository's gates for the engines (format in `claude/skills/tomlctl/references/gates-config.md`). `--no-verify` is never the answer: it skips the shared-block verifier and the sidecar check too.

Nothing in this repo deploys `claude/` by itself. The Claude config dir (`CLAUDE_CONFIG_DIR`, default `~/.claude`) holds its own links to `claude/{agents,commands,skills,workflows}` and `themes/claude/`: run `scripts/link-claude.sh` after adding, renaming or deleting an entry (its header says what it links, prunes and refuses). A Workflow script linked this way is found by its name, so no copy is needed. An edit to a linked agent or `SKILL.md` body does not reach a session already running, even when the skill is invoked again (probed 2026-12-03, Claude Code 2.1.335), so it takes effect from the next session, while references a skill reads on demand are live.

The flow commands run the *installed* `tomlctl`, so run `cargo xtask install tomlctl` after pulling. The `flow-preflight` skill holds what each command checks before it starts, the capabilities it requires of that binary included.

Gotchas:

- **GNU awk is required.** `verify-shared-blocks.sh` refuses to run under the mawk that Git Bash for Windows ships. Install gawk (`pacman -S gawk` under MSYS2, `scoop install gawk` under Scoop).
- **MSYS `sed` and `grep` hide carriage returns.** Both read in text mode under Git Bash, so a CRLF file reports as LF: `grep -c $'\r'` counts 0 and `sed -n '1p' f | od -c` shows a bare `\n`. Diagnose line endings with `od -c` over the whole file, or `awk -v BINMODE=3` — the explicit `-v` assignment, since `BINMODE=3` in the environment has no effect. They strip differently, which is what CRLF fixture work for the verifiers turns on: `sed` drops one trailing CR, `grep` drops them all, so a marker line has to end `\r\r\n` before a CR survives into `sed` output.
- **Do not `--no-verify` past a parity failure.** Drift lets a block's carriers disagree about a contract they are supposed to share — for `plan-worker-forbidden-ops`, the lite and deep plan workers diverging on which operations are the orchestrator's. Fix the drift instead.
- **A missing hook dir is silent; a missing script is fatal.** Without `.githooks/` the parity check just never runs. But if `.githooks/pre-commit` exists and `scripts/verify-shared-blocks.sh` does not, the hook rejects every commit until the script is restored.
- **Supply chain.** Once `core.hooksPath` points at `.githooks/`, every commit executes that hook and everything it invokes — unsandboxed, without confirmation. Review diffs touching `.githooks/**` or `scripts/**` with the scrutiny you would give an unsandboxed CI step — `scripts/gate-stamp.sh` included, since a stamp it writes wrongly lets commits through untested.

## Flow agent tiers (`lite` / `deep`)

Tiered agents under `claude/agents/` are named `<purpose>-<strength>`: `lite` for mechanical, well-specified work; `deep` for architectural reasoning, ambiguous specs, cross-file refactors, and security-sensitive code. `plan-worker-lite` and `plan-worker-deep` are the `/implement` workers, one picked per task by its spec's `executor`. `implement-lite`, `implement-deep`, `research-lite` and `research-deep` stay for ad hoc use outside the engines, which dispatch none of them.

A bucket's model and reasoning effort live **only** in the agent frontmatter (`model:` + `effort:`) — retune by editing those two frontmatters and nothing else. The research agents' method lives in the `research-methods` skill (`claude/skills/research-methods/`), which each loads at the top of a dispatch; a dispatch supplies the lens, the context and the budget, never a restatement of the method. Never hardcode a model in prose or pass a `model:` override at the call site; both defeat the tuning and go stale. `verification` is a fixed utility agent outside the buckets: the review survey's baselines and the implement visual pass's capture dispatch it. `ui-critic` and `direction-builder` are fixed agents outside the buckets too (see **UI work**).

**Every flow dispatch is one-shot — never pass `name:` at the call site.** A named spawn becomes an `in_process_teammate` with no return channel: the spawn call returns immediately, the agent's final text reaches no one, and its report arrives only if the agent itself calls `SendMessage` back. Each file under `claude/agents/` carries a teammate-delivery block for that case, so a named flow agent degrades rather than vanishes — but the built-in `Explore`, `Plan`, and `general-purpose` carry no such block and cannot be given one, so naming one of those loses its payload outright ("Teammate @x finished", nothing else). Treat a payload-less finish as a failed dispatch and re-dispatch unnamed; pumping a completed teammate with `SendMessage` recovers nothing.

## Review

`/review` (code), `/optimise` (performance) and `/review-plan` (a flow's plan) find and verify problems. The choice of what to fix is the user's, except that `/review-plan` applies its mechanical and cited edits to a plan not yet approved without asking, and lists them. The `review-engine` skill owns the procedure, `review-method` what every review agent follows, and `review-lenses` the lens catalogue and a project's own layer over it. Review stores are written only through `tomlctl review` (`claude/skills/tomlctl/references/review.md`). The review agents sit outside the `lite`/`deep` buckets, but the bucket rules above hold for them.

## Planning

`/plan` authors a plan with the user, up to its approval, and `/implement` then runs it. The `plan-engine` skill owns the procedure. A plan is authored in an attended session only, and its records are written only through `tomlctl` verbs, never by hand: `tomlctl plan` and `tomlctl tasks` (`claude/skills/tomlctl/references/plan.md`), `tomlctl review apply` for a plan review's edits and `tomlctl review schedule` for fix tasks. `/plan <slug> --elaborate <id>` elaborates a deferred milestone of an approved plan, in a second session if `/implement` is running.

## Implement

`/implement <slug>` runs an approved plan one milestone at a time, each gated and then committed. The `implement-engine` skill owns the procedure, and the `plan-worker-*` agent bodies own what a worker does. It runs attended only. Workers never commit, stage or stash, no agent runs a milestone's gate, and every store write beyond a worker's own row, question and request is the orchestrator's (the writer rule is in the `flow-contract-task-store` skill).

## Shared code

Where existing code or wording nearly does what new work needs, it is improved and its users moved to it, so one version is left; `claude/skills/implement-engine/references/shared-code.md` owns the rule. The duplicate check (`claude/skills/implement-engine/references/duplicate-check.md`) records every copy it finds, and `tomlctl plan duplicates --slug <slug>` prints them. Where many gather in one folder, a larger cleanup starts by itself as a short milestone of its own, and saying stop leaves it out (`claude/skills/implement-engine/references/area-cleanup.md`). `/review --copies <folder>` searches a folder for copies on request.

## UI work

A project's design has one home, a design document and `.claude/design.toml`, which `/design` writes with the user (the `design-language` skill); its **grade** says how settled the design is. A **surface** is a screen, or part of one, planned by its job, states and must-haves. The **critic** (the `ui-critic` agent, started through the `ui-critique` skill) compares candidates of a surface blind, and `claude/skills/ui-critique/references/test-set.md` says how and when to run its test set. The user gets **two looks**: at the directions while planning (`claude/skills/plan-engine/references/ui-directions.md`) and at the finished screens before the milestone's commit (`claude/skills/implement-engine/references/finished-look.md`). UI milestones run under Claude Code only. A milestone with capture states instead of surfaces still runs the old visual pass (`claude/skills/implement-engine/references/visual.md`).

## Apply

`/apply` fixes the code and perf findings the user picked at a review's triage, by scheduling them as fix tasks in a flow that `/implement`'s engine runs; `/apply --backlog <ids>` does the same for a batch of picked backlog items, in a small flow of its own. The `apply-engine` skill owns the procedure, and `claude/skills/tomlctl/references/review-apply.md` the verbs. Triage is the user's gate, so it asks nothing more about the selection.

## Build discipline in multi-agent flows

During a flow run (`/implement`, and `/apply`, which hands its fix milestones to the same engine), sub-agents must not run full builds or test suites to self-verify. N parallel agents invoking `cargo build`/`cargo test` against the SHARED `target/` at the repo root (tomlctl, glimpse and xtask) serialise on cargo's build lock and thrash the incremental cache; those redundant whole-crate rebuilds are what this rule exists to cut. They share the working tree too, so any check a sub-agent runs compiles its siblings' half-finished edits alongside its own — on 2026-09-09 three agents editing `tomlctl/src/tasks/` concurrently left the crate uncompilable for stretches, and each one's `cargo clippy` failed with errors naming another agent's files.

- **Plan workers** (`plan-worker-*`) run no build, test or lint by hand: a worker ends its task with `tomlctl plan task-check --slug <slug> --task <id>`, which runs the format and lint forms of its milestone's gates over the task's files, applies the formatter's changes itself, and runs the task's own tests and accept checks under a short hold of the build lock. Its compile and lint check is the `cargo clippy` form `.claude/gates.toml` declares, run whole once per task that touches its paths, and it never edits formatting by hand. Two gates fail a whole milestone on a one-line slip: editing a `claude/**/*.md` file, adding a `tomlctl` verb, or adding or renaming a finding class in `tomlctl/src/plan/` or `tomlctl/src/tasks/`, whose class must be a string literal on its `class:` field or a helper's first argument, never a `const`, and must have its row in `claude/skills/tomlctl/references/plan-check.md` (plan) or `tasks.md` and the `flow-contract-task-store` skill (tasks), can trip `cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests`, which `.claude/gates.toml` declares as the files form for those paths, so the task check runs it. A fenced `tomlctl` command in a skill, command or agent file takes single-token placeholders (`<store-flag>`, never `<store flag>`), and a new leaf verb needs its case in `tomlctl/tests/output_options.rs`, which that subset does not run.
- **Other sub-agents** (`implement-*` and `research-*`, dispatched ad hoc, several at once): `cargo clippy` to confirm a non-trivial edit compiles, plus the task's OWN narrow test when it names one — `cargo test --test <name>`, or for tomlctl, whose integration tests are the one `it` binary, `cargo nextest run -E 'test(/^<file>::/)'`. Prefer reasoning over re-checking, and skip the check entirely for edits you can reason about confidently. The format check is the exception, since it builds nothing: after editing a `.rs` file that declares no `mod` children, run `rustfmt --edition 2024 --check <file>`, and `rustfmt --edition 2024 <file>` to apply what it reports; for a file with `mod` children, check it through stdin, `rustfmt --edition 2024 --check < <file>`, which formats that file alone and never reads a child. That form exits 0 even on a diff, so read its output for `Diff in <stdin>`, and make the change it shows with the Edit tool, never `rustfmt <file>`, which would rewrite children other agents hold. After an edit that could trip the dispatch gate above, run that `cli::dispatch::tests` command.
- **Either kind**, on a transient/environmental failure — or one whose diagnostics name no file the task owns, which in a parallel batch means a sibling's in-flight edit — notes it and returns rather than retry-looping, repairing the other agent's file, or escalating to a full build.
- **Searching**: use the Grep tool, or `rg` through Bash in a session that has no Grep tool (some harness builds ship none, and a call then fails with `No such tool available: Grep`), not a recursive `grep` from the repo root. `grep -r` honours no ignore file and walks `target/`, `node_modules/` and `.git/`; it cost two agents a turn to the 120s tool timeout on 2026-09-09. An `.ignore` file fixes nothing — ripgrep already skips those via `.gitignore` and its hidden-directory default, and GNU grep would not read it.
- **The orchestrator** owns all full building and testing, through the milestone gate: once every task of a milestone is `done`, `tomlctl gate run-list` runs the gate list in the background and the orchestrator reads only its compact result, so every milestone commit is gated and bisectable. Never inline: the orchestrator runs no build or suite in its own conversation, whose context the output would flood — not to corroborate a pass, and not for fear of a slow suite, since the gate runner enforces each command's time budget and reports an overrun as `timeout`. A `flaky` result (failed tests passing on a narrow rerun) is a pass that costs no fix round. That holds even when a task's accept check names a whole-suite command — the gate runs it, not the worker. Every worker dispatch also names, as `siblings:`, the files the tasks running beside it hold — without that list a worker cannot tell its own breakage from a neighbour's and reports the neighbour's as its own.

### Build tuning (Windows / sccache)

- **Config-file profiles OVERRIDE `Cargo.toml` profiles.** `~/.cargo/config.toml` sets `[profile.test] debug = "line-tables-only"` (panic backtraces keep `file:line` but skip full-PDB generation — the biggest codegen+link cost on MSVC), and that is the layer that takes effect; a `debug` in any `Cargo.toml` is shadowed.
- **Start cargo from the repo root.** Cargo reads `.cargo/config.toml` from the directory a build starts in, so a build started inside `tomlctl/` picks up that crate's `target-cpu` rustflags and rebuilds the shared artifacts in the root `target/` that a root-started build compiled without them; `--manifest-path` from the root avoids that.
- **One `cargo clippy` covers both typecheck and lint** — clippy is a strict superset of `cargo check`. Do NOT run both against the same target dir: they use different rustc wrappers, so artifacts have different fingerprints and alternating recompiles the whole crate.
- **`cargo fmt` cannot be narrowed to a path.** Everything after `--` is forwarded to rustfmt as *options*; a positional path is taken as an *additional* target rather than a restriction, so `cargo fmt --manifest-path tomlctl/Cargo.toml -- --check src/items.rs` still checks the whole crate and reports `src/items.rs` twice. `-p` narrows nothing in a single-package workspace either. The pre-commit gate is crate-wide for that reason, not by choice.
- **Bare `rustfmt` defaults to edition 2015 and recurses into `mod` children.** `--edition 2024` is mandatory — without it an `async fn` fails the parse with E0670. Even with it, only *leaf* modules are file-scoped: `rustfmt --edition 2024 --check tomlctl/src/lib.rs` walks the whole module tree. `--skip-children` would confine it but is nightly-only. Input on stdin never follows a `mod`.
- **Prefix full verification with `CARGO_INCREMENTAL=0`** (PowerShell: `$env:CARGO_INCREMENTAL=0; cargo …`). sccache cannot cache incremental compilations, and a throwaway full build never reuses incremental state anyway. That caches tomlctl plus the crates.io dep graph across clean/branch-switch builds. Keep incremental ON for the inner loop.
- **`rust-lld: failed to write output … permission denied` on a test exe is transient.** An AV or indexer is holding the previous binary; retry once — in a gate, `.claude/gates.toml`'s `transient` list carries that signature, so the gate runner retries it. It is the same lock class as the `tomlctl` sidecar rename's `os error 5`, not a link error.

## Build & test

> In a flow these are the orchestrator's milestone gate, not a per-edit checklist — see **Build discipline** above.

- `cargo build --manifest-path tomlctl/Cargo.toml` — build tomlctl
- `cargo xtask install tomlctl` — put the `tomlctl` binary on PATH (once per clone; rerun on version bumps). `cargo xtask install` with no name installs both `tomlctl` and `glimpse`. The `xtask` workspace crate builds each from its own directory, so the crate's `.cargo/config.toml` rustflags apply as they did under `cargo install --path`, into `target/install/<crate>/`, away from the shared `target/`. It then renames the installed binary aside to `<name>.old-<stamp>` before moving the new one in, so a running copy, such as a long `tomlctl gate run-list` that runs the install itself, never blocks it. That copy finishes on its old build, and a later install deletes the file. Plain `cargo install --path tomlctl` still works when no `tomlctl` is running. `cargo xtask` is an alias in the root `.cargo/config.toml`, which holds aliases only: cargo reads it for statusline builds too, so it never takes a rustflag.
- `cargo xtask migrate <folder>` — find every git work tree under `<folder>` holding any of the flow data listed under **Flow data layout** below, or only the flow-less review stores' pre-rename directory, and report, per repo, what the migration would discard, rename and rewrite and what blocks it, writing nothing; `--apply` backs up each unblocked repo's flow data, migrates it and writes the layout stamp, and `--apply --abandon-open-runs` first abandons an open plan run that would otherwise block it.
- `tomlctl tasks check --slug <slug>` — the invariant gate over a flow's task DAG (cycles, dangling edges and the other classes the `flow-contract-task-store` skill lists); exits 1 on any error-class finding, 0 on warnings alone. See **Task store** below.
- `cargo nextest run --manifest-path tomlctl/Cargo.toml --no-fail-fast` — the full suite (275 s to 325 s on Windows, measured 2026-11-13 with this command, and drifting about 30% with machine load; give a gate a 900 s budget. Wall time is bound by file and process work under the antivirus filter, which slows every test 5 to 10 times when 14 run at once, and the crate has no doctests for nextest to miss). The integration tests are one executable, `it`, with each file under `tomlctl/tests/` a module of `tests/it.rs`: a new test file needs its `mod` line there, and one file's tests run with `cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^<file>::/)'`. The suite includes the gates for command↔CLI flag drift (`command_lint`) and for every carrier still invoking the skills it requires (`carrier_invokes_required_skills`). There are no CI workflows; the pre-commit hook runs only the `cli::dispatch::tests` subset, for the staged paths `.githooks/pre-commit` names.
- `cargo clippy --manifest-path tomlctl/Cargo.toml --all-targets` — lint
- `cargo doc --manifest-path tomlctl/Cargo.toml --lib --no-deps --document-private-items` — the only complete run of the rustdoc deny lints; the lib target narrows them otherwise
- `cargo audit --file Cargo.lock` — RUSTSEC check over the workspace lockfile (`cargo install cargo-audit` once). Run weekly and before releases; a CI snapshot is not a substitute for cadence.
- `bash scripts/verify-shared-blocks.sh` — the hook's verifier, runnable by hand

## Sibling crates

Each has its own `CLAUDE.md`, loaded when you work in that subtree:

- **`statusline/`** — native renderer for the Claude Code status line.
- **`glimpse/`** — live ratatui view of a flow's task graph and running agents, linking tomlctl as a library (snapshot, flow list, agent recording) rather than spawning it, so it needs a reinstall after tomlctl changes, with the async Claude Code hooks and herdr pane that drive it.

## Testing discipline

Two composable packages — `/test-bootstrap` (once per project, with the `flow-contract-showcase-bundle` skill as its showcase contract) and the model-invoked `test-author` skill.

## Task store

`.claude/flows/<slug>/tasks.toml` holds a flow's task DAG beside its `plan.toml`, and is the only place task rows live: `/plan` writes it through `tomlctl plan` and `tomlctl tasks`, and `/implement` reads and updates it. `tomlctl tasks check --slug <slug>` is the gate a carrier runs before it trusts the store. Field meanings, verb semantics and the writer rule are the `flow-contract-task-store` skill's (`claude/skills/flow-contract-task-store/SKILL.md`); the flag tables live in `claude/skills/tomlctl/references/tasks.md` (read verbs) and `tasks-write.md` (mutating verbs).

## Flow data layout

A repository's flow data — `.claude/flows/`, `.claude/review/`, and the `backlog.toml`, `inputs.toml`, `owners.toml` and `active-flow.toml` stores directly under `.claude/` — carries one layout stamp, `.claude/layout.toml`. tomlctl refuses every store access in a repository that holds flow data but no stamp, naming `cargo xtask migrate`, and stamps a repository with no flow data when it creates its first store. The store, run-directory and lens-directory names live in one module, `tomlctl/src/layout.rs`. Every flow is registered in `.claude/active-flow.toml`, which `tomlctl flow resolve` reads to pick a session's flow.

## Commit conventions

The `commit-conventions` skill (`claude/skills/commit-conventions/`, also `/commit`) drafts commit messages and PR descriptions per the project's resolved convention. Per-project config at `.claude/commit-conventions.toml`.

## Integrity sidecar (.sha256)

`tomlctl` writes a `<file>.sha256` sidecar on every mutating write (suppress with `--no-write-integrity`); `--verify-integrity` errors on mismatch and never auto-repairs. A mismatch can also mean line endings rather than content: if the store shows CRLF, do not refresh or `--fix`, and follow **Line endings** in `claude/skills/tomlctl/references/flow.md`.

- **It is NOT a tamper-evident seal.** It detects accidental corruption — a torn write, a tool that mangles the TOML, an out-of-band manual edit. Anyone who can write to `.claude/` can update the TOML and the sidecar together and the check still passes. For adversarial integrity, review git history and sign commits.
- **Mutating verbs auto-create a missing file** rather than erroring, so there is no need to hand-`Write` a skeleton before the first write to a store. `--no-create` restores the strict error, worth pairing with `--allow-outside`, where auto-create plus a typo can leave a stray file anywhere.

## Backlog capture

Tangential discoveries land in `.claude/backlog.toml`, with per-item evidence under `.claude/backlog-evidence/<id>/` (contents git-ignored, the directory marker tracked — `git add -f` a file to publish it).

- **The orchestrator is the only *agent* writer.** A plan worker surfaces candidates as `[[tangential]]` entries in its run note's block, and an `implement-*` or `research-*` agent on a `TANGENTIAL:` line; neither touches the store, and the orchestrator runs `backlog check` on each candidate before `backlog add`, so a rephrased rediscovery does not mint a second item. The human triages in glimpse (take, park, dismiss, reopen, resolve, set a pickup tier, queue and reorder rows for "do next") and files new captures in `.claude/inputs.toml`, which `/backlog` drains; the `flow-contract-user-inputs` skill owns that store.
- **Rows and directions.** An item can be corrected in place (`backlog_rows`), carries its detail and what it needs next, and a repeat sighting is recorded with `backlog seen` (`backlog_seen`). A direction is a proposal the user takes, parks or rejects in one pick (`backlog_directions`), and a rejected one is not proposed again.
- `/backlog` is the sweep command — triage, cluster, and compact what has accumulated.
- The `backlog-capture` skill owns the capture discipline (what earns an item, the verdict ladder, evidence policy); `claude/skills/tomlctl/references/backlog.md` is the flag reference.
