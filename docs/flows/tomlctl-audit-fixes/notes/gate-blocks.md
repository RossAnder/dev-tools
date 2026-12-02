Verdict: The parser (tomlctl/src/plan/gate_blocks.rs:32-66) accepts only a `outcome: pass | command: …` line or a `command:` line directly followed by an `outcome:` line, and silently skips every other line; the audit's three sessions produced three drifts (outcome-before-command, a pipe-joined fail header, a `command:` line before a pass line), two of which recorded a failed gate as a pass. `verification` can write the file itself through Bash into its own `<D>` by a Step-0 helper script that prints each entry from `cN.sh`, `cN.exit` and the extractor's output, so the model never composes the bytes.

## Answer

**How it parses today.** `plan run gate --blocks <src>` reads the file whole with `fs::read_to_string`, or stdin for `-` (run_gate.rs:726-731), and hands it to `gate_blocks::parse` (run_gate.rs:84-87). `parse` strips one `\r` per line and walks the lines (gate_blocks.rs:37-58). Each line is tried in this order:

1. A line starting `outcome: pass | command: ` is a pass row. The command runs up to the last ` | duration: <digits> | summary: `, the summary up to the last ` | log: `, and a trailing ` | retried: …` is dropped (gate_blocks.rs:105-141).
2. Under `--base`, a `skip: <command>` line is a skip row (gate_blocks.rs:48-50).
3. A `command: ` line whose very next line starts with `outcome: ` opens a block (`opens_block`, gate_blocks.rs:76-81). Its keys `outcome`, `exit`, `duration_s`, `log`, `summary` and `failed_ids` are read, the first value of each wins, every other key is ignored, and everything after `tail:` is skipped until `ends_entry` fires (gate_blocks.rs:145-218).
4. **Any other line is dropped without a word** (gate_blocks.rs:55-57).

The text is refused only when it yields no row at all (gate_blocks.rs:59-64). Rows then go through `parse_rows`/`parse_row` (run_gate.rs:734-805), the same checks as `--ndjson`. The full failed-id list comes from `<log>.ids` when that file is under the OS temp dir (gate_blocks.rs:237-255, run_gate.rs:863-870).

**What the agent's text looked like.** The orchestrator hand-copied the agent's text from its background `<task-notification>` into `<scratch>/implement-<id>-<n>-gate.txt`, as gate.md:56 says to do. Three drifts reached the parser:

| Session / round | Shape the agent returned | Parser result |
|---|---|---|
| 4da939bf apply-1 r0 (2026-11-24T13:12) | `outcome: fail` on line 1, then `command: bun run gates --full --keep-going`, then fields | Neither line opens a block, so the whole block is skipped. The trailing pass line made one row, and the call **recorded round 0 as `pass`**. The orchestrator swapped the two lines by hand and re-recorded with `--rerun`. |
| 4ab59a33 C r0 (2026-12-01T07:51) | the same `outcome: fail` / `command:` order, plus `failed_ids:` comma-separated and the tail inside a code fence | The block was skipped the same way and the call **recorded `pass`**. The orchestrator rewrote the file by hand. |
| 6dc30061 B r0 (2026-12-01T05:37) | `outcome: fail \| command: bun run gates --keep-going` on one line, then `exit:` and the other fields | That line is not `PASS_PREFIX`, and no line opens a block, so no row was made and the call was refused: "the text holds no pass line and no `command:` block". The orchestrator fixed it with the Edit tool. Had a pass line been present, the fail would have been dropped silently, as in the rows above. |
| 4ab59a33 C r1 (2026-12-01T08:03) | `command: <cmd>` followed by a full pass line `outcome: pass \| command: <cmd> \| …` | `opens_block` is true, then `CommandOutcome::parse("pass \| command: …")` fails, so the call was refused with "unknown outcome". The orchestrator deleted the extra `command:` line. |

Two more drifts in those returns were harmless to the parser but show the cost of hand-copying:

- The notification XML-escapes the text, so `&&` arrives as `&amp;&amp;`. The orchestrator had to undo that by hand, and a command stored with `&amp;` would not match the gate list's command.
- The agent added a `log for rerun:` key and prose paragraphs inside the flaky block. Both are ignored.

