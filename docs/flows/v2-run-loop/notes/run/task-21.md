Status: done — workers wait up to 30 minutes for an answer or a release, and route `.claude/` writes through a request writes item

```toml run-note
files_touched = [
  "claude/agents/plan-worker-lite.md",
  "claude/agents/plan-worker-deep.md",
  "claude/skills/implement-v2-engine/references/questions.md",
  "claude/skills/implement-v2-engine/references/requests.md",
]

[[deviations]]
what = "The orchestrator releases a question with `tomlctl inputs handle <qid> --by implement-v2 --note \"released: ...\"`, not `tomlctl inputs withdraw`; the worker's wait ends when the question leaves `new` and tells an answer from a release by whether an answer record exists"
why = "The flow-contract-user-inputs skill reserves withdraw for the user and tells agents to retire a question with handle and a note instead (its writer-rules paragraph and its async-questions section). Following the detail would have broken that contract, which this task cannot edit. The worker loop accepts either verb, so switching to withdraw later changes only questions.md"
means = "detail: the orchestrator releases a question with tomlctl inputs withdraw"

[[deviations]]
what = "The worker's question options are now at most five words, with each option's cost stated in the prompt"
why = "v2-dialogue rule 7 relays worker options verbatim as picker labels of 1 to 5 words and sends longer options to plain chat. Short options keep the relay on the picker"
means = "none; small alignment inside the edited step"

[[deviations]]
what = "A denied writes item that the task cannot do without parks the row (listed in the parked bullet), and requests.md tells the drain to add a granted writes target to the row's files under a `granted write <id>:` reason"
why = "Only the orchestrator or a person can write under .claude/, and the lane check reads granted paths but not granted writes, so a target named only by the spec would otherwise stay with no row"
means = "none; the detail does not cover the denial or the drain's apply step"

[[tangential]]
kind = "bug"
area = "tomlctl/src/plan/lane.rs"
summary = "lane_paths counts the granted, unapplied `paths` of a request in the requester's lane but not its granted `writes`, so a writes target that only the task's spec names shows under out_of_lane with no holder until the drain applies the grant"
why = "The drain could take a granted .claude/ write for a stray edit. requests.md documents the workaround; the lane check should count granted writes targets the same way as granted paths"

[[checks]]
command = "bash scripts/verify-shared-blocks.sh"
result = "pass"

[[checks]]
command = "grep -q 'v2-dialogue' claude/skills/implement-v2-engine/references/questions.md"
result = "pass"

[[checks]]
command = "grep -q 'writes' claude/skills/tomlctl/references/plan-request.md && grep -q 'writes' claude/skills/implement-v2-engine/references/requests.md"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"
```

## What changed

**plan-worker-lite.md and plan-worker-deep.md** (same edits in both shared blocks; parity verifier OK):
- Asking the user: step 3's wait now ends when the question leaves `new` (`--where-not status=new`). It is a loop of calls of at most 170 s each, up to ten calls (about 30 minutes), and the worker keeps its files and pool slot while it waits. Step 4 picks the branch by reading the answer record once. An answer means carry on. No answer, either because the question was released or because the cap was reached, means park as before. Options are at most five words each, with their costs stated in the prompt.
- Asking the orchestrator: a third kind of item, the write. The worker stages the file's whole content under `.implement-v2-runs/<slug>/` and posts `writes: [{path, from}]` for a `.claude/` file that its files or spec name. Step 4 reads `writes` and treats a granted write as already copied by tomlctl, listing it in `files_touched`. If a write the task cannot do without is denied, the row is parked.
- Forbidden ops: `.claude/` stays off-limits to Write and Edit, and the note says where the write route goes. The staged copy under `.implement-v2-runs/<slug>/` is an allowed edit outside the task's files.

**questions.md**: rewritten down to the worker relay. It points to the `v2-dialogue` skill for the generic rule and applies its rule 7: verbatim labels with no leave-it option, and a chat fallback for a text question, more than four options, or long options, which used to go unasked. The 600-second wording is replaced by the real wait (calls of 170 s each, up to about 30 minutes, slot and files held). It now records that a SendMessage sent while a picker is open is queued, not lost, and keeps the rule to settle requests first. A new section, "Releasing a question", covers when and how to release (`inputs handle --note "released: ..."`). A dismissed question is released. At the drain, a released question is re-asked and its pick is recorded only as the bound decision, since `inputs answer` refuses a handled question. The live-run writes now list the release's `inputs handle`.

**requests.md**: the worker wait is described accurately (four calls of 170 s each, about 11 minutes). Added a writes item (`w<k>`): what `add` has already denied, how to judge the staged content (grant, deny, or `needs-user`), and that a grant goes only through `plan request rule`, which copies the file, never through the orchestrator's own Write. It also covers `rule`'s batch refusal for a failed writes re-check or copy, a writes target in the lane check (see the tangential), adding a granted writes target to the row's files at the apply step, and a writes item that was breached or not audited. The picker-queue line is updated.

**Not checked:** the "queued, not lost" behaviour of a SendMessage during an open picker is recorded as the task's action states it; this run did not observe it.
