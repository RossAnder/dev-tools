Status: done — test-bootstrap carries its own vet steps and invokes only the showcase-bundle skill

```toml run-note
files_touched = ["claude/commands/test-bootstrap.md", "tomlctl/src/cli/dispatch/tests/carriers.rs"]

[[deviations]]
what = "Inlined steps renumbered 1-7 (source steps 1-5, 7, 8), and the per-candidate deps.dev, install-command, schema and CI-parse checks of the old sample-size paragraph merged into step 4; the console line names agents Agent-A..D instead of a numeric index"
why = "The dropped vet_events step left a gap in the numbering, and the agent_index wording was to go; keeping the sample size and the test-bootstrap checks in the spot-check step keeps one place for sampling rules"
means = ""

[[deviations]]
what = "Step 4's lockfile check reads 'against the lockfile when the project has one'"
why = "test-bootstrap runs on projects that may not have a lockfile for the recommended tools yet"
means = ""

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 32"
result = "pass"
```

## What changed

- `claude/commands/test-bootstrap.md`: the not-flow-aware sentence no longer names the `/plan-new` → `/implement` → `/review` lifecycle. Phase 2.5's invocation of the vet-research skill and its sample-size paragraph are replaced by the inlined general pass: triage, ESCALATE-TO-DEEP, the low-confidence/anchor drop rule (without the deferred/wontfix/wontapply ledger clause), the spot-check (sample at least 5, without the pattern-finding sweep paragraph), drop/downgrade with rationale, the mandatory console line, and the >30% re-dispatch rule. The vet_events write step is gone whole, and a closing line says the pass writes nothing but console lines. The pre-vet targeted rules, the "not optional" paragraph and the cache paragraph are unchanged; the showcase-bundle references are kept.
- `tomlctl/src/cli/dispatch/tests/carriers.rs`: test-bootstrap's row of `carrier_invokes_required_skills` lists only `flow-contract-showcase-bundle`. The file already held other tasks' uncommitted edits to other rows; they were left as found.
