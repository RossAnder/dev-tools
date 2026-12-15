Verdict: The change is feasible with every stored id kept, but the new format must be gated by the layout stamp (`tomlctl/src/layout.rs:36`), since no code checks the backlog's `schema_version` (`tomlctl/src/backlog/add.rs:335`), and bumping that stamp locks every repository out of all its flow stores until `xtask migrate` learns a version 1 to 2 step; an editable summary also breaks minting as written (`tomlctl/src/backlog/add.rs:286`).

```toml sources
read_at = "b9b4ef9fde8f5deb500336fa1b63a0d0d4df05ee"
dirty = []

[[source]]
path = "tomlctl/src/backlog/schema.rs"
line = 94
claim = "the kind vocabulary, the field constants, the compacted shape and the validators"

[[source]]
path = "tomlctl/src/backlog/ids.rs"
line = 87
claim = "a new id is ranked against stored dedup_ids, not stored ids"

[[source]]
path = "tomlctl/src/backlog/add.rs"
line = 286
claim = "the mint derives the id from dedup_id, then validate_ids_unique refuses a clash; schema_version is only ever defaulted to 1"

[[source]]
path = "tomlctl/src/backlog/edit.rs"
line = 111
claim = "summary, kind and area are refused as editable because they feed the id"

[[source]]
path = "tomlctl/src/backlog/check.rs"
line = 111
claim = "check hashes the coerced kind, area and summary, and reports context per candidate"

[[source]]
path = "tomlctl/src/backlog/evidence.rs"
line = 174
claim = "the evidence audit reads filenames out of context"

[[source]]
path = "tomlctl/src/backlog/query.rs"
line = 39
claim = "the default grep fields include context"

[[source]]
path = "tomlctl/src/backlog/cluster.rs"
line = 78
claim = "cluster coerces an unknown kind to other"

[[source]]
path = "tomlctl/src/plan/open.rs"
line = 198
claim = "plan open --from copies summary, context and evidence into the brief"

[[source]]
path = "tomlctl/src/plan/run_note.rs"
line = 271
claim = "a run note's tangential entry requires kind, area, summary and why, the kind kept as written"

[[source]]
path = "tomlctl/src/inputs.rs"
line = 671
claim = "capture_kind is checked against the backlog kinds"

[[source]]
path = "tomlctl/src/capabilities.rs"
line = 110
claim = "a second copy of the kind list, published for add, check and list"

[[source]]
path = "tomlctl/src/cli/types/mod.rs"
line = 141
claim = "the advertised feature names for the backlog verbs"

[[source]]
path = "tomlctl/src/layout.rs"
line = 36
claim = "the layout version, its exact-match check and the refusal text"

[[source]]
path = "tomlctl/src/migrate_support.rs"
line = 72
claim = "the migration's store writers cover tasks and review stores; there is none for the backlog"

[[source]]
path = "xtask/src/migrate/classify.rs"
line = 141
claim = "a stamp of any version but the current one is a blocker"

[[source]]
path = "xtask/src/migrate/apply.rs"
line = 284
claim = "the backlog is backed up and its sidecar verified, never rewritten"

[[source]]
path = "tomlctl/tests/layout_stamp.rs"
line = 119
claim = "pins a stamp reading version = 2 as refused"

[[source]]
path = "glimpse/src/actions.rs"
line = 499
claim = "a third copy of the kind list, for the capture form"

[[source]]
path = "glimpse/src/ledger.rs"
line = 244
claim = "the row's description is context"

[[source]]
path = "glimpse/src/view/details.rs"
line = 567
claim = "the fields drawn by name; any other stored key falls through to a generic line"

[[source]]
path = "glimpse/src/surface.rs"
line = 1383
claim = "glimpse's row filter searches the description, kind and id"

[[source]]
path = "claude/commands/backlog.md"
line = 47
claim = "input item ids must match B- plus hex"

[[source]]
path = "claude/skills/backlog-clear/SKILL.md"
line = 85
claim = "untiered eligibility is decided by kind"

[[source]]
path = "claude/skills/backlog-capture/SKILL.md"
line = 70
claim = "owns the kind vocabulary, the TANGENTIAL line and the context rule"
```

## Answer

