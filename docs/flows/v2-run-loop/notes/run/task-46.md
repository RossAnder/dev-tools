Status: done — gate.md and drain.md now route a finished visual fix round to a re-capture with no gate between, and send the closing full gate's result back by visual.md's "The closing gate"

```toml run-note
files_touched = [
  "claude/skills/implement-v2-engine/references/gate.md",
  "claude/skills/implement-v2-engine/references/drain.md",
  "claude/skills/implement-v2-engine/references/visual.md",
]

[[deviations]]
what = "The drain tells a finished visual fix round apart from a gate fix round by the newest fix-round [[changes]] row (reason opening `visual <id> round `, `gate <id> round ` or `base <id>: `), read with one `items list --where-regex ... --sort-by at:desc --limit 1`"
why = "The detail does not say how the drain knows which kind of round just finished. The reason prefixes already exist and are what visual.md and gate.md count rounds by. A session-local flag would not survive a /clear, and a new store field would be a schema change for one reader"
means = ""

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"

[[checks]]
command = "tomlctl items list .claude/flows/v2-run-loop/tasks.toml --array changes --where-regex \"reason=^(visual A round |gate A round |base A: )\" --sort-by at:desc --limit 1 --select reason,at --lines"
result = "pass"
```

## What changed

- `drain.md`, step 6, "Relaunch or stop": before the gate routing, a milestone with `ui_states` whose rows are all `done` reads the newest fix-round row. When that row is a visual round's, the drain skips gate.md and runs visual.md again from step 1, which re-captures under the next round and leaves the single full gate to its "The closing gate" section. Otherwise the existing routing is unchanged: the reproduce check, the settle drain, then the gate.
- `gate.md`, the pass paragraph of step 7: it used to say the visual pass's fix tasks "come back through ... this gate before the commit runs". It now says they come back through run-milestone step 3 but not through the gate. It also says how a full run that the closing gate asked for returns: on a pass it goes to the commit, and after fix rounds of its own, once their full run passes, it goes to visual.md step 1 under the same visual round. That matches visual.md's "The closing gate", so a clean closing gate does not trigger an extra recapture.
- `visual.md`: one pointer only. The "A visual fix round is not gated" sentence now names the drain's "Relaunch or stop" as the place that routes it. "The closing gate" section from task 23 is untouched.

No other gate behaviour changed: narrow rounds, base reruns, the held commands and the cap all read as before. I checked the routing query against this flow's own store: the regex, sort and limit print the newest gate-round row for milestone A.
