Verdict: yes, 37 duplicates, 8 of which already behave differently; the worst is the audit sample, which reads a finding's standing verdict by its own rule (`tomlctl/src/review/digest.rs:388`) instead of the shared `settle` (`tomlctl/src/review/verdict.rs:588`).

```toml sources
read_at = "2c15f6b91dc1a5fcdd4a7be5703a2e2c9923623a"
dirty = ["claude/skills/tomlctl/references/review.md", "tomlctl/src/plan/next.rs", "tomlctl/src/review/bounds.rs", "tomlctl/src/review/facade.rs", "tomlctl/src/review/fields.rs", "tomlctl/src/review/reproduce.rs", "tomlctl/src/review/runs.rs", "tomlctl/src/review/schedule.rs", "tomlctl/src/review/stats.rs", "tomlctl/src/review/store.rs", "tomlctl/src/review/tier.rs", "tomlctl/src/tasks/schema.rs"]

[[source]]
path = "tomlctl/src/review/verdict.rs"
line = 588
claim = "settle is the shared rule for the verdict a finding stands on, by seat majority on a panel route"

[[source]]
path = "tomlctl/src/review/digest.rs"
line = 388
claim = "the audit sample takes the last verdict that is not an audit's, whatever the route"

[[source]]
path = "claude/skills/tomlctl/references/review.md"
line = 410
claim = "documents the audit sample as going by the latest non-audit verdict"

[[source]]
path = "tomlctl/src/review/store.rs"
line = 1533
claim = "find_run refuses an unknown run as not found"

[[source]]
path = "tomlctl/src/review/settle.rs"
line = 301
claim = "an unknown finding is refused here as a validation error"

[[source]]
path = "tomlctl/src/review/reproduce.rs"
line = 385
claim = "a flow with no task store is refused as not found, where bounds.rs and reconcile.rs refuse it as validation"

[[source]]
path = "tomlctl/src/review/catalogue.rs"
line = 713
claim = "mechanical_lenses leaves out disabled lenses but keeps deprecated ones, which check_usable refuses"

[[source]]
path = "tomlctl/src/review/catalogue.rs"
line = 895
claim = "the per-cell concern cap is written out a second time"

[[source]]
path = "tomlctl/src/review/stats.rs"
line = 668
claim = "the per-lens rows leave out probe concerns only, so a check concern gets a row"

[[source]]
path = "tomlctl/src/plan/change_size.rs"
line = 136
claim = "a path counts as a test's when it contains test or spec anywhere"

[[source]]
path = "tomlctl/src/generated.rs"
line = 95
claim = "path_glob stops a star at a slash and folds case, which the review's config globs do not"

[[source]]
path = "docs/flows/reuse-before-copy/notes/run/survey-tomlctl-src-review.md"
claim = "the earlier survey of the same folder, used as a cross-check"
```