1. **Ids: keep every stored one.** Nothing recomputes an id after mint, and every link uses the stored string. Re-keying would break 682 distinct ids cited in tracked files and 186 in commit messages across the 7 stores.
2. **Edit breaks mint.** After an edit recomputes `dedup_id`, adding the old wording derives the edited row's id and is refused. Rank new ids against stored ids, and keep them `B-` plus hex.
3. **Drop `kind` from the fingerprint.** Any new vocabulary makes stored digests stale. Hashing only area and summary gives 0 collisions over all 2,767 rows; the migration recomputes every `dedup_id`.
4. **Splitting `kind`** changes three hard-coded lists, `capture_kind`, the tangential entry, two skills that choose by kind, and glimpse's column, group, sort and form. 339 rows have kinds with no counterpart in the new four.
5. **Splitting `context`** silently empties `check` candidates, the default grep, the evidence audit, the compacted row, `plan open --from` and glimpse's description. None of them errors.
6. **Gate on the layout stamp.** A current binary reads and writes a `schema_version = 2` backlog without complaint. The stamp covers every store path, so a bump also stops plans, tasks and reviews until migration.
7. **`xtask migrate` needs a new path.** It blocks on a version 1 stamp and has no backlog rewrite. Migrate this repository in the milestone that installs the new binary, or this flow's own stores are refused.
8. **No Workflow script** names the backlog. Agents, skills and the carrier do.

## Findings

- **Library/API or file**: `tomlctl/src/backlog/add.rs:286` (`add_item`), `tomlctl/src/backlog/ids.rs:87` (`derive_id`)
- **Source**: scratch store with installed tomlctl 0.31.0: add a row, change its `summary` and `dedup_id` in place, add the original text again. Output: `backlog id "B-…" appears more than once`.
- **Evidence-grade**: high
- **Finding**: Once `summary` or `area` is editable, capturing the pre-edit wording is refused with a duplicate-id error, because the mint never looks at which ids are taken.
- **Details**: `derive_id` widens only when another stored `dedup_id` shares the prefix and sorts lower. An edited row keeps its id but loses that digest, so the old text derives the same 8 hex digits and `validate_ids_unique` (`schema.rs:566`) rejects the write. Widening whenever a stored id is taken fixes it and keeps ids derived at mint, so two worktrees capturing the same thing still agree. A random id would lose that: they would leave two rows with one `dedup_id`, which no validator reports. Lift the edit refusal at `edit.rs:111` and its test `identity_fields_point_at_a_successor`.
- **Counter**: If an edit kept the old digest, for example in a list of earlier digests that `add` also searches, the old wording would bump the row and never reach the mint.
- **Impact on plan / report**: one task owns `ids.rs`, `add.rs` and `edit.rs` together. Whether an edit remembers earlier digests is a choice for the repeat-matching work.

- **Library/API or file**: `tomlctl/src/backlog/ids.rs:30` (`BACKLOG_FINGERPRINT_FIELDS`)
- **Source**: read-only script over the 7 stores that recomputed each digest with the crate's normaliser rules.
- **Evidence-grade**: high
- **Finding**: Remove `kind` from the fingerprint and recompute every stored `dedup_id` in the migration.
- **Details**: All 2,767 stored digests match their current fields, so recomputation is safe. `area | summary` alone gives 0 collisions; summary alone puts 4 rows in one repository into collisions. Left unmigrated, a row whose kind is renamed stops matching exactly: `check` falls back to `likely-duplicate` and `add` mints a second row. The pinned digests in `ids.rs:134` and the rule "same `--kind` on check and add" (`backlog-capture` SKILL.md:56, `references/backlog.md`) change with it.
- **Counter**: The script reimplements `normalise`; its 0 mismatches against stored digests are what show it agrees with the crate.
- **Impact on plan / report**: `kind` becomes freely editable, and the most common way to defeat the gate goes away.

- **Library/API or file**: `tomlctl/src/layout.rs:36` (`LAYOUT_VERSION`), `tomlctl/src/backlog/add.rs:335` (`stamp_root`)
- **Source**: same scratch store, set to `schema_version = 2` with `kind = "defect"`, a `needs` field, a `problem` field and no `context`; then stamp set to `version = 2`.
- **Evidence-grade**: high
- **Finding**: needs-plan: the backlog's `schema_version` protects nothing, so the format change needs the layout bump, the migration and the installs sequenced together.
- **Details**: The 0.31.0 binary listed, triaged and added to the version 2 store without an error, clustered `defect` as `other`, and found nothing when grepping the `problem` text. With stamp 2 it refused, but the message says there is no stamp, which is wrong for a version mismatch (`UNMIGRATED_MESSAGE`). The stamp check sits in `io.rs` under every store read and write and in the library entry points glimpse uses. A backlog-only version check is the alternative: it would have to cover `read_store`, `ledgers::read` and each mutating verb, would not block plans, but could not stop binaries already installed.
- **Counter**: If every machine is reinstalled before any store is migrated, the old-binary risk disappears and a backlog-only check would do.
- **Impact on plan / report**: decision for the user: layout bump (complete, blocks all flow work per repository until migrated) or backlog-only check (narrow, blind to old binaries). The brief's non-goal of keeping the old format readable fits the bump.