**Root cause in the contract.** verification.md:183-185 gives the block's fields "in this order" starting with `outcome:`. It never lists `command:`. Only the worked example puts `command:` first. The Haiku agent followed the list.

**How `verification` can write the file itself.** It has no Write tool (verification.md:4), but its hard rule allows writing inside `<D>` (verification.md:152). gate.md:42 always passes `run_dir:`, so the orchestrator already knows the path. Copying the reply into a file by Bash heredoc would only move the drift. The robust form is a third helper written in Step 0 beside `extract.sh` and `ids_regex.sh` (verification.md:45-80): `entry.sh N <outcome> [<retried/rerun lines>]`. It appends the entry to `<D>/blocks.txt` and echoes it. It takes:

- the command byte for byte from `<D>/cN.sh`, less the heredoc's trailing newline;
- `EXIT`/`DUR` from `<D>/cN.exit`. Step 1a's `echo "EXIT=$? DUR=$SECONDS"` (verification.md:90) must also write `cN.exit`, as Step 1b already does (verification.md:100-105);
- `SUMMARY`, `FAILED_COUNT`, `FAILED_IDS` and the tail from `extract.sh`.

The helper always prints `command:` first. `not_run:` is appended the same way, with one more argument. The agent's returned text becomes `cat <D>/blocks.txt` plus the `TANGENTIAL:` lines, and the orchestrator passes `--blocks <run_dir>/blocks.txt` without rewriting it. That replaces the instruction at gate.md:56. Under `--base`, the `skip:` lines are still the orchestrator's to add (gate.md:91), because only it knows which failing commands were left out.

