Status: done — the verification agent now builds <D>/blocks.txt through a Step-0 entry.sh helper and replies with that file's text

```toml run-note
files_touched = ["claude/agents/verification.md"]

[[deviations]]
what = "The not_run: line and the refused-mutation block are appended with a quoted heredoc (cat >> blocks.txt <<'NOT_RUN_EOF' / REFUSED_EOF), not a printf."
why = "A supplied command can hold a single quote, which would break a printf argument the agent writes by hand; a quoted heredoc takes the command byte for byte, the same way Step 1 writes cN.sh."
means = "detail: appended with a printf the body spells out"

[[deviations]]
what = "A transient retry is recorded with --log <D>/cNt.log, from which entry.sh also reads cNt.exit beside it, rather than separate exit-file flags; --rerun is a bare flag that reads cNr.sh, cNr.exit and cNr.log itself."
why = "Fewer values for the Haiku agent to copy: the retry's exit, duration, summary, ids and tail all follow from one path, and the rerun line is built from the rerun's own files rather than composed in the reply."
means = "detail: flags override for a transient retry (the retry's exit file and log); [retried/rerun lines]"

[[deviations]]
what = "The summary field is passed through the same iconv/tr cleaner as the tail."
why = "It is taken from log lines too, so an invalid byte there would also make blocks.txt invalid UTF-8; for valid UTF-8 the cleaner is the identity."
means = "detail: the tail field passed through iconv -c"

[[checks]]
command = "grep -q 'entry.sh' claude/agents/verification.md && grep -q 'blocks.txt' claude/agents/verification.md"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"

[[checks]]
command = "Step 0 extracted from verification.md and run in a temp dir; entry.sh on fail, pass, flaky+rerun, timeout, retried-pass and invalid-UTF-8-tail fixtures"
result = "pass"
```

## What changed

`claude/agents/verification.md`:

- **Step 0** writes a third helper, `entry.sh`, and truncates `<D>/blocks.txt`. `entry.sh N <outcome> [--exit <code|none>] [--duration <s>] [--log <path>] [--retried] [--rerun]` appends one entry: the command byte for byte from `cN.sh` (via `$(cat ...)`, so only the heredoc's trailing newline is dropped), exit and duration from the `.exit` file beside the log, summary, failed count/ids and tail from `extract.sh`, `(+<n> more)` past 20 ids, `failed_ids:` omitted at 0, `tail:` for fail and timeout only, passed through `iconv -c -f UTF-8 -t UTF-8` or, without iconv, `tr -cd '\11\12\15\40-\176'`. A pass is the one-line pass shape; every other outcome is a block opening `command:` then `outcome:`. Entries are separated by one blank line.
- **Step 1a** now writes `cN.exit` too (`echo "EXIT=$? DUR=$SECONDS" >'<D>/cN.exit'; cat '<D>/cN.exit'`), so both launch paths leave the same record.
- **Step 4** records each entry by `entry.sh` with the flags matching what Steps 1-3 did; TANGENTIAL lines are held for the reply only.
- **Step 5** appends `not_run:` by quoted heredoc; **Step 6** replies with `cat '<D>/blocks.txt'` then the TANGENTIAL lines.
- The refused-mutation block is appended to `blocks.txt` by quoted heredoc.
- **Output**: the field list opens with `command:`; the example moves the TANGENTIAL line after the entries, matching the new reply.

## Fixture run

Step 0 was extracted from the edited file by awk and run with `D` set to a fresh `mktemp -d`. `c1.sh` = `false`, `c1.exit` = `EXIT=1 DUR=0`; `c2.sh` = `echo "ok 3 pass"`, passing. `bash entry.sh 1 fail; bash entry.sh 2 pass` (run from inside the temp dir, hence `./` log paths; the agent calls it by its full `<D>` path, which a second run confirmed gives absolute paths):

```
command: false
outcome: fail
exit: 1
duration_s: 0
log: ./c1.log
summary: none
tail:

outcome: pass | command: echo "ok 3 pass" | duration: 0 | summary: none | log: ./c2.log
```

The block opens `command:` then `outcome:`, and the pass line matches the parser's `outcome: pass | command: <c> | duration: <n> | summary: <s> | log: <p>` shape (plan-run.md, Reading the verification agent's text). Further fixtures checked: a flaky block with `--rerun` (`rerun: cargo test -- --exact foo::bar → exit 0; libtest x1: 1 passed; 0 failed`), a command holding quotes and a pipe kept whole, a timeout with `--exit none --duration 170`, a retried pass ending ` | retried: transient` with the `c5t.log` path, and a fail tail holding a `\xff` byte, which iconv dropped; `iconv -f UTF-8 -t UTF-8 blocks.txt` accepted the result. `tomlctl plan run gate --blocks` was not run on the output, since it writes the plan store.

The dispatch tests pass (56). `verification.md` carries no block from `scripts/shared-blocks.toml`.