- **Library/API or file**: `xtask/src/migrate/classify.rs:141` (`classify`), `xtask/src/migrate/apply.rs:79` (`migrate`)
- **Source**: both files read; stamps read in all 8 listed repositories.
- **Evidence-grade**: high
- **Finding**: needs-plan: after a bump, `cargo xtask migrate` reports all 8 repositories as blocked and has no code that rewrites a backlog.
- **Details**: Every repository is stamped version 1, and any integer other than the current version becomes `Blocker::Stamp`. `migrate_support` writes only tasks and review stores; the backlog is copied to the backup and its sidecar checked. Needed: a version 1 to 2 step, a backlog writer and verifier in `migrate_support`, the old kinds kept in the `migrate` module where old names live, and a report of rows it could not classify. The tool also runs only from this checkout, while the brief has a triage in another repository trigger the migration, so the skill must run it from here, as `backlog-capture` already does for harness items, or tomlctl needs its own verb.
- **Counter**: A `tomlctl backlog migrate` verb writing the stamp itself would remove the xtask dependency, at the cost of old names living in tomlctl.
- **Impact on plan / report**: the route is a design decision. Four stores are tracked in git and three are local only, so for three the backup is the only way back.

- **Library/API or file**: `tomlctl/src/backlog/schema.rs:94` (`KINDS`)
- **Source**: `rg` over `tomlctl`, `glimpse`, `xtask`, `claude`; counts from the 7 stores.
- **Evidence-grade**: high
- **Finding**: Splitting `kind` touches every site below; a missed one mostly degrades to `other` instead of failing.
- **Details**: Stored kinds: debt 1,317, question 460, bug 395, direction 256, annoyance 201, flaky-test 103, other 35. Debt, question and direction keep their names and bug maps to defect by name; annoyance, flaky-test and other (339 rows) have no counterpart. No row records what it needs next, so the migration must derive or leave that field. 3 input records carry `capture_kind`, all handled, so none blocks.
- **Counter**: The classification lens may show that name-for-name mapping is wrong for some debt or question rows.
- **Instances**: code: `backlog/schema.rs:KINDS`, `coerce_kind`, `COMPACTED_FIELDS`; `backlog/{add,add_many,check,cluster,query,edit,ids}.rs`; `cli/types/backlog.rs` (`--kind` on add, check, list); `capabilities.rs:BACKLOG_KINDS`; `inputs.rs:validate`; `plan/run_note.rs:prose_tangential` and its block parser; `plan/schema.rs:Tangential`; `glimpse/src/actions.rs:BACKLOG_KINDS`, `ledger.rs:ItemRow`, `surface.rs` (`Group::Kind`, `Sort::Kind`, filter), `config.rs:ItemColumn::Kind`, `view/items.rs`, `view/details.rs`. Text: `backlog-capture`, `backlog-clear` (takes untiered debt and annoyance, skips bug and question), `flow-contract-user-inputs`, implement-engine `finish-reentry.md`, `gate.md`, `gate-fix.md` and `visual.md` (both mint kind `debt`), agents `plan-worker-lite`, `plan-worker-deep`, `implement-lite`, `implement-deep`, `verification`, `commands/backlog.md`, `commands/backlog-clear.md`, tomlctl references `backlog.md`, `inputs.md`, `plan-store.md`, `output-options.md`, `tomlctl/README.md`. Sweeps: `--kind\b`, `flaky-test`, `capture_kind`, `KIND_`, `TANGENTIAL`. incomplete (≥35): prose that says "kind" without a value was not enumerated.
- **Impact on plan / report**: make the two glimpse and capabilities copies read the tomlctl constant, as `BACKLOG_TIERS` already does (`tomlctl/src/lib.rs:63`).