```toml duplicates
[[duplicate]]
what = "which verdict a finding stands on: the shared rule counts a panel's seats, the audit sample and the hold on plausible cleanup take the last row"
copies = ["tomlctl/src/review/verdict.rs:588", "tomlctl/src/review/digest.rs:388", "tomlctl/src/review/select.rs:135"]
home = "tomlctl/src/review/verdict.rs"
class = "differs"
shipped = true
older = true
own = false

[[duplicate]]
what = "looking up a finding, cell or run by id and refusing an unknown one: validation from some verbs, not_found from others"
copies = ["tomlctl/src/review/store.rs:1533", "tomlctl/src/review/add.rs:245", "tomlctl/src/review/cover.rs:219", "tomlctl/src/review/escalation.rs:416", "tomlctl/src/review/settle.rs:301", "tomlctl/src/review/anchor.rs:64", "tomlctl/src/review/reproduce.rs:340", "tomlctl/src/review/facade.rs:22", "tomlctl/src/review/query.rs:229", "tomlctl/src/review/query.rs:287", "tomlctl/src/review/select.rs:169", "tomlctl/src/review/triage.rs:1003"]
home = "tomlctl/src/review/store.rs"
class = "differs"
shipped = true
older = true
own = false

[[duplicate]]
what = "opening the task store of a named flow and refusing a flow that has none: validation from two verbs, not_found from the third"
copies = ["tomlctl/src/review/bounds.rs:55", "tomlctl/src/review/reconcile.rs:90", "tomlctl/src/review/reproduce.rs:385"]
home = "tomlctl/src/tasks/store.rs"
class = "differs"
shipped = true
older = true
own = false

[[duplicate]]
what = "whether a run may use a catalogue entry (not deprecated, not disabled, serves the family): the mechanical-lens list keeps deprecated lenses"
copies = ["tomlctl/src/review/catalogue.rs:1242", "tomlctl/src/review/catalogue.rs:713", "tomlctl/src/review/catalogue.rs:961", "tomlctl/src/review/cells/mod.rs:414", "tomlctl/src/review/cells/mod.rs:498"]
home = "tomlctl/src/review/catalogue.rs"
class = "differs"
shipped = true
older = true
own = false

[[duplicate]]
what = "whether a cell concern is a lens, a probe or a check: review stats leaves out probes only, so a check gets a row in the per-lens table"
copies = ["tomlctl/src/review/catalogue.rs:1283", "tomlctl/src/review/stats.rs:109", "tomlctl/src/review/stats.rs:668", "tomlctl/src/review/stats.rs:677", "tomlctl/src/review/stats.rs:718", "tomlctl/src/review/fields.rs:1032"]
home = "tomlctl/src/review/catalogue.rs"
class = "differs"
shipped = true
older = true
own = false

[[duplicate]]
what = "how a glob in a project config is read: a star stops at a slash and case is folded in one place, neither in the review's configs"
copies = ["tomlctl/src/generated.rs:95", "tomlctl/src/review/fields.rs:1417", "tomlctl/src/review/survey.rs:356", "tomlctl/src/review/catalogue.rs:1764", "tomlctl/src/review/catalogue.rs:2076"]
home = "tomlctl/src/generated.rs"
class = "differs"
shipped = true
older = true
own = false

[[duplicate]]
what = "which stored forms of proposal_at can be read: the digest prints any text, settle counts one that does not parse as missing"
copies = ["tomlctl/src/review/digest.rs:256", "tomlctl/src/review/settle.rs:383"]
home = "tomlctl/src/review/settle.rs"
class = "differs"
shipped = true
older = true
own = false

[[duplicate]]
what = "which paths are tests: two equal glob lists the review reads, and a looser substring test in the change-size figure"
copies = ["claude/skills/review-lenses/vocabulary.toml:699", "claude/skills/review-lenses/vocabulary.toml:161", "tomlctl/src/plan/change_size.rs:136"]
home = "claude/skills/review-lenses/vocabulary.toml"
class = "differs"
shipped = true
older = true
own = false

[[duplicate]]
what = "how many concerns a cell may hold: two or three lenses by depth, and three checks"
copies = ["tomlctl/src/review/catalogue.rs:895", "tomlctl/src/review/cells/mod.rs:58", "tomlctl/src/review/catalogue.rs:868", "tomlctl/src/review/cells/propose.rs:445", "tomlctl/src/review/cells/propose.rs:776", "tomlctl/src/review/cells/propose.rs:814", "tomlctl/src/review/fields.rs:599"]
home = "tomlctl/src/review/catalogue.rs"
class = "rule-twice"
shipped = true
older = true
own = false

[[duplicate]]
what = "the bookkeeping fields a minted finding row carries: run, cell, seen_in, family, anchor, related, status, first_seen"
copies = ["tomlctl/src/review/add.rs:718", "tomlctl/src/review/triage.rs:1203"]
home = "tomlctl/src/review/add.rs"
class = "rule-twice"
shipped = true
older = true
own = false

[[duplicate]]
what = "whether a finding_links entry ties a finding of this review store to a task"
copies = ["tomlctl/src/review/reconcile.rs:240", "tomlctl/src/review/reconcile.rs:264", "tomlctl/src/review/reconcile.rs:287", "tomlctl/src/review/schedule.rs:1302", "tomlctl/src/plan/next.rs:366"]
home = "tomlctl/src/tasks/schema.rs"
class = "rule-twice"
shipped = true
older = true
own = false

[[duplicate]]
what = "whether a review store belongs to a flow, and to one that holds a plan.toml"
copies = ["tomlctl/src/review/cells/mod.rs:421", "tomlctl/src/review/add.rs:433", "tomlctl/src/review/add.rs:450", "tomlctl/src/review/query.rs:542", "tomlctl/src/review/runs.rs:452", "tomlctl/src/review/cells/propose.rs:220"]
home = "tomlctl/src/review/store.rs"
class = "rule-twice"
shipped = true
older = true
own = false

[[duplicate]]
what = "what an unchanged, stale or refused judgement does to a conversion's outcome, before the lock and again inside it"
copies = ["tomlctl/src/review/triage.rs:862", "tomlctl/src/review/triage.rs:928"]
home = "tomlctl/src/review/triage.rs"
class = "rule-twice"
shipped = true
older = true
own = false

[[duplicate]]
what = "which file kinds a judgement lens reads: its kinds, or code when it names none"
copies = ["tomlctl/src/review/cells/slicing.rs:168", "tomlctl/src/review/cells/propose.rs:94"]
home = "tomlctl/src/review/cells/slicing.rs"
class = "rule-twice"
shipped = true
older = true
own = false

[[duplicate]]
what = "which runs a finding belongs to: its own, or one in its seen_in"
copies = ["tomlctl/src/review/triage.rs:523", "tomlctl/src/review/digest.rs:509"]
home = "tomlctl/src/review/store.rs"
class = "rule-twice"
shipped = true
older = true
own = false

[[duplicate]]
what = "reading a run's ceiling_overrides entries"
copies = ["tomlctl/src/review/digest.rs:937", "tomlctl/src/review/stats.rs:777"]
home = "tomlctl/src/review/store.rs"
class = "rule-twice"
shipped = true
older = true
own = false

[[duplicate]]
what = "reading a +id or -id edit into its sign and id"
copies = ["tomlctl/src/review/catalogue.rs:1007", "tomlctl/src/review/catalogue.rs:990", "tomlctl/src/review/catalogue.rs:1227", "tomlctl/src/review/cells/propose.rs:308"]
home = "tomlctl/src/review/catalogue.rs"
class = "rule-twice"
shipped = true
older = true
own = false

[[duplicate]]
what = "splitting git's NUL-separated paths into a list, with the listing of tracked files itself written twice"
copies = ["tomlctl/src/gate/base.rs:396", "tomlctl/src/review/survey.rs:564", "tomlctl/src/review/cells/mod.rs:89", "tomlctl/src/review/bounds.rs:271", "tomlctl/src/review/runs.rs:613", "tomlctl/src/review/runs.rs:645", "tomlctl/src/repo_files.rs:77", "tomlctl/src/flow/tracking.rs:382"]
home = "tomlctl/src/git_stdin.rs"
class = "rule-twice"
shipped = true
older = true
own = false

[[duplicate]]
what = "a list of words beside the enum that already holds them: finding outcomes, stats axes, sealed cell statuses"
copies = ["tomlctl/src/review/fields.rs:238", "tomlctl/src/review/resolve.rs:80", "tomlctl/src/review/stats.rs:121", "tomlctl/src/review/stats.rs:124", "tomlctl/src/review/cover.rs:69", "tomlctl/src/review/schema_out.rs:311"]
home = "tomlctl/src/review/fields.rs"
class = "rule-twice"
shipped = true
older = true
own = false

[[duplicate]]
what = "the macro that turns a closed set of words into an enum with its list, as_str and parse"
copies = ["tomlctl/src/review/fields.rs:19", "tomlctl/src/plan/schema.rs:140"]
home = ""
class = "rule-twice"
shipped = true
older = true
own = false

[[duplicate]]
what = "the triage mode flags, listed four times over"
copies = ["tomlctl/src/review/triage.rs:100", "tomlctl/src/review/triage.rs:116", "tomlctl/src/review/triage.rs:134", "tomlctl/src/review/triage.rs:150"]
home = "tomlctl/src/review/triage.rs"
class = "rule-twice"
shipped = true
older = true
own = false

[[duplicate]]
what = "where the project's lens folder is"
copies = ["tomlctl/src/review/runs.rs:597", "tomlctl/src/review/catalogue.rs:2150"]
home = "tomlctl/src/layout.rs"
class = "rule-twice"
shipped = true
older = true
own = false

[[duplicate]]
what = "the sentence that says when old is required, in the refusal and in the schema"
copies = ["tomlctl/src/review/fields.rs:1016", "tomlctl/src/review/schema_out.rs:157"]
home = "tomlctl/src/review/fields.rs"
class = "rule-twice"
shipped = true
older = true
own = false

[[duplicate]]
what = "the lens a context-free cell stands in for, named by a constant and again by its text"
copies = ["tomlctl/src/review/cells/propose.rs:41", "tomlctl/src/review/cells/append.rs:24"]
home = "tomlctl/src/review/cells/propose.rs"
class = "rule-twice"
shipped = true
older = true
own = false

[[duplicate]]
what = "the clock as text in whole seconds, for a run's started and finished"
copies = ["tomlctl/src/review/runs.rs:335", "tomlctl/src/review/runs.rs:945"]
home = "tomlctl/src/time.rs"
class = "rule-twice"
shipped = true
older = true
own = false

[[duplicate]]
what = "reading a flow's task rows and walking needs: the proposal parses tasks.toml by hand, and two walks stand beside the task graph's"
copies = ["tomlctl/src/review/cells/propose.rs:226", "tomlctl/src/review/cells/propose.rs:262", "tomlctl/src/review/schedule.rs:774", "tomlctl/src/tasks/graph.rs:265"]
home = "tomlctl/src/tasks/graph.rs"
class = "passed-over"
shipped = true
older = true
own = false

[[duplicate]]
what = "matching a path against a slice entry, a glob that stops at a slash or anything under a plain path"
copies = ["tomlctl/src/review/cells/mod.rs:107", "tomlctl/src/review/query.rs:557"]
home = "tomlctl/src/review/cells/mod.rs"
class = "passed-over"
shipped = true
older = true
own = false

[[duplicate]]
what = "stamping a finding's tier from its own verdicts as it opens"
copies = ["tomlctl/src/review/resolve.rs:519", "tomlctl/src/review/verdict.rs:431", "tomlctl/src/review/triage.rs:815"]
home = "tomlctl/src/review/tier.rs"
class = "passed-over"
shipped = true
older = true
own = false

[[duplicate]]
what = "union-find, beside the shared module"
copies = ["tomlctl/src/review/stats.rs:1202", "tomlctl/src/union_find.rs:5"]
home = "tomlctl/src/union_find.rs"
class = "passed-over"
shipped = true
older = true
own = false

[[duplicate]]
what = "counting a file's lines, an unterminated last line included"
copies = ["tomlctl/src/review/survey.rs:637", "tomlctl/src/review/runs.rs:652"]
home = "tomlctl/src/review/survey.rs"
class = "passed-over"
shipped = true
older = true
own = false

[[duplicate]]
what = "reading a list of finding ids as given: trimmed, blanks and repeats dropped"
copies = ["tomlctl/src/review/mod.rs:209", "tomlctl/src/review/reproduce.rs:313", "tomlctl/src/review/select.rs:73"]
home = "tomlctl/src/review/mod.rs"
class = "passed-over"
shipped = true
older = true
own = false

[[duplicate]]
what = "a run's highest wave"
copies = ["tomlctl/src/review/store.rs:414", "tomlctl/src/review/cells/append.rs:301"]
home = "tomlctl/src/review/store.rs"
class = "passed-over"
shipped = true
older = true
own = false

[[duplicate]]
what = "whether a path is a folder or lies under it"
copies = ["tomlctl/src/review/catalogue.rs:1314", "tomlctl/src/review/bounds.rs:487", "tomlctl/src/plan/claims.rs:35"]
home = "tomlctl/src/plan/claims.rs"
class = "passed-over"
shipped = true
older = true
own = false

[[duplicate]]
what = "escaping a path into a glob that matches only itself, beside globset::escape"
copies = ["tomlctl/src/review/bounds.rs:504", "tomlctl/src/concern_owners.rs:247"]
home = "tomlctl/src/review/bounds.rs"
class = "passed-over"
shipped = true
older = true
own = false

[[duplicate]]
what = "reading a text field of a review JSON row"
copies = ["tomlctl/src/review/add.rs:312", "tomlctl/src/review/tier.rs:177", "tomlctl/src/review/fields.rs:1090"]
home = "tomlctl/src/review/add.rs"
class = "passed-over"
shipped = true
older = true
own = false

[[duplicate]]
what = "a sorted folder listing"
copies = ["tomlctl/src/io.rs:2012", "tomlctl/src/review/stats.rs:272"]
home = "tomlctl/src/io.rs"
class = "passed-over"
shipped = true
older = true
own = false

[[duplicate]]
what = "refusing a flag value outside its closed list, one copy with the family names typed out"
copies = ["tomlctl/src/review/query.rs:347", "tomlctl/src/review/catalogue_cmd.rs:72", "tomlctl/src/review/stats.rs:174", "tomlctl/src/review/schema_out.rs:42", "tomlctl/src/review/triage.rs:433", "tomlctl/src/review/settle.rs:174", "tomlctl/src/review/reproduce.rs:305"]
home = "tomlctl/src/review/fields.rs"
class = "passed-over"
shipped = true
older = true
own = false
```

