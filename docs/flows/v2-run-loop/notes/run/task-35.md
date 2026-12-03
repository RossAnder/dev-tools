Status: done — milestone and plan-review indexes carry capped escalations last; a missing worker agent type stops the pool with one error

```toml run-note
files_touched = ["claude/workflows/implement-v2-milestone.js", "claude/workflows/plan-v2-review.js", "claude/workflows/tests/harness.test.mjs"]

[[deviations]]
what = "plan-v2-review collects `escalate` only from the agents whose schemas it owns (surveyor, baselines verification, lead compose/settle/audit); the reverify verifiers' schemas arrive in args and are left unchanged, and each wave's cell escalations stay with the lead's settle phase rather than being repeated in the index"
why = "the verdict_return schema is the caller's and shared with review-v2.js; repeating the child pipeline's escalations would double-report what the lead already disposes of"
means = "allow an optional escalate string in each agent return schema"

[[deviations]]
what = "unstarted rows after a missing agent type are reported with the existing `blocked` status, not a new status; the first throw's task gets `error`, later throws from tasks already in flight get `error` entries but only a log line, so `errors` holds one line"
why = "the running engine's drain already reads `blocked` as never dispatched, and D29 forbids index changes beyond additions"
means = ""

[[deviations]]
what = "SCRIPT_VERSION bumped to 7 (milestone) and 4 (plan-v2-review)"
why = "the index shape gained a key; no engine reads the version value, so the key and its meaning are unchanged"
means = ""

[[tangential]]
kind = "debt"
area = "claude/agents/plan-worker-deep.md"
summary = "The worker prompt and the plan-worker agents' return object do not mention the new optional `escalate` field, so workers will not use it until their procedure names it"
why = "the milestone index now surfaces worker escalations, but nothing tells a worker it may send one"

[[checks]]
command = "node --check claude/workflows/tests/harness.test.mjs; compile both scripts as AsyncFunction bodies"
result = "pass"

[[checks]]
command = "grep -q escalations claude/workflows/implement-v2-milestone.js && grep -q 'not found' claude/workflows/tests/harness.test.mjs"
result = "pass"

[[checks]]
command = "node --test claude/workflows/tests/harness.test.mjs"
result = "not-run"
```

## What changed

- `claude/workflows/implement-v2-milestone.js`: `RETURN_SCHEMA` takes an optional `escalate` string; each real return's non-blank escalate is trimmed, cut to 300 characters and pushed as `{task, text}` to `escalations`, which the index carries last after every existing key (args and keys unchanged). A thrown error matching `/agent type\b.*\bnot found/i` records one `errors` line on its first occurrence, stops any new start, lets the tasks already in flight drain (later matching throws only log), and reports every still-pending task `blocked`. Other thrown errors behave as before.
- `claude/workflows/plan-v2-review.js`: the lead's compose, settle and audit schemas, the survey schema and the baseline schema take an optional `escalate`; a `collect` helper caps and stores each as `{from: <label>, text}` in `escalations`, added last to the index.
- `claude/workflows/tests/harness.test.mjs`: tests for empty-by-default escalations (both scripts, including a refused launch, and key order), a capped escalate surfacing, the agent-type stop (two in flight, one ready task never started, one dependent, exactly one index error), and a non-agent-type throw not stopping the pool.

The `node --test` accept check is marked Run by: gate, so it was not run here; the scripts and test file were syntax-checked only.
