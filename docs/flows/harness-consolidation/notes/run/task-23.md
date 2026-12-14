Status: done — the three acceptance checks now work on a flow's records alone, with the probing verdicts and pitfalls inlined into two-control-probe

```toml run-note
files_touched = [
  "claude/skills/review-v2-lenses/checks/two-control-probe.md",
  "claude/skills/review-v2-lenses/checks/falsifiability.md",
  "claude/skills/review-v2-lenses/checks/acceptance-contradiction.md",
]

[[deviations]]
what = "two-control-probe's verdict table uses the verdict vocabulary `plan probes` stores (healthy, vacuous, unsatisfiable, permanently-green, guard-alone, broken), judged by rc, not the old helper's stdout/stderr-column table"
why = "the check now reads stored verdicts, and step 4's reading judgement must reach the same verdicts the store holds; plan-probes.md states the two rule sets must not be mixed"
means = "inline the verdict table from acceptance-probing.md"

[[deviations]]
what = "falsifiability step 3 reads each milestone's gates with `tomlctl plan emit gate-list --slug <slug> --milestone <id>` (no --run-dir, so it writes nothing) and judges every break precondition statically from config and code"
why = "the baseline-log check is gone; plan view --for human does not print milestone gates, and gate-list without --run-dir is read-only per plan-engine.md"
means = "judge statically against milestone gates"

[[deviations]]
what = "the cut markdown-only mapping rows (success: keys, today: baselines, the predicted-unverified label, the (regression guard) tag) were dropped rather than translated; probe-absent got an explicit severity rule and guard-alone joined vacuous as critical"
why = "records have no such fields; guard-alone is the store's verdict for the guard-without-companion case the old vacuous bullet covered"
means = ""

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 23"
result = "pass"
```

## What changed

- `claude/skills/review-v2-lenses/checks/two-control-probe.md`: the markdown `## Runs` (batch, helper, loading `acceptance-probing.md`) is gone; the old `## v2 flow` steps are now `## Runs`. `## Interpreting the result` carries the polarity rules, a verdict table in the stored-verdict vocabulary, and the pitfalls (expected `(new)`/installed-binary pre-states, last-stage exit status, quoting slips, `cd` inside the check, the three known traps, unrunnable environments). The mapping targets `task:<ref>.spec.accept[<n>]` with `expect`/`new`.
- `claude/skills/review-v2-lenses/checks/falsifiability.md`: steps 1–2 read `spec.accept`; step 3 judges break preconditions statically against the milestone gates; the `## v2 flow` section folded in; the mapping uses `target`/`expect`/`new`, and a missing perturbation is an append at `spec.accept[+]`.
- `claude/skills/review-v2-lenses/checks/acceptance-contradiction.md`: the record scan is the body; the mapping uses `target`/`expect`/`new`; "as /review-plan assigns" dropped.

All three keep the `## Runs`, `## Interpreting the result`, `## Fence or finding mapping` sections the catalogue requires, and the frontmatter is unchanged. The task check (including the accept rg) passed.