## Answer

- 37 duplicates stand in the folder: 8 `differs`, 17 `rule-twice`, 12 `passed-over`. The block lists them with the most troublesome first, and the records below keep its order.
- New here, not in the earlier survey: the standing verdict (1), usable entries (4), the test paths (8), `glob_literal` (34), the text-field readers (35) and the flag values (37).
- The rest were surveyed on 2026-12-28 or are open backlog items: B-1d0029b2 holds 2 and 3, B-1550491b holds many of the `review` ones, B-62ebe0e5 holds 6, 13, 20 and others. Take a fix there rather than opening a second item.
- Cheapest with a real gain: 9, 28, 29, 30, 32. Each is one function moved or called, with no change in behaviour.
- Ask before fixing 2, 3 and 6. The first two change the `kind` a script may read, and the third changes which files a project's globs match.
- The tree was being edited during this survey. Several `src/review` files changed on disk while I read, and a repeated `ReadIntegrityArgs` literal I first saw had already become `ReadIntegrityArgs::unverified`. Lines were re-read at the end, but check them again before a fix.

### 1. The verdict a finding stands on
- **Library/API or file**: `tomlctl/src/review/digest.rs:388` `judgement`; `select.rs:135` `latest_verdict`; `verdict.rs:588` `settle`
- **Source**: the three functions, and `claude/skills/tomlctl/references/review.md:410`
- **Evidence-grade**: high for the code, medium for how often it shows
- **Finding**: have `audit_sample` and the hold on plausible cleanup read `settle`
- **Details**: `settle` is the better copy: it counts each panel seat's latest vote and skips `unsettled`, and `verdict`, `resolve`, `stats` and `tier` use it. `judgement` takes the last non-audit row. On a panel defect refuted two to one whose last vote was `confirmed`, the digest samples it as a confirmed defect, while `AuditClass::of` in stats.rs counts the same audit as a refuted one. `latest_verdict` agrees with `settle` today, because cleanup is never routed to a panel.
- **Counter**: review.md:410 documents "latest non-audit verdict", so this is deliberate if someone meant it for panels too; no digest test covers a panel row.
- **Impact on plan / report**: small fix; review.md:410 and the triage text in `triage-and-close.md:19` change with it.

