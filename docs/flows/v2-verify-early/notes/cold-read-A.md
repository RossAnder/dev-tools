Verdict: Milestone A can mostly be carried out as written, but 6 unactionable points and 1 false premise stop it, in tasks 2-8.

```toml sources
read_at = "923b8f4ae4f2becf50f0bdd93e4df83dbd17ed36"
dirty = []

[[source]]
path = "tomlctl/Cargo.toml"
claim = "tomlctl has no XML crate (toml, serde_json, regex, globset and others only), so JUnit and TRX reading needs a new dependency or a hand-written reader"

[[source]]
path = "claude/agents/verification.md"
line = 54
claim = "extract.sh is one undivided heredoc, lines 54-82. Lines 58 and 70 parse Playwright-style summaries and file:line:col failures, line 72 Go '--- FAIL:', line 79 counts 'N rerun' flaky markers, line 76 ends in a locale-dependent 'sort -u'"

[[source]]
path = "tomlctl/src/plan/emit.rs"
line = 299
claim = "plan emit gate-list prints the milestone's base object here, in gate_list, not in plan/gate/list.rs"

[[source]]
path = "tomlctl/src/plan/gate/list.rs"
line = 437
claim = "fill_rerun and escape_regex (line 472) live here and list.rs has no base printing, which confirms the task 2 premise"

[[source]]
path = "tomlctl/src/plan/lane.rs"
line = 899
claim = "a test builds a MilestoneSpec struct literal that lists base_links and base_copies; it will not compile once task 8 adds fields, and the file is outside task 8's list"

[[source]]
path = "tomlctl/src/tasks/milestones.rs"
line = 294
claim = "a second MilestoneSpec struct literal outside task 8's files"

[[source]]
path = "tomlctl/src/tasks/schema.rs"
line = 27
claim = "SCHEMA_VERSION 6 is stamped for base_links and base_copies, so that an older binary refuses the stamp instead of dropping keys; holds_v6_keys is at line 620"

[[source]]
path = "tomlctl/src/cli/types/cmd.rs"
line = 369
claim = "GateBaseAddArgs has a required --at and no name argument"

[[source]]
path = "tomlctl/src/plan/holders.rs"
line = 92
claim = "unwritable refuses any target with a .sha256 sidecar, and TOMLCTL_STORES is at line 77, which confirms the task 9 premise"

[[source]]
path = "tomlctl/src/plan/view.rs"
line = 651
claim = "bind_names fans a task bind out to every row sharing a file, which confirms the task 10 premise"

[[source]]
path = "tomlctl/src/plan/run_report.rs"
line = 350
claim = "narrow_test knows only cargo test and cargo nextest run"

[[source]]
path = "tomlctl/src/agents/audit.rs"
line = 16
claim = "DEFAULT_PATTERNS flags any bun/npm/vitest/jest/dotnet test or pytest run"

[[source]]
path = "tomlctl/src/generated.rs"
line = 32
claim = "load(root) is the precedent for the task 1 loader"

[[source]]
path = "tomlctl/tests/plan_check.rs"
line = 55
claim = "plan_check fixtures use gates = [\"cargo test\"], which task 2 classes as stops_early"
```

## Unactionable

1. **Tasks 2, 3 and 5: no task settles who writes `read_report`, or how it parses XML.** The design puts `read_report(path, format)` for JUnit, vitest JSON and TRX in the runner module, and `mod.rs` "holds the types and the dispatch". Task 2's Action names `read_report`, but its Detail never says which formats it implements. Task 3 says "read_report reads it" for a "JSON or JUnit report" and leaves the choice between them to the worker, and it may not change `mod.rs` beyond registration. Task 5 reads "TRX or JUnit". So JUnit could be read by js, python or dotnet, and no one owns the shared reader. On top of that, `tomlctl/Cargo.toml` has no XML crate, and neither `tomlctl/Cargo.toml` nor `Cargo.lock` is in any task's files, while every task says "Touch no file outside this task's files". A worker has to guess whether to hand-roll an XML reader or ask for a dependency, and which file the JUnit reader goes in.

2. **Tasks 2-6: some parts of `extract.sh` belong to no adapter.** Task 2 ports "the nextest and libtest parts" and tasks 3, 4 and 5 port bun/vitest/jest, pytest and dotnet. The heredoc also parses Playwright-style summaries (`verification.md:58`) and their `path:line:col` failures (`:70`), Go's `--- FAIL:` (`:72`), and pytest-rerunfailures' `N rerun` in FLAKY_MARKERS (`:79`). The design says that with no runner `parse_log` "tries every format, as the shell does", and task 6 demands byte-identical output. No task says whether those lines are ported, where they go, or whether they may be dropped. D14 later replaces the heredoc with `gate extract`, so dropping them silently would change v1 behaviour, which is a non-goal.

