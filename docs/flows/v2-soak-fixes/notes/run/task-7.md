Status: done — the audit drops time/timeout/nice/env prefixes, passes single-project dotnet builds and cheap-tier runs, and flags index-changing git

```toml run-note
files_touched = ["tomlctl/src/agents/audit.rs", "tomlctl/tests/agents_audit.rs", "claude/skills/tomlctl/references/agents.md"]

[[deviations]]
what = "The single-project build and cheap-tier exemptions live in worker_run, not in the default patterns: `dotnet build` stays a default pattern and a one-project build is exempted afterwards"
why = "The regex crate has no lookahead, so 'exactly one .csproj/.fsproj target' cannot be a pattern; worker_run is also what plan run report calls per segment, so both callers get the fix from one place"
means = ""

[[deviations]]
what = "A cheap-tier run is exempt only when its words up to the first shell operator match no default pattern"
why = "A [[gate]] entry with no runner defaults to tier cheap, so a project entry such as match='^dotnet build' would otherwise exempt whole-solution builds, which the detail says stay a breach. Alternative weighed: exempt only configured entries of explicit tier cheap; rejected because the unconfigured cheap tools (clippy, tsc, svelte-check) are equally a worker's own check"
means = ""

[[tangential]]
kind = "bug"
area = "tomlctl/src/plan/run_report.rs"
summary = "plan run report still breaches a worker that runs a cheap-tier milestone gate verbatim (e.g. `bun run check`): Allowed::segment returns the worker-check verdict for a verbatim gate before it consults audit::worker_run"
why = "agents audit now passes such a run, so the two verdicts disagree; the fix is to let segment() fall through to worker_run when the gate is tiered cheap. run_report.rs was held by a sibling task, so it was left alone"

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 7"
result = "pass"
```

## What changed

- `tomlctl/src/agents/audit.rs`: `worker_run` now first applies `without_wrappers`, which drops leading `time [-p]`, `timeout [options] <duration>`, `nice [options]`, `env [options]` and unquoted `NAME=value` words (keeping a leading `cd <dir> &&`). It then also accepts `single_project_build` (a `dotnet build` whose single positional target ends `.csproj`/`.fsproj`, skipping the values of dotnet build's valued options; a `.sln`, `.slnx`, directory or no target stays a breach) and `cheap_run` (the runner module tiers the command cheap and no default pattern matches its words). Two default patterns were added for index-changing git: `git rm|add|mv|stage` and `git restore --staged|-S`, both allowing `-C`/`-c` global options. The compiled defaults are now one `LazyLock`, reused by `compile`. New unit tests cover the wrappers, single-project builds, cheap-tier runs and the git patterns; the existing default-pattern tests are unchanged.
- `tomlctl/tests/agents_audit.rs`: three black-box tests: time-prefixed narrow runs and single-project builds pass while whole builds are reported; index-changing git commands are reported; a cheap-tier gate passes once `.claude/gates.toml` tiers it cheap while a suite-tier gate is still reported.
- `claude/skills/tomlctl/references/agents.md`: the default-pattern row names the git index commands, and the worker-run paragraph describes the prefix dropping, the single-project build and the cheap-tier rule.

Because `plan run report` judges each segment through `audit::worker_run`, the `time` prefix and single-project build fixes reach the report too; the verbatim cheap gate case there does not (see the tangential entry).