### 2. Looking up a finding, cell or run by id
- **Library/API or file**: `tomlctl/src/review/store.rs:1533` `find_run`, and the 11 other sites in the block
- **Source**: the refusals at each site; backlog B-1d0029b2
- **Evidence-grade**: high
- **Finding**: add `find_finding` and `find_cell` beside `find_run`, and use the three everywhere, `needs-plan`
- **Details**: `find_run` is the better copy: `NotFound`, with the store's path. `anchor`, `show`, `reproduce-status` and the facade also say `NotFound`. `add`, `cover`, `escalation fix`, `settle`, and the lookups of a run named by a row (query.rs:287, select.rs:169, triage.rs:1003) say `Validation`.
- **Counter**: a caller that branches on `kind=validation` for a wrong id would break; I did not search scripts outside the repository.
- **Impact on plan / report**: already in B-1d0029b2.

### 3. Opening a named flow's task store
- **Library/API or file**: `tomlctl/src/review/bounds.rs:55`, `reconcile.rs:90`, `reproduce.rs:385`
- **Source**: the three refusals
- **Evidence-grade**: high
- **Finding**: one loader in `tomlctl/src/tasks/store.rs` that refuses a flow without a store
- **Details**: `reproduce.rs` has the better kind, `NotFound` with the path. The other two have the better words, since they name the file. Keep both halves.
- **Counter**: each verb adds its own advice, such as "pass --base", so the loader must leave room for it.
- **Impact on plan / report**: already in B-1d0029b2.

