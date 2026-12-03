Status: done — plan review re-checks at most once, and a delta left after it is waived by one "Approve, waive the delta" pick

```toml run-note
files_touched = ["claude/skills/plan-v2-engine/references/approve.md", "claude/skills/review-v2-engine/references/plan-flow.md"]

[[deviations]]
what = "The waiver option's label is 'Approve, waive the delta' (the accept check's 'Approve, waive' prefix plus the object), and it is passed verbatim to --waive-review-delta unless the user's note on the pick overrides it"
why = "A label is 1 to 5 words and is the stored reason, so it has to read as a reason on its own; the user-tier and question-tier picks use 'Veto the edit' and 'Keep as is' for the same reason"
means = ""

[[deviations]]
what = "The one-re-check test reads 'spent' as: a finished plan-family run listed after the newest run with rechecks null names a run in rechecks"
why = "The detail's 'since the review's first run' needs a concrete reading of the run list; the newest run with rechecks null is the review's first run, so an earlier review (an amend) does not spend this review's re-check"
means = ""

[[deviations]]
what = "plan-flow.md section 1's capability probe now also requires review_apply_digest_refresh and review_converted_from"
why = "The edited prose relies on a verified apply not counting as delta and on converted_from, both of which a stale binary lacks; the installed binary carries both"
means = ""

[[deviations]]
what = "approve.md step 8 renamed from Warn to Report, and the v1-carrier block prints there only when this invocation did not print it at step 3"
why = "v2-dialogue prints a warning block once per invocation; no link or test names the old step heading"
means = ""

[[checks]]
command = "! grep -q 'Repeat until .review_delta. is empty' claude/skills/plan-v2-engine/references/approve.md"
result = "pass"

[[checks]]
command = "grep -q 'Approve, waive' claude/skills/plan-v2-engine/references/approve.md"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"
```

## What changed

`claude/skills/plan-v2-engine/references/approve.md`
- Review delta: says a record a verified `review apply` wrote is not delta; states one re-check in total, with how to tell it is spent from `tomlctl review run list --slug <slug> --finished --where family=plan --lines`. The open "Repeat until review_delta is empty" loop is gone; Approve opens its delta re-check only while unspent, and otherwise goes to the gate, where the only ways forward are "Approve, waive the delta" and "Not yet". Under `--amend` the re-check is offered only while unspent.
- Step 3: the gate screen is now in the v2-dialogue report shape (opener, Built, Needs you, Decided for you, Next, For the record), mapping each gate array onto a part. The v1-carrier block is printed once per invocation. The question is a table of option sets per gate case, with a safe "Not yet", and change requests come through Other.
- Step 4: reads `tomlctl json get .claude/settings.json tomlctl.flowStoresTracked` before the ignored-path check and skips the check when it is `true`. When the key is false or absent it checks as before and asks nothing. I confirmed that a missing key exits 1 with `path not found`.
- Step 5: the waiver reason is the picked label, or the user's note on the pick when one was written. The refusal table row matches.
- Step 8 is now Report, a close in the report shape.

`claude/skills/review-v2-engine/references/plan-flow.md`
- Section 1: the capability probe requires `review_apply_digest_refresh` and `review_converted_from`.
- Section 5: the return shape names `escalations` (`{from, text}`, from the wrapper's own surveyor, baselines agent and lead phases, cut at 300 characters, always present). The "does not return the escalations" text is gone. Wave cell escalations still go through the lead's settle and the payload files.
- Section 7: verified applies are described as not delta.
  - The user tier is now "Accept the edit (Recommended)" / "Veto the edit" / "Not now", with a current-against-proposed preview. Veto stages its label or the note as its reason.
  - The question tier is "Keep as is" / "Propose an edit" / "Not now", plus "or pick Other and tell me what to change". The revision now comes through Other, Keep stages its label as its reason, and Propose an edit leads to the convert.
  - The flow-mode convert text names the summary default and the caps from `review schema finding`, checked while the payload is composed, and says that `converted_from` makes the verifier judge the fix rather than the intent.
  - Advisory dispositions are asked as pickers, and the grammar is now the internal mapping.
- Section 10: one re-check in total. From approval it runs only when this section ran none. A hand fix of a re-check finding opens no second re-check and is waived at approval instead.
- Section 11: once the re-check is spent, a remaining delta goes to the "Approve, waive the delta" pick. The close summary is in the report shape. The scattered "close summary" phrases in sections 5, 6 and 7 no longer use internal labels.

Approve's step 1 still re-checks automatically when the re-check is unspent. That only happens when section 10 ran none, so the review as a whole re-checks once.
