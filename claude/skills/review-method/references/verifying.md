# Worked examples: verdicts

Illustrative verdicts, one per outcome plus a severity reassessment, a struck identity and the checker's rows. Paths are invented. In an NDJSON batch each verdict is one line of `payloads/<batch>.ndjson`; a single verdict takes the same values as flags, with the rationale staged as a file and passed with `--rationale-file`.

Every verdict carries a `citation` — a `file:line`, a `path#id`, or the command and its decisive output — and a `rationale` that aims for 450 characters and is refused over 600.

## confirmed — verifier, reproduced

The verifier started from the `counter`, found no caller that pads, and reproduced the trigger with the narrowest test.

```json
{"finding": "F7", "verdict": "confirmed", "by": "verifier", "citation": "cargo test --test merge apply_64_rows: assertion failed, left 32 right 64", "rationale": "Counter checked first: the three callers (sync.rs:40, import.rs:88, cli.rs:212) pass batches unpadded. Built a 64-row batch with CHUNK = 32 in a scratch test; 32 rows landed and the call returned Ok, as the failure_scenario says."}
```

## plausible — verifier, decisive check out of reach

The claim holds as far as reading takes it, but only a whole-suite run or a production-size input would decide it. Say what would decide it.

```json
{"finding": "F9", "verdict": "plausible", "by": "verifier", "citation": "src/index/lookup.rs:58", "rationale": "find_all walks the Vec per call (lookup.rs:58) and sweep calls it per row (sweep.rs:120), so the cost is quadratic as claimed. The 9.2 s figure needs the 20k bench, which is a full build; not run. A bench run of sweep_20k would decide the magnitude."}
```

## refuted — verifier, documented intent

Behaviour pinned as deliberate is not a defect. The rationale says where the intent is written and that the point, if it still matters, is an advisory challenge.

```json
{"finding": "F11", "verdict": "refuted", "by": "verifier", "citation": "tests/report.rs:204", "rationale": "The test report_skips_empty_sections asserts empty sections are omitted, and the comment at render.rs:66 says why (the v1 reader rejects empty tables). Not a defect; if the omission still matters it is an advisory challenge to that comment."}
```

## confirmed with a reassessed severity

Pass `--severity` (or `severity` in the batch row) only when it changes. Here the finder said `minor`; the trigger turns out to be the default configuration.

```json
{"finding": "F14", "verdict": "confirmed", "by": "verifier", "severity": "major", "citation": "src/config.rs:31", "rationale": "Reproduced. The finder graded the trigger narrow, but config.rs:31 makes retries = 0 the default, so every fresh install hits the unguarded division at retry.rs:52. Major: a real defect with a common trigger."}
```

## refuted — weighing a `ruled_out` entry

The projection shows the finding with `ruled_out: [{cell, reason}]`: another cell judged the site deliberate. The reason is a claim to check; the verdict rests on the verifier's own citation.

```json
{"finding": "F12", "verdict": "refuted", "by": "verifier", "citation": "src/store/io.rs:44", "rationale": "ruled_out says the 0 s lock poll is floored. Checked: io.rs:44 clamps the poll to 1 s before use, so the claimed busy loop cannot occur. The ruling cell's reason holds on my own read; refuted."}
```

Had io.rs:44 not clamped, the same entry would not have protected the finding: confirm it and say the reason did not survive the check.

## confirmed and unblocked — a blocked claim answered

The finding carries `blocked_on`, and the projection shows its `blocked_missing` and the detail its value requires. Refute-first covers the classification too: try to write the fix the block says cannot be written. When you can, record a `confirmed` or `plausible` verdict with `unblocks` and a `fix_sketch` (≤800) saying how to fix it; tomlctl clears the block, keeps the sketch for the implementer and sets `unblocked_by = "verifier"`. You still edit no file. When you cannot, leave the block standing and say in the rationale what you tried.