### 4. Whether a run may use a catalogue entry
- **Library/API or file**: `tomlctl/src/review/catalogue.rs:1242` `check_usable`; `:713` `mechanical_lenses`; `:961` `attach_facets`; `cells/mod.rs:414` `lens_serves`; `cells/mod.rs:498` `pick_checks`
- **Source**: the five conditions; the owner record names catalogue.rs for this concern
- **Evidence-grade**: high
- **Finding**: put the condition on `Entry` once and have `check_usable` word its refusals from it
- **Details**: `check_usable` is the better copy: it tests all three conditions and names the one that failed. `mechanical_lenses`, documented as the lenses a family "may bind", leaves out the deprecated test. So `review add` accepts a sweep row under a deprecated lens, and a checker may refute one, though no cell can bind that lens.
- **Counter**: harmless while no mechanical lens is deprecated; I did not check the catalogue's statuses. `lens_serves` leaves out `disabled` on purpose, to list the disabled lenses.
- **Impact on plan / report**: small fix.

### 5. Lens, probe or check
- **Library/API or file**: `tomlctl/src/review/catalogue.rs:1283` `is_lens_concern`; `stats.rs:109`, `:668`, `:677`, `:718`; `fields.rs:1032`
- **Source**: the prefix tests; the owner record names catalogue.rs
- **Evidence-grade**: high
- **Finding**: call `is_lens_concern` in `by_lens`, and add an `is_probe` there for the rest
- **Details**: `is_lens_concern` is the better copy, since it knows both prefixes. `by_lens` leaves out `probe:` alone, so a `check:<id>` concern gets a per-lens row.
- **Counter**: someone may want check rows in that table; B-1550491b records this as not settled.
- **Impact on plan / report**: ask whether a check should have a row.