3. **Task 6: the golden files depend on locale.** The heredoc ends in `sort -u` (`verification.md:76`), which collates by the current locale. A Rust port sorts by byte. Task 6 requires "byte for byte" equality with goldens produced by running the heredoc, but never says to run it under `LC_ALL=C`, or that the Rust side must match a locale order. Ids that mix case or punctuation will differ, and the worker has to pick.

4. **Task 7: the default location `tomlctl/base/<repo hash>/<name>` is not defined.** `GateBaseAddArgs` (`cmd.rs:369`) has a required `--at` and no name argument. Neither the task nor the design says what `<name>` is (the revision? a new flag?), or what `<repo hash>` hashes (the canonical root path? which hash?). The `default_root_*` tests cannot be written without picking both.

5. **Task 8: adding fields to `MilestoneSpec` breaks struct literals outside its files.** Test helpers build `MilestoneSpec { ... base_links, base_copies }` literally at `tomlctl/src/plan/lane.rs:899` and `tomlctl/src/tasks/milestones.rs:294`. With two new fields those stop compiling, and neither file is in task 8's list. The worker must edit outside its lane or stall.

6. **Task 8: the schema version for the new keys is not settled.** `schema.rs:27` stamps version 6 for `base_links` and `base_copies`, "so a binary that only knows an older version refuses that stamp rather than dropping those keys". "Follow how base_links and base_copies are stored" does not say whether `base_overlays` and `base_cleanup` join `holds_v6_keys`, which a v6 binary would then silently drop, or get a new v7 stamp along with whatever else a bump touches.

## False premise

- **Task 8:** "print them under base in plan emit gate-list", with `tomlctl/src/plan/gate/list.rs` as the file that does it. But the `base` object is built in `gate_list` in `tomlctl/src/plan/emit.rs:299-301`, and `list.rs` holds no base printing (its only "base" matches are fix-row reasons near line 403). `emit.rs` is not in task 8's files.

## Not counted (observations)

- Task 11: once `plan/gate-unrecognised` lands, every milestone gate in this repo's own plans (`bash scripts/gate-stamp.sh run <id>`) will draw that warning, and no task in A writes a `.claude/gates.toml`. It is only a warning, so it does not block the task.
- Task 11: the `plan_check` fixtures use `gates = ["cargo test"]` (`tests/plan_check.rs:55` and others), which task 2 classes as stops_early. The existing assertions filter by class, so they look safe, but each fixture will gain a warning.
- The `Run by: gate` checks build, and the Details also tell the worker to run them. CLAUDE.md allows a worker to run its own narrow test, so these are not a conflict.

## Check commands

- Task 1, `test -f claude/skills/tomlctl/references/gates-config.md`: exit 1 (the file is absent, as expected). It discriminates.
- Task 2, `test "$(grep -rl 'fn escape_regex' tomlctl/src | wc -l)" = 1 && grep -q 'fn escape_regex' tomlctl/src/gate/runner/rerun.rs`: exit 2. The first half already holds (the one copy is in `list.rs`), and grep fails on the missing `rerun.rs`. It discriminates.
- Task 6, `grep -q 'gate extract' ... && grep -q 'gate rerun' claude/skills/tomlctl/references/gate.md`: exit 1. It discriminates.
- The premise probes for tasks 1, 2 (three probes), 7, 8 (base), 9, 10 and 12 all exit 0 at HEAD 923b8f4a.
- I did not run any of the `cargo nextest run ... --no-tests=fail -E ...` checks, because each builds the crate. Their filters name test prefixes that do not exist yet, so `--no-tests=fail` makes them discriminate. cargo-nextest 0.9.133 supports `--no-tests`. They are left to the orchestrator.

## Coverage

I read the worker views and file lists for tasks 1-12, along with `generated.rs`, `gate/mod.rs`, `cli/types/cmd.rs` (GateOp and the base args), `gate/base.rs` (refusal), `plan/gate/list.rs` (fill_rerun and escape_regex), `plan/gate/record.rs` (without_passes), `plan/emit.rs` (gate_list), `tasks/schema.rs` (version stamps and holds_v6_keys), the MilestoneSpec literal sites, `plan/holders.rs`, `plan/request.rs` (apply_staged and rule), `plan/view.rs` (bind_names), `tests/plan_view.rs:1148`, `plan/run_report.rs` (narrow_test), `agents/audit.rs` (DEFAULT_PATTERNS), `tests/plan_check.rs` (gate fixtures), `verification.md:43-89` and `tomlctl/Cargo.toml`. I checked that `notes/runner-adapters.md`, `notes/base-tree.md` and `notes/view-binding.md` exist but did not read them, to stay cold. So I could not check whether they hold the nextest forms, git commands and simulation that tasks 2-5, 7 and 10 defer to.