```json
{"finding": "F18", "verdict": "confirmed", "by": "verifier", "citation": "src/cli/args.rs:40", "rationale": "Blocked on a decision between renaming --out and adding --to as an alias. The rename alone breaks the two scripts that pass --out (scripts/export.sh:12, scripts/nightly.sh:30); the alias keeps them and gives the new name. One option is dominated, so this is not a decision.", "unblocks": true, "fix_sketch": "Add `--to` to ExportArgs with `alias = \"out\"` on the same field, and update the help text to name --to."}
```

As a single verdict, stage the sketch with the Write tool and add `--unblocks --fix-sketch-file <run-dir>/payloads/<finding>.sketch.md`. A refuted finding has no block left to answer, and only `by = "verifier"` may unblock: a panel seat or a checker that thinks the block is answerable says so in its rationale.

## struck identity

The finding's `same_as` names a prior row describing a different fault. Striking is a single-verdict flag, not a batch field:

```bash
tomlctl review verdict <finding> --verdict confirmed --by verifier --citation <path:line> --rationale-file <run-dir>/payloads/<finding>.rationale.md --strike-same-as --slug <slug>
```

Rationale: "same_as names F7, the chunk-bound off-by-one at merge.rs:142. This finding is the remainder pass missing after the bound changed, at merge.rs:150, which F7's fix did not touch. Different fault; struck."

## panel seat

At `deep` a critical defect gets three seats. Each seat verifies independently and records its own `seat`.

```json
{"finding": "F2", "verdict": "refuted", "by": "panel", "seat": 2, "citation": "src/auth/token.rs:97", "rationale": "The claimed bypass needs an unsigned token to reach verify(); token.rs:97 rejects alg = none before verify() is called, and the test token_rejects_none pins it."}
```

## test removal — verifier

For a cleanup row that removes a test, name the regression the test alone guards, or cite what else guards it.

```json
{"finding": "F20", "verdict": "confirmed", "by": "verifier", "citation": "tests/parse.rs:310", "rationale": "The test asserts the same CRLF case as parse_crlf_header at tests/parse.rs:310, through the same parse_header path. Removing it leaves that path guarded; no other behaviour is pinned only by it."}
```

## reproduce check — verifier

After an apply milestone's tasks finish, and before its gate, a verifier is asked whether each finding a task fixed still reproduces in the working tree as it stands, uncommitted edits included. The method differs from a refutation:

- **Read** the findings with `tomlctl review show <ids> --for implementer`, the one cross-role read a verifier makes, so the applied `fix` is in view.
- **Judge** each finding on its own against the current code: re-read the anchor and the task's files, trace the trigger through what changed, or run the narrowest command that exercises it. No whole-crate build or full suite.
- **Decide** `gone` (cite why the failure no longer occurs), `reproduces` (cite where the trigger still reaches it) or `unsettled` (cite the last thing checked and what would decide it). No severity, no rationale, no `review verdict`, and no edit to any file outside the run directory.
- **Record** the unit's rows in one `tomlctl review reproduce --ndjson <run-dir>/payloads/reproduce-<task>.ndjson --slug <slug>` call (or `--scope`). A row carries exactly `finding`, `flow`, `milestone`, `round`, `task`, `verdict`, `by` and `citation`; any other key refuses the row. It never changes the finding's status.

```json
{"finding": "F3", "flow": "auth-apply", "milestone": "B", "round": 1, "task": "fix-the-retry-bound", "verdict": "gone", "by": "verifier", "citation": "src/retry.rs:40"}
{"finding": "F5", "flow": "auth-apply", "milestone": "B", "round": 1, "task": "fix-the-retry-bound", "verdict": "reproduces", "by": "verifier", "citation": "cargo test --test retry zero_retries: panicked at src/retry.rs:52, attempt to divide by zero"}
{"finding": "F6", "flow": "auth-apply", "milestone": "B", "round": 1, "task": "fix-the-retry-bound", "verdict": "unsettled", "by": "verifier", "citation": "src/retry.rs:71: the backoff cap now reads config, but only the soak bench shows whether the stall is gone"}
```

The return is `{"task": "fix-the-retry-bound", "reproductions": [{"finding": "F3", "verdict": "gone"}, {"finding": "F5", "verdict": "reproduces"}, {"finding": "F6", "verdict": "unsettled"}]}`.

## checker — confirmed

Every applicable predicate held, each with a citation from the checker's own Grep or Read. The rationale names the predicates and the search strings.

```json
{"finding": "F31", "verdict": "confirmed", "by": "checker", "citation": "src/cli/args.rs:77", "rationale": "Target exists: src/cli/args.rs. Old text present at args.rs:77. Edit names only args.rs. Search `--ledger` across the repo: no other help text names it."}
```

## checker — unsettled

Grep could not decide it, so the checker records `unsettled` with the line it checked last; tomlctl re-routes the row to the verifier.

```json
{"finding": "F33", "verdict": "unsettled", "by": "checker", "citation": "src/report/table.rs:3", "rationale": "Old text present at table.rs:3. Claimed unused: search `fmt::Write` finds only the import, but table.rs uses `write!(` at line 41, which needs the trait in scope. Whether the import is dead turns on that, which grep cannot settle."}
```

## checker — refuted

Allowed only on a row a sweeper cell wrote, or on a `cleanup` row whose lens the catalogue marks mechanical, when a predicate is false and a grep shows it.

```json
{"finding": "F35", "verdict": "refuted", "by": "checker", "citation": "src/report/footer.rs:12", "rationale": "Claimed dead: `render_total`. Search `render_total` finds a call at footer.rs:12 outside the row's listed sites, so the symbol is referenced."}
```