### 6. How a config glob is read
- **Library/API or file**: `tomlctl/src/generated.rs:95` `path_glob`; `tomlctl/src/review/fields.rs:1417` `compile`; `survey.rs:356` `globset`; `catalogue.rs:1764`, `:2076`
- **Source**: `path_glob`'s doc comment, "as every config reads one", against plain `Glob::new` in the review
- **Evidence-grade**: high
- **Finding**: build the review's globs from `path_glob`, `needs-plan`
- **Details**: `path_glob` is the better copy: it drops `./` and a closing `/`, stops `*` at `/`, and folds case. The review's four use the globset defaults, where `*` crosses `/`.
- **Counter**: a shipped or project glob that relies on `*` crossing `/` would stop matching; the vocabulary's globs mostly start `**/`, but I did not test each one.
- **Impact on plan / report**: in B-62ebe0e5, which asks for the globs to be listed first.

### 7. Reading `proposal_at`
- **Library/API or file**: `tomlctl/src/review/digest.rs:256`; `settle.rs:383`
- **Source**: both reads; `tomlctl/src/time.rs:84` `as_date`
- **Evidence-grade**: high
- **Finding**: have `Deferred` carry the date and the digest print it
- **Details**: `settle.rs` is the better copy, through `as_date`. For text that is no date, the digest prints it while `deferred` treats the date as missing and counts every run towards the age.
- **Counter**: only a hand edit writes such text, since `settle` writes a native datetime.
- **Impact on plan / report**: small fix.

### 8. Which paths are tests
- **Library/API or file**: `claude/skills/review-lenses/vocabulary.toml:699` and `:161`; `tomlctl/src/plan/change_size.rs:136` `is_test`
- **Source**: both lists, and `TEST_MARKS`
- **Evidence-grade**: high for the facts, medium that it is worth joining
- **Finding**: keep the vocabulary's list, read once for both routing and the `tests-touched` signal
- **Details**: The vocabulary's list is the better copy, being whole names and folders. It is written twice, for `RoutingGlobs` (`fields.rs:1381`) and for `test_files` (`survey.rs:235`). `is_test` looks for `test` or `spec` anywhere in the path, so `src/latest.rs` counts as a test.
- **Counter**: `change_size` prints a rough share and has no catalogue to read; making it load one may cost more than it gives.
- **Impact on plan / report**: joining the two vocabulary lists stands on its own.

### 9. Concerns per cell
- **Library/API or file**: `tomlctl/src/review/catalogue.rs:895`, `:868`; `cells/mod.rs:58` `per_cell_max`; `cells/propose.rs:445`, `:776`, `:814`; `fields.rs:599`
- **Source**: the literals 2 and 3 at each site
- **Evidence-grade**: high
- **Finding**: move `per_cell_max` into catalogue.rs beside a constant for checks, and read both everywhere
- **Details**: `per_cell_max` is the better copy, because it has a name. `bind_cell` writes the same expression out. If only one changed, the proposal would build cells that `bind_cell` refuses.
- **Counter**: `fields.rs:599` is an outer bound on any cell and could stay a literal.
- **Impact on plan / report**: mechanical.

### 10. Fields of a minted finding row
- **Library/API or file**: `tomlctl/src/review/add.rs:718` and `triage.rs:1203`, both `finish_row`
- **Source**: the two inserts of `run`, `cell`, `seen_in`, `family`, `anchor`, `related`, `status`, `first_seen`
- **Evidence-grade**: high
- **Finding**: one function that stamps the shared fields, called by both, `needs-plan`
- **Details**: `triage.rs` is the better base, since it only stamps. `add.rs` mixes the stamping with `same_as` checks and the tier. A new computed field has to be added to both.
- **Counter**: `related` and `status` follow different rules in the two, so only the plain fields can be shared.
- **Impact on plan / report**: worth it when a field is next added.

### 11. Finding links
- **Library/API or file**: `tomlctl/src/review/reconcile.rs:240`, `:264`, `:287`; `schedule.rs:1302`; `tomlctl/src/plan/next.rs:366`
- **Source**: five conditions on `link.store`, `link.fixes` and `link.settles`
- **Evidence-grade**: high
- **Finding**: a method on `FindingLink` in `tomlctl/src/tasks/schema.rs` that says whether it ties a finding of a store, by fixing or by settling
- **Details**: No copy is better: each spells the same test. `Store::fixed_findings`, newly in schema.rs, shows the home works, since `reproduce.rs` now reads it.
- **Counter**: `schedule.rs` asks for one kind of tie and `reconcile.rs` for either, so the method needs both forms.
- **Impact on plan / report**: mechanical.

