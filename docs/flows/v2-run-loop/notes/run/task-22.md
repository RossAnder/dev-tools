Status: done — gate.md now gates fix rounds on the narrow list, reaps stopped gates and builds the base tree through `tomlctl gate`

```toml run-note
files_touched = ["claude/skills/implement-v2-engine/references/gate.md"]

[[deviations]]
what = "The base rerun's item list comes from `plan emit gate-list --narrow <n>` run right after the failing round is recorded, rather than from filling each command's `rerun:` template by hand"
why = "At that point the narrow list holds exactly the round's failing commands in run order with their stored reruns already filled, so the base dispatch and the fix round share one fill rule. The other option was to keep the hand fill and only swap the worktree steps for `gate base`. That keeps the old text but leaves two fill rules that can drift apart."
means = "design/gate.md#how-the-harness-uses-it: the narrow list run inside the tree"

[[deviations]]
what = "The held or timeout re-dispatch records from its own `<run_dir>/blocks.txt`, not from a scratch file named implement-<id>-<n>-gate-rerun.txt"
why = "Each dispatch has its own run_dir under `<runs>`, and the verification agent writes blocks.txt there. The old scratch file name assumed the orchestrator copied reply text, which the same file forbids."
means = "detail: gate run directories move to .implement-v2-runs/<slug>/"

[[deviations]]
what = "Each default reason gets a fixed description: the base waiver's 'Waived: it fails at the milestone's base, so it predates this work.', accept-and-commit's and extra-round's descriptions, and 'Only routed base failures remain' as the why of the automatic routed-base acceptance"
why = "Under v2-dialogue rule 8 a label is 1 to 5 words, so rule 2's default reason goes in the option's description. The routed-base acceptance had no stated why at all, and the verb refuses a blank one."
means = "decision D21: the picked label is the default reason"

[[checks]]
command = "grep -q -- '--narrow' claude/skills/implement-v2-engine/references/gate.md && grep -q 'gate reap' claude/skills/implement-v2-engine/references/gate.md && grep -q 'gate base add' claude/skills/implement-v2-engine/references/gate.md"
result = "pass"

[[checks]]
command = "! grep -q 'git worktree add' claude/skills/implement-v2-engine/references/gate.md"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"
```

## What changed

`claude/skills/implement-v2-engine/references/gate.md`, edited in place and not split:

- **Run directory.** It defines `<runs>`, the absolute path `.implement-v2-runs/<slug>` under the repository root. Gate run directories are now `<runs>/gate-<id>-<n>-<k>`, and the base rerun's blocks file, when skip lines are needed, is `<runs>/gate-<id>-<n>-base.txt`. The base tree's `--at` and the other staged payloads stay in `<scratch>`.
- **The gate list.** The description of `gate-list` now covers each entry's `rerun` and `lock` and the `base: {links, copies}` object. The old "The verb prints no options" line is replaced: an entry's `rerun` becomes its `rerun:` line and its `lock` its `lock:` line. A judged `rerun:` is added only when the entry has none, and the `dotnet test` form is now listed. The `transient:` patterns come from CLAUDE.md, or from AGENTS.md where the directory has no CLAUDE.md (D12).
- **Narrow rounds.** These follow `design/gate.md#narrow-rounds`. After a fix round the gate runs `plan emit gate-list --narrow <n>` and records it with `--round <n+1> --narrow`. When the narrow run passes, the full list (`--after-round <n>`) runs once in the same round. A narrow run never passes the gate. Fix rows carry `gate <id> round <n+1>: `. A `--rerun` merge into a narrow run adds `--narrow`. Held commands stay held in narrow lists, matched through `narrows`. When the latest run past the cap is narrow, the full list runs before the question, since the verb refuses an `accept` while the latest run is narrow.
- **Stopped gate.** The hand pid-kill recipe is replaced by `tomlctl gate reap --run-dir <run_dir> --lock <path>`, with the dispatch's locks. Survivors go to `needs_human`. A stopped base dispatch also runs `gate base remove`.
- **Base rerun.** `git worktree add` and `git worktree remove` are gone, along with the hand linking and copying. In their place: `gate base add --at <scratch>/base-<id>-<n>`, with the declared `base.links`/`base.copies` taking precedence, and links and copies chosen as before when none are declared. Then a dispatch of the narrow list's commands prefixed with `cd <base> && `, with each lock path rebased into the tree. Then `gate base remove`, which is never skipped. A `flaky` block is stated never to get a base rerun.
- **Questions (v2-dialogue).** One sentence near the top states that every question follows the skill. Under that rule:
  - The base-failure question (fix / backlog / waive, with backlog as the leave-it option) and the past-last-round question (accept / one more round / leave uncommitted) take the picked option's description as `why`, and the user's note overrides it.
  - The held-binary question's labels were shortened to fit five words.
  - The decision-amendment `evidence` takes the picked label or the note.

No tangential findings.