- **Library/API or file**: `tomlctl/src/backlog/schema.rs:63` (`FIELD_CONTEXT`)
- **Source**: `rg` for `FIELD_CONTEXT`, `"context"` and `--context`, each reader opened.
- **Evidence-grade**: high
- **Finding**: Six readers of `context` go silently empty when its text moves to new fields.
- **Details**: They are the `check` candidate (`check.rs:210`), default `--grep` (`query.rs:39`), `referenced_names` in the evidence audit (`evidence.rs:174`), the compacted row (`schema.rs:187`), the brief's Background (`plan/open.rs:198`) and glimpse's description, which its filter also searches (`ledger.rs:244`, `surface.rs:1383`). Writers are `add`, `add-many` and `edit`, including the `--context` and `--context-file` flags, the credential advisory (`add.rs:493`) and the unknown-key refusal (`add.rs:56`), which rejects a new field until it is listed. glimpse's details panel prints unknown keys as plain lines (`details.rs:567`), so new fields appear there unstyled. All but one of 2,767 rows carry `context`, median 262 to 523 characters per store, 66 of them multi-line; under 5% use a label such as "Fix:", so most text has no marker to split on.
- **Counter**: Keeping `context` as one of the new fields would leave all six working and reduce this to additions.
- **Impact on plan / report**: one shared list of prose fields in `schema.rs`, read by grep, audit, check and compact, stops the next field being missed. No store holds a compacted row, so that shape can change freely.

- **Library/API or file**: `tomlctl/tests/layout_stamp.rs:119` (`a_stamp_of_another_version_is_refused`)
- **Source**: test files searched for pinned vocabulary, digests, stamps and feature names.
- **Evidence-grade**: high
- **Finding**: These tests pin the format and must change with it; two of them use `version = 2` as the refused stamp and will fail on the bump itself.
- **Details**: Stamp: `layout_stamp.rs:119`, `layout.rs:253`. Vocabulary and shape: `schema.rs:vocabularies_are_pinned`, `compacted_fields_are_pinned`, `unknown_kind_coerces_to_other`; `capabilities.rs:scoped_enum_values_match_their_validators`; `edit.rs:identity_fields_point_at_a_successor`; `backlog_write.rs:an_unknown_kind_is_coerced_and_the_envelope_says_so`. Identity: the digest and ordering tests in `ids.rs`. Features: `tests/capabilities.rs:1522`, `:1857` and `:2336`, the last comparing the README and reference tables with the advertised list. Migration: `xtask/tests/migrate.rs:282` asserts the backlog is byte-identical after a run. Dispatch: command lint over every `tomlctl` fence, and the cases in `tests/output_options.rs` for any new verb. glimpse: `tests/fixtures/backlog.toml`, `ledger.rs:450`, `view/items.rs:615`, `view/details.rs:1150`.
- **Counter**: Found by search, not by running the suite against a changed schema; a full suite run settles the list.
- **Impact on plan / report**: add one feature name for the new format and have the carriers that mint or triage require it. `/backlog` checks only a version number today, and `/apply` must list every name `/implement` requires (`carrier_capabilities.rs:29`).

- **Library/API or file**: `tomlctl/src/tasks/backlog_refs.rs:67`, `claude/commands/backlog.md:47`
- **Source**: link readers read; link and citation counts from the 7 stores and their tracked files.
- **Evidence-grade**: high
- **Finding**: Every consumer of an id treats it as an opaque stored string, so fixing ids at mint breaks none of them, provided new ids stay `B-` plus hex.
- **Details**: Consumers are task `closes` and `refs` (241 links), `promoted_to` joins in reconcile and approve, relation fields (1,388 filled across all rows), evidence directories (11, in one repository), `notes/backlog-<id>.md` files, gate and visual waivers, and review `backlog_ref`. Only two care about the shape: `/backlog` drops an input's item id that does not match `^B-[0-9a-f]+$`, and glimpse's search recognises four or more hex digits (`surface.rs:id_shaped`).
- **Counter**: A tool outside these repositories that rebuilds ids from text would break; none was found.
- **Impact on plan / report**: no link migration is needed.

Coverage: read in full `backlog/schema.rs` (non-test), `ids.rs` (non-test), `layout.rs`, `capabilities.rs` scoped lists and `tests/layout_stamp.rs`; read the relevant parts of `backlog/{add,edit,check,compact,cluster,query,evidence,normalise}.rs`, `ledgers.rs`, `inputs.rs`, `plan/open.rs`, `tasks/backlog_refs.rs`, `xtask/src/migrate/{mod,classify,apply}.rs`, glimpse's `ledger.rs`, `actions.rs`, `surface.rs` and `view/details.rs`, and the backlog skills and carrier. Checks run: one scratch store with the installed binary, and read-only counts over the 8 listed repositories, of which 7 hold a backlog (862, 1,575, 109, 123, 51, 32 and 15 rows; 334 open or promoted). Ruled out: Workflow scripts (no match for "backlog" in `claude/workflows/`), and unknown stored fields, malformed ids and duplicate digests (none in any store). Not run: the test suites.