### 12. A review store of a flow with a plan
- **Library/API or file**: `tomlctl/src/review/cells/mod.rs:421` `flow_bound`; `add.rs:433`, `:450`; `query.rs:542`; `runs.rs:452`; `cells/propose.rs:220`
- **Source**: the six tests
- **Evidence-grade**: high
- **Finding**: one method on `Target` in store.rs giving the flow's slug, and one giving the slug when it has a plan
- **Details**: `flow_bound` over `store_slug` is the better copy. `query.rs` repeats it word for word, and `task_store_path` repeats the `flows` folder test. `plan_flow_slug` works it out from the key and a resolved path.
- **Counter**: `plan_flow_slug` returns an error for a slug it cannot resolve, where the others read that as no plan.
- **Impact on plan / report**: mechanical apart from that error.

### 13. A conversion's outcome
- **Library/API or file**: `tomlctl/src/review/triage.rs:862` and `:928`
- **Source**: the two matches on `Step`
- **Evidence-grade**: high
- **Finding**: one helper that records an unchanged, stale or refused step
- **Details**: The copies are equal; neither is better. Keep the one inside the lock and call it from both.
- **Counter**: `dispose_all` (`:821`) also handles the three, but goes on to the next id, so it stays apart.
- **Impact on plan / report**: small.

### 14 to 25. Other rules written twice

- **Library/API or file**: the anchors are in the table; every path is under `tomlctl/src/review/` unless it says otherwise
- **Source**: each pair read side by side
- **Evidence-grade**: high
- **Finding**: keep the copy named and move the others to it
- **Details**: see the table
- **Counter**: a row falls if its copies would change for different reasons; the table notes the closest cases
- **Impact on plan / report**: all small, except 20

| No. | Copies | Home | Better copy, and why |
|---|---|---|---|
| 14 | `cells/slicing.rs:168`, `cells/propose.rs:94` | `cells/slicing.rs` | `reads` in slicing: it asks about one file, so the other can call it |
| 15 | `triage.rs:523`, `digest.rs:509` | `store.rs` | `belongs` in triage: it is only the test, with no status filter in it |
| 16 | `digest.rs:937`, `stats.rs:777` | `store.rs` | neither: a typed reader beside the `ceiling_override` writer (`cells/append.rs:284`) serves both |
| 17 | `catalogue.rs:1007`, `:990`, `:1227`, `cells/propose.rs:308` | `catalogue.rs` | `:1007`: it refuses a bad sign and gives both parts |
| 18 | `tomlctl/src/gate/base.rs:396`, `survey.rs:564`, `cells/mod.rs:89`, `bounds.rs:271`, `runs.rs:613`, `:645`, `tomlctl/src/repo_files.rs:77`, `tomlctl/src/flow/tracking.rs:382` | `tomlctl/src/git_stdin.rs` | `nul_split` in base.rs: it is already a named helper. Of the two `list_tracked`, survey's reports a git failure; the cells one hides it on purpose and can wrap it |
| 19 | `fields.rs:238`, `resolve.rs:80`, `stats.rs:121`, `:124`, `cover.rs:69`, `schema_out.rs:311` | `fields.rs` | an enum from `str_enum!`: its `VALUES` cannot drift. A test holds `SEAL_STATUSES` to `CellStatus`, so the schema can read that list |
| 20 | `fields.rs:19`, `tomlctl/src/plan/schema.rs:140` | none fits yet; a shared module | `str_enum!`: it has `ALL` and an order. `vocabulary!` adds a trait that the plan store needs, so this wants a plan of its own |
| 21 | `triage.rs:100`, `:116`, `:134`, `:150` | `triage.rs` | none: build the four from one list, less each companion's own flags |
| 22 | `runs.rs:597`, `catalogue.rs:2150` | `tomlctl/src/layout.rs` | neither: layout.rs says every such name lives there |
| 23 | `fields.rs:1016`, `schema_out.rs:157` | `fields.rs` | `fields.rs`: it stands beside the rule `old_required` |
| 24 | `cells/propose.rs:41`, `cells/append.rs:24` | `cells/propose.rs` | the constant `CF_CONCERN` |
| 25 | `runs.rs:335`, `:945` | `tomlctl/src/time.rs` | equal: a whole-second form beside `now_rfc3339`, which prints fractions |

