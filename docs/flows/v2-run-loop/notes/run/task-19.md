Status: done — every v2 carrier invokes v2-dialogue in pre-flight, the carriers require the milestone A features, implement-v2 checks worker agent types and reads AGENTS.md, and /apply-v2 with no ids takes the last triage's picks

```toml run-note
files_touched = [
  "claude/commands/plan-v2.md",
  "claude/commands/implement-v2.md",
  "claude/commands/review-v2.md",
  "claude/commands/optimise-v2.md",
  "claude/commands/review-plan-v2.md",
  "claude/commands/apply-v2.md",
  "tomlctl/src/cli/dispatch/tests/skills.rs",
]

[[deviations]]
what = "apply-v2's --require line takes implement-v2's whole capability list plus review_apply_picks, not only the eight new milestone A names"
why = "the detail says apply-v2 requires everything implement-v2 requires because it hands over to that engine; before this edit apply-v2 already lacked older names implement-v2 requires, such as gate_probes and agents_audit"
means = "detail: apply-v2 review_apply_picks and everything implement-v2 requires"

[[deviations]]
what = "apply-v2 also got the worker-agent pre-flight check, written out in full"
why = "the outcome says every v2 command refuses missing workers before it starts, and apply-v2 launches the same workers through the execution engine; D11 names only implement-v2"
means = "D11 binds claude/commands/implement-v2.md"

[[deviations]]
what = "the ui-inspector half of the worker check runs once the engine has picked a UI milestone, before its Launch step, not in carrier pre-flight"
why = "carrier pre-flight runs before the milestone is chosen, so it cannot yet tell whether the milestone is a UI one"
means = "D11: and ui-inspector for a UI milestone"

[[deviations]]
what = "optimise-v2's branch-range AskUserQuestion and review-plan-v2's merge offer were reshaped to the dialogue rule (recommended first, labels within five words, a leave-it option, previews on merge mode)"
why = "the action asks for the merge offer to follow the dialogue rule; the optimise-v2 pick is the only other question site in this task's files"
means = ""

[[tangential]]
kind = "bug"
area = "claude/agents/verification.md"
summary = "guidance_lint fails on a 2>/dev/null stderr redirect in a bash fence at the new gate run example"
why = "the dispatch-tests gate fails the milestone until it is fixed; the file belongs to a sibling task in flight"

[[checks]]
command = "bash -c 'for f in plan-v2 implement-v2 review-v2 optimise-v2 review-plan-v2 apply-v2; do grep -q v2-dialogue claude/commands/$f.md || exit 1; done'"
result = "pass"

[[checks]]
command = "grep -q 'plan-worker-lite' claude/commands/implement-v2.md && grep -q 'AGENTS.md' claude/commands/implement-v2.md"
result = "pass"

[[checks]]
command = "grep -q 'v2-dialogue' tomlctl/src/cli/dispatch/tests/skills.rs"
result = "pass"

[[checks]]
command = "rustfmt --edition 2024 --check tomlctl/src/cli/dispatch/tests/skills.rs"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "fail"

[[checks]]
command = "tomlctl capabilities --require <each edited carrier's list>"
result = "pass"
```

## What changed

- `claude/commands/plan-v2.md`: pre-flight step 2 invokes `v2-dialogue`; the require line adds `gate_metadata` and `review_apply_digest_refresh`; later steps renumbered.
- `claude/commands/implement-v2.md`: pre-flight step 2 invokes `v2-dialogue`; the require line adds `gate_metadata,gate_narrow,gate_reap,gate_base,plan_request_writes,report_tracked_stores,plan_emit_commit_notes,plan_next`; new step 6 stops when `plan-worker-lite`, `plan-worker-deep` or `verification` is not among the session's agent types, naming the link scripts and a new session, with `ui-inspector` checked the same way once a UI milestone is picked; the hooksPath step reads `AGENTS.md` when the root has no `CLAUDE.md`.
- `claude/commands/apply-v2.md`: pre-flight invokes `v2-dialogue`; the require line adds `review_apply_picks` and every name implement-v2 requires; the same worker-agent check; a new binding row says that with neither ids nor `--all` the newest finished code- or perf-family run's recorded apply picks are used, named before scheduling, and the command stops as before when none were recorded.
- `claude/commands/review-v2.md`: Run step 2 invokes `v2-dialogue`.
- `claude/commands/optimise-v2.md`: stage 0 invokes `v2-dialogue`; the branch-range question follows the rule; the profile-baseline ladder and the Focal Points Brief read `AGENTS.md` when the project has no `CLAUDE.md`.
- `claude/commands/review-plan-v2.md`: stage 0 invokes `v2-dialogue` in either mode; the merge offer's Q2 has a recommended first option, five-word labels, a preview per option and a `Leave them open` option, and a skipped merge is reported as needing the user.
- `tomlctl/src/cli/dispatch/tests/skills.rs`: `carrier_invokes_required_skills` requires `v2-dialogue` for all six v2 carriers.

## Checks

Each capability list I edited was run against the installed binary and passed. `carrier_invokes_required_skills` passes. The dispatch-tests subset fails only on `guidance_lint` at `claude/agents/verification.md`, a sibling's file in flight, so I left it alone. The milestone A capabilities contract (C8) passes against the installed binary.
