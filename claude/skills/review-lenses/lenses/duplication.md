+++
id = "duplication"
status = "stable"
families = ["code"]
mode = "judgement"
produces = ["defect", "cleanup", "advisory"]
owns = ["duplicated-logic", "duplicated-facts"]
activation = "candidate"
apply_when = { flow_at = "standard" }
slice = "whole-scope"
+++

# Duplication

## Question

Does the change write down a fact or a piece of logic that already has an owner, so that the next edit to it has to find every copy?

## Owns

`duplicated-logic` — the same logic written more than once where one helper would serve, past the rule of three: a third copy, a second copy of logic with a known reason to change, a second copy written by the flow under review, or any new copy of a concern the project's owner record names.

`duplicated-facts` — one fact with more than one owner: a constant, a list, a path, a status vocabulary, a rule or a format written out in several places that must agree.

## Probes — code

- For each constant, list, path, enum-like set or format string the change adds, search the whole tree for the same value. Is there already an owner it should reference?
- Does the change copy a block from elsewhere and edit it slightly? Name every copy, and say what the copies share and what genuinely differs.
- Count the sites before recommending an extraction. Two copies are reported only when they encode one fact that must change together; three or more copies of the same logic qualify on their own. The two probes below lower that bar for the flow's own copies and for a recorded owner.
- **Count the flow's copies together.** On a run bound to a flow, your assignment carries `flow_base`, the commit the flow's work began from. Every copy made since then counts together toward the rule of three, wherever in the tree it sits and whether or not an earlier run reviewed it. So when one task of the flow wrote the logic and a sibling task wrote it again, the second copy is a finding: do not pass it as a first, or wait for a third. `git diff <flow_base>` shows what the flow has added, uncommitted edits included. Anchor the finding on a copy inside your slice and list the others in `instances` on a cleanup, or name them in `fix` and list their files in `fix_files` on a defect. When the assignment has no `flow_base`, count as the probe above says.
- **Check the owner record.** The project records which module owns a concern. Read the entries bearing on your slice, one `--touching` per path, a glob given as the folder it starts from:

  ```bash
  tomlctl owners list --touching <path> --template '{concern}: {owner} {symbol} (stale: {stale})'
  ```

  A copy in a file no entry names touches nothing, so run it once more without `--touching` and hold what the change adds against every concern listed. Report a new copy of a recorded concern at once, with no rule of three; its fix is to use the recorded owner.
- **Count copies already there on a copies-only run.** When your cell's `question` opens `Copies-only run` (`/review --copies`), nothing has changed: read "the change" in this lens as everything in your slice, and count a copy whoever wrote it and whenever. Two copies are enough, in place of the rule of three, when one of these holds:
  - they already differ, in what they do or in what a user reads;
  - a rule or a query is written twice in shipped code;
  - shipped code passes over a helper it could have called, as it is or after a small improvement.

  Report no other copy, and none in tests that agree with each other. Search the whole tree for the other copies, anchor the finding inside your slice, and list the rest in `instances` on a cleanup, or name them in `fix` and list their files in `fix_files` on a defect. The home follows the `owner` probe below.
- Do two similar-looking functions encode the same fact, or different facts that happen to look alike today? Only the first is duplication.
- Does a test fixture, a doc or a script restate a value the code owns, so that it will silently drift? Report the code-side owner and every restatement.
- Does a mirror across layers (a wire type, a schema, a decoder) duplicate a fact the build could derive from one source?
- An extraction that needs only edits (a shared helper, a constant referenced from one place) is cleanup with every site in `instances`. Copies that already disagree, so one of them is wrong for a nameable input, are a defect.
- When the fix settles one home for the logic or the fact, set `owner` to that home's path and `owner_concern` to a short noun phrase for what it owns, such as `ISO date parsing`. The home is the recorded owner, or else where the copies' common caller or the data they work on lives, never code known to be on its way out; which version is kept does not settle it. For a concern the owner record already names, repeat its `concern` and `owner` as recorded, so the two merge into one entry.

## Does not flag

- Confirmations: a value that is already referenced from its owner is a coverage note, never a finding.
- A comment claiming two copies are kept in sync, taken on trust without comparing them.
- Duplication a comment, ADR or CLAUDE.md line explains, such as a deliberate copy for crate or package independence or a byte-identical block a gate enforces. A finding against it is advisory with `angle = challenge`, naming the decision.
- Two copies of logic that encode different facts, similar text that is not shared knowledge, and an abstraction proposed before the rule of three, unless the flow wrote both copies or the owner record names the concern.
- Single-use helpers that aid clarity, and repeated test setup a test reads better with inline.
- Copies outside the scope that the change did not add to. A copy the flow made since `flow_base` is no such copy: it counts with the ones inside the scope. On a copies-only run this line does not apply.
- An extraction whose gain is negligible against the coupling it introduces between modules that change for different reasons.
- Naming and pattern divergence belong to `idioms`; duplicated prose guidance to `doc-consolidation`; layer placement of the extracted helper to `architecture`.

## Edit forms

- `change` — replace each copy with a call to one helper, placed in the home the `owner` probe names, every copy in `instances`. The helper is the better version, wherever it started, improved where a copy does more.
- `change` — replace each restated value with a reference to the constant or list that owns it.
- `add` — introduce the shared constant or helper in `target_file` when no owner exists yet, together with the `change` rows that point the copies at it.
- `remove` — delete a copy once its callers use the owner.

## Advisory angles

- `direction` — a fact is restated across layers or languages where a generated or derived source would end the drift; state the generation step and its cost.
- `challenge` — a documented decision to keep copies apart now costs more than it saves; name the decision in `challenges`.
- `risk` — two copies agree today but sit in modules that change for different reasons, so a named next change will update one and miss the other.

## Severity calibration

- `critical` — copies that already disagree in a way that loses or corrupts data, such as two writers using different formats for one file.
- `major` — copies that already disagree, so one path gives the wrong result for a nameable input.
- `minor` — copies that agree today but must change together, with a named reason they will need to.
