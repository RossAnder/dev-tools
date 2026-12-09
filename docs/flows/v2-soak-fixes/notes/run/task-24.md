Status: done — run-list runs each distinct filled rerun once, and the narrow list gives one entry per distinct filled text, naming every full command it stands for

```toml run-note
files_touched = [
  "tomlctl/src/gate/run_list.rs",
  "tomlctl/src/plan/gate/list.rs",
  "tomlctl/src/plan/gate/record.rs",
  "tomlctl/src/plan/next.rs",
  "tomlctl/src/plan/emit.rs",
  "tomlctl/tests/gate_run_list.rs",
  "tomlctl/tests/plan_emit.rs",
  "tomlctl/tests/gate_replay.rs",
  "claude/skills/tomlctl/references/plan-engine.md",
  "claude/skills/tomlctl/references/gate.md",
]

[[deviations]]
what = "`narrows` stays one string when an entry stands for one full command and becomes an array only when it stands for several"
why = "This keeps every existing narrow list byte-for-byte unchanged, along with the engine skill's gate-fix.md, which describes `narrows` as the one full command and is not this task's file. The other option was an array every time. That is a cleaner schema, but it changes the output of every narrow list and makes gate-fix.md wrong. Readers go through `narrows_of`, which accepts either form."
means = ""

[[deviations]]
what = "A reused rerun's row repeats the first rerun's exit, summary and duration_s, its `total_s` adds nothing, and its `<id>.rerun.log` is a copy of the first rerun's log"
why = "RerunResult lives in gate/run_dir.rs, which this task does not hold, so it has no field to mark a reuse. Copying the log keeps the per-id file layout that readers expect."
means = ""

[[deviations]]
what = "A `base` acceptance that names a deduplicated narrow text records one waiver per full command the text stands for. One that names a single full command records only that command."
why = "The detail says the record's row mapping follows the text-to-commands map. Expanding the waiver lets only_routed_base match it from whichever full command routes the failure."
means = ""

[[tangential]]
kind = "debt"
area = "tomlctl/src/plan/gate/list.rs"
summary = "A base list keeps one entry per failing command, so two failing full commands that share one deduplicated narrow entry put the same command text into the base run twice, and it runs twice"
why = "The positional base-row contract needs one row per failing command. Only the filled rerun is memoised, not the whole script, so a base rerun still pays for the duplicate."

[[tangential]]
kind = "debt"
area = "tomlctl/src/plan/gate/run_dir.rs"
summary = "A TRX (dotnet) entry's rerun template is rewritten with that entry's own report path, so two dotnet entries never fill to identical text, and rerun deduplication never applies to them"
why = "For dotnet, a gate and an accept check that fail the same test still rerun it twice"

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 24"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^gate_replay::tier_stop_a_cheap_failure/) | test(/^plan_emit::narrow_/)'"
result = "pass"
```

## What changed

- `tomlctl/src/gate/run_list.rs`: `Runner` now keeps a memo of the reruns it has run, keyed by filled text. A new `Runner::rerun` method writes the rerun script, sets the first report aside, launches the rerun and reads it. When a later entry fills the same text, it reuses the memoised exit, facts and qualified names and copies the earlier rerun log to its own `<id>.rerun.log`. A rerun cut short by the budget or a stop is not memoised.
- `tomlctl/src/plan/gate/list.rs`: `narrow_list` merges entries whose filled text is identical. Their `narrows` becomes an array (through `add_narrows`) and their `locks` are combined. New `narrows_of` reads either form of `narrows`. `stands_for` now returns `BTreeMap<String, Vec<String>>`, and `full_command` became `full_commands`. `narrow_run_entry` takes the tier and runner of the first known full command, the longest timeout, and the build lock if any of them takes it. `base_list` matches an entry when its `narrows` names any of the full commands and skips it when any of them is held. A fix row's accept check counts as listed when an array `narrows` names it.
- `tomlctl/src/plan/gate/record.rs`: `--base` accepts a skip row that names any of the full commands, and counts a row as a gate when any of them is a gate. `check_accept` returns the full commands for each payload entry, and a `base` acceptance records one waiver per full command.
- `tomlctl/src/plan/next.rs`: `only_routed_base` matches a waiver against any of the full commands.
- `tomlctl/src/plan/emit.rs`: the held split reads `narrows` through `narrows_of`.
- Tests: added `gate_run_list::rerun_dedup_two_entries_with_identical_filled_reruns_launch_one_rerun` and `plan_emit::narrow_rerun_dedup_lists_one_entry_for_identical_filled_reruns`, which also covers mapping a narrow run back. The `gate_replay` tier-stop test now reads an array `narrows` too.
- Docs: `plan-engine.md` documents the shared entry, the array form of `narrows` and how each run entry is built from several full commands. `gate.md` documents rerun deduplication in step 2 of the failure handling.

The first task-check call reported the accept check `not_run` (budget) while the crate compiled. The second call, with the build warm, passed all 11 checks, and both `rerun_dedup` tests passed in it.