One byte-level constraint: `read_blocks_source` uses `fs::read_to_string`, which refuses invalid UTF-8. Raw `tail -n 20` log bytes could hold such bytes. Either keep the tail out of `blocks.txt` (the parser ignores tail text, and `keep_tail` copies the log's tail itself, run_gate.rs:812-821), or sanitise it.

## Findings

- **Library/API or file**: tomlctl/src/plan/gate_blocks.rs:51-57 `parse` / `opens_block` (76-81)
- **Source**: file read; transcripts 4da939bf (2026-11-24T13:12:00 result `"outcome":"pass"` with only the reproduce-status command) and 4ab59a33 (2026-12-01T07:51:24 result `"outcome":"pass"`, gate command absent)
- **Evidence-grade**: high
- **Finding**: A `outcome:` line that opens no entry is skipped without a word, so a malformed fail block disappears and the round records `pass` whenever any other entry parses. needs-plan if it is combined with the agent-written file below.
- **Details**: The `else { index += 1 }` arm at gate_blocks.rs:55-57 drops any line that is not a pass line, a skip or a block opener. Refusing any line starting `outcome: ` that neither matches `PASS_PREFIX` nor follows a `command:` line would have refused all four audit shapes. The refusal at gate_blocks.rs:59-64 fires only when no row at all comes out.
- **Counter**: A test or doc that requires orphan `outcome:` lines to be tolerated would make this deliberate. plan-run.md:141 says only that "any other line between entries" is skipped, and no test in gate_blocks.rs:272-328 covers an orphan `outcome:` line.
- **Impact on plan / report**: Gives the "reject unreadable blocks" half of audit R1 its exact site.

- **Library/API or file**: claude/agents/verification.md:183-185 (Output, block field list)
- **Source**: file read; three transcripts' `<result>` text
- **Evidence-grade**: high
- **Finding**: The block field list starts at `outcome:` and omits `command:`. The Haiku agent followed the list instead of the example in 2 of the 4 failing returns, and invented a pipe-joined header in a third.
- **Details**: verification.md:183 says "fields in this order" and :185 lists `outcome:` first. `command:` is mentioned only at :173 ("`command:` is the command as supplied") and in the example. plan-run.md:139 documents the order the parser needs: `command:` first, then `outcome:` on the very next line.
- **Counter**: The drifts persisting with `command:` listed first in the field list would put the cause in model variance rather than the contract. Any fix should make the bytes mechanical anyway.
- **Impact on plan / report**: Any fix edits this list, or replaces it with the helper's output.

- **Library/API or file**: claude/agents/verification.md:45-80 (Step 0 helpers), :90 (Step 1a), :140 (Step 4); claude/skills/implement-v2-engine/references/gate.md:56-59, :91
- **Source**: file read; 6dc30061 notification shows `&amp;&amp;` for `&&`; run_gate.rs:726-731 reads any path
- **Evidence-grade**: high (mechanism), medium (design, not built)
- **Finding**: Have `verification` emit each entry through a Step-0 `entry.sh` that appends to `<D>/blocks.txt` from `cN.sh`/`cN.exit`/`extract.sh`, and have gate.md pass that file as `--blocks`. needs-plan: verification.md, gate.md (:56, and the base-rerun step at :91 for `skip:` lines), plan-run.md:136 and the agent's other carriers move together.
- **Details**: Step 1a must also write `cN.exit`. The command is taken from `cN.sh` byte for byte, so no XML escaping and no retyping touch it. The transient and narrow-rerun paths pass `retried: transient` / `rerun: … → exit n; …` as arguments. The file must stay valid UTF-8 for `fs::read_to_string`. The agent's returned text keeps today's format, so v1 carriers (`/implement`, the apply flows, review baselines) that read the text are unaffected.
- **Counter**: If the harness's one-shot (non-background) Agent result is also escaped or truncated, or if Haiku still hand-writes `blocks.txt` instead of calling the helper, the drift moves rather than goes. That needs a dry dispatch to settle. It was not run here (read-only).
- **Impact on plan / report**: This is the "have verification write the blocks file itself" half of R1.

Coverage: read in full gate_blocks.rs, verification.md; read run_gate.rs:55-131 and 700-870, gate.md (blocks-related lines), plan-run.md:85-143, audit doc R1; extracted every `plan run gate` call, gate-file Write/Edit and verification `<result>` from the three rdk transcripts (main chain only). Ruled out: comma-joined `failed_ids` (harmless while `<log>.ids` exists under temp, gate_blocks.rs:246-255), fenced tail and `log for rerun:` key (ignored). Out of lens, one line: all three sessions dispatched the gate agent in the background although gate.md:19 says one-shot, and that is where the `&amp;` escaping came from; `failed_ids` included gate-script stage names such as `test:ui`, which are not test ids.

```toml sources
read_at = "c09a0935436e42e0ed84c676ba90ab4d31d8b027"
dirty = []

[[source]]
path = "tomlctl/src/plan/gate_blocks.rs"
line = 32
claim = "parse: pass line, skip line, block opener, else line silently skipped; refuses only when no row"

[[source]]
path = "tomlctl/src/plan/gate_blocks.rs"
line = 76
claim = "opens_block requires a command: line directly followed by an outcome: line"

[[source]]
path = "tomlctl/src/plan/gate_blocks.rs"
line = 145
claim = "block_row reads outcome/exit/duration_s/log/summary/failed_ids, ignores other keys, skips tail"

[[source]]
path = "tomlctl/src/plan/run_gate.rs"
line = 726
claim = "read_blocks_source reads the file with fs::read_to_string (UTF-8 required) or stdin"

[[source]]
path = "tomlctl/src/plan/run_gate.rs"
line = 863
claim = "read_temp_log reads <log>.ids and logs only under the OS temp dir"

[[source]]
path = "claude/agents/verification.md"
line = 183
claim = "block field list starts at outcome: and omits command:"

[[source]]
path = "claude/agents/verification.md"
line = 4
claim = "tools are Bash, Read, Grep; no Write"

[[source]]
path = "claude/agents/verification.md"
line = 152
claim = "agent may write only inside <D>"

[[source]]
path = "claude/agents/verification.md"
line = 90
claim = "Step 1a echoes EXIT/DUR to stdout and writes no cN.exit"

[[source]]
path = "claude/skills/implement-v2-engine/references/gate.md"
line = 56
claim = "orchestrator writes the agent's returned text to a file and passes it as --blocks"

[[source]]
path = "claude/skills/implement-v2-engine/references/gate.md"
line = 42
claim = "run_dir is always passed on gate dispatches"

[[source]]
path = "claude/skills/tomlctl/references/plan-run.md"
line = 139
claim = "documented block shape: command: line directly followed by outcome: line"

[[source]]
path = "docs/ideas/v2-usage-audit-2026-12.md"
line = 29
claim = "audit R1: failed gate recorded as pass; two hard parse errors; proposal that verification writes the file"
```