### 26 to 37. Helpers passed over

- **Library/API or file**: as in the table
- **Source**: each copy read against the helper it could call
- **Evidence-grade**: high, and medium for 37
- **Finding**: call the helper named, after the small improvement where one is given
- **Details**: see the table
- **Counter**: a row falls if the helper's users would lose something; the table names what differs
- **Impact on plan / report**: 28, 29, 30, 32 are one-line swaps

| No. | Copies | Home | Better copy, and why |
|---|---|---|---|
| 26 | `cells/propose.rs:226`, `:262`, `schedule.rs:774`, `tomlctl/src/tasks/graph.rs:265` | `tomlctl/src/tasks/graph.rs` | the typed store and `closure_up`: they refuse a broken store, where the hand parse skips bad rows. `schedule.rs` walks rows not minted yet, so it may need a plain walk the graph shares |
| 27 | `cells/mod.rs:107` `PathSet`, `query.rs:557` `Within` | `cells/mod.rs` | `PathSet`, once it has a constructor that refuses a bad glob, which only `Within` does now |
| 28 | `resolve.rs:519`, `verdict.rs:431`, `triage.rs:815` | `tier.rs` | `stamp_tier` in resolve.rs: it gathers the verdicts and says why the error is dropped |
| 29 | `stats.rs:1202`, `tomlctl/src/union_find.rs:5` | `tomlctl/src/union_find.rs` | the shared one: `union` keeps the lowest index, so the result does not hang on link order |
| 30 | `survey.rs:637`, `runs.rs:652` | `survey.rs` | `line_count`: the same three lines, with a name |
| 31 | `mod.rs:209`, `reproduce.rs:313`, `select.rs:73` | `mod.rs` | `distinct_ids`: it also refuses an empty list in one wording. It takes `ItemIds`, so it needs a form over a slice |
| 32 | `store.rs:414`, `cells/append.rs:301` | `store.rs` | `run_waves`: it is shared by three readers. `newest_wave` tells no wave from wave 0, so check that `replayed_wave` does not need that |
| 33 | `catalogue.rs:1314`, `bounds.rs:487`, `tomlctl/src/plan/claims.rs:35` | `tomlctl/src/plan/claims.rs` | `owns`: it cleans both paths first. `within` is faster on paths already clean; bounds.rs should at least call it |
| 34 | `bounds.rs:504`, `tomlctl/src/concern_owners.rs:247` | `bounds.rs` | `globset::escape` (0.4.22): it also escapes `{` and `}`, which `PathSet` reads as a choice; a scope path with both `[` and `{` would not match itself today |
| 35 | `add.rs:312`, `tier.rs:177`, `fields.rs:1090` | `add.rs` | `str_of`: it reads empty text as absent, which `tier.rs` then does by hand twice. `fields.rs` may need the empty form for its checks |
| 36 | `tomlctl/src/io.rs:2012`, `stats.rs:272` | `tomlctl/src/io.rs` | mixed: `read_dir_sorted` is shared, but it drops an entry it cannot read, where the stats copy reports it. Improve the shared one |
| 37 | `query.rs:347`, `catalogue_cmd.rs:72`, `stats.rs:174`, `schema_out.rs:42`, `triage.rs:433`, `settle.rs:174`, `reproduce.rs:305` | `fields.rs` | `check_value` in query.rs: one wording from the list given. `stats.rs:177` types out `code, perf, plan` instead of reading `Family::VALUES` |

Coverage: every file of `tomlctl/src/review` and `review/cells` was read outside its test modules, through a condensed copy that left out comments, attributes, imports and lone closing brackets; the comments at each reported site were then read in the file itself. Test modules were not read, so a copy found only in tests is not reported. Outside the folder I read the named helpers and searched `tomlctl/src` for each rule. Checks run: `tomlctl owners list --touching`, `tomlctl backlog get`, `tomlctl review list` (no open duplication finding) and `rg`; no build and no test. The earlier survey was read only after my own candidates were listed. Ruled out: `REOPENABLE_ORDER` beside `is_reopenable` (a comment and a test hold them equal); `yield_links` beside `identity_links` (they answer different questions); the status sets in `candidates`, `live` and `duplication_reviews` (different questions); `mentions` in `schedule.rs` beside the one in `plan/request.rs` (different path rules); `cut_to_cap` beside `truncate_text` (only one fits its marker inside the cap); the `ReadIntegrityArgs` literals and the milestone's fixed findings (joined in the working tree during this survey); `parse_citation` beside `citation_path` (one needs a line, the other allows none).
