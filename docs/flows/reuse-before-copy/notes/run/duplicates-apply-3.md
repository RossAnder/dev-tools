Verdict: Eight duplicates touch this change; five already behave differently, the most useful being the redirection descriptor, dropped at `tomlctl/src/agents/audit.rs:790` but kept as an argument at `tomlctl/src/gate/runner/mod.rs:1554`.

```toml sources
read_at = "aa3134912e4311ccf2fff48c72b0decb694506ad"
dirty = ["tomlctl/src/agents/audit.rs", "tomlctl/src/gate/runner/mod.rs", "tomlctl/src/io.rs", "tomlctl/src/review/query.rs", "tomlctl/src/review/fields.rs", "tomlctl/tests/json.rs", "tomlctl/tests/review_query.rs"]

[[source]]
path = "tomlctl/src/gate/runner/mod.rs"
line = 1354
claim = "lex, now the shared reader of shell words, operators, redirections and line breaks"

[[source]]
path = "tomlctl/src/gate/runner/mod.rs"
line = 1437
claim = "lex tests for a descriptor glued to a redirection, then uses the answer only for 2>&1"

[[source]]
path = "tomlctl/src/gate/runner/mod.rs"
line = 1554
claim = "parse_command keeps any other descriptor as a word of the run"

[[source]]
path = "tomlctl/src/agents/audit.rs"
line = 790
claim = "simple_commands removes the word of digits that ends where a redirection starts"

[[source]]
path = "tomlctl/src/agents/audit.rs"
line = 1320
claim = "heredoc_delimiters finds << by text search, with no regard to quotes"

[[source]]
path = "tomlctl/src/plan/run_report.rs"
line = 511
claim = "the separator regex split_segments cuts a command with"

[[source]]
path = "tomlctl/src/io.rs"
line = 1717
claim = "ensure_parent_under_claude writes out the containment check"

[[source]]
path = "tomlctl/src/io.rs"
line = 1938
claim = "path_under_root is that same check"

[[source]]
path = "tomlctl/src/io.rs"
line = 2094
claim = "canonical_anchored steps over anything that does not canonicalise, a dangling link included"

[[source]]
path = "tomlctl/src/review/store.rs"
line = 1278
claim = "resolve_for_write does the same walk but gives None at a dangling link"

[[source]]
path = "tomlctl/src/io.rs"
line = 999
claim = "restamp_today, now pub(crate), keeps a date held as text as text"

[[source]]
path = "tomlctl/src/backlog/schema.rs"
line = 416
claim = "stamp_root always writes a date, and refuses a root that is no table"

[[source]]
path = "tomlctl/src/review/query.rs"
line = 396
claim = "refuse_unprinted works out from the field catalogue which roles print a field"

[[source]]
path = "tomlctl/src/review/query.rs"
line = 252
claim = "the cell refusal spells its list of roles out by hand"

[[source]]
path = "tomlctl/tests/json.rs"
line = 303
claim = "a new helper that reads a refusal's kind and message"

[[source]]
path = "tomlctl/tests/review_query.rs"
line = 279
claim = "a new closure that does the same"

[[source]]
path = "tomlctl/tests/design.rs"
line = 100
claim = "an older helper that does the same"

[[source]]
path = "tomlctl/tests/plan_approve.rs"
line = 202
claim = "an older helper that does the same after checking nothing was written"
```

```toml duplicates
[[duplicate]]
what = "That digits glued to a redirection are the descriptor it redirects and no argument of the command"
copies = ["tomlctl/src/agents/audit.rs:786", "tomlctl/src/gate/runner/mod.rs:1437", "tomlctl/src/gate/runner/mod.rs:1554"]
home = "tomlctl/src/gate/runner/mod.rs"
class = "differs"
shipped = true
older = true

[[duplicate]]
what = "Finding a heredoc's operator and delimiter word in a command"
copies = ["tomlctl/src/gate/runner/mod.rs:1469", "tomlctl/src/agents/audit.rs:1320"]
home = "tomlctl/src/gate/runner/mod.rs"
class = "differs"
shipped = true
older = true

[[duplicate]]
what = "Where one command of a shell line ends: at &&, ||, ; and a line break"
copies = ["tomlctl/src/gate/runner/mod.rs:1354", "tomlctl/src/plan/run_report.rs:511", "tomlctl/src/plan/run_report.rs:518"]
home = "tomlctl/src/gate/runner/mod.rs"
class = "differs"
shipped = true
older = true

[[duplicate]]
what = "The real path of something that may not exist yet, found from its nearest existing ancestor, for a containment check"
copies = ["tomlctl/src/io.rs:2094", "tomlctl/src/review/store.rs:1278"]
home = "tomlctl/src/io.rs"
class = "differs"
shipped = true
older = true

[[duplicate]]
what = "Stamping a store's last_updated with today, and the name of that key"
copies = ["tomlctl/src/io.rs:984", "tomlctl/src/io.rs:999", "tomlctl/src/backlog/schema.rs:51", "tomlctl/src/backlog/schema.rs:416"]
home = "tomlctl/src/io.rs"
class = "differs"
shipped = true
older = true

[[duplicate]]
what = "Whether a path that may not exist resolves under .claude/: ensure_parent_under_claude writes out path_under_root"
copies = ["tomlctl/src/io.rs:1717", "tomlctl/src/io.rs:1938"]
home = "tomlctl/src/io.rs"
class = "passed-over"
shipped = true
older = true

[[duplicate]]
what = "Which roles print a record, for a refusal's `use --for` list: worked out from the catalogue in one message, spelled by hand in the other"
copies = ["tomlctl/src/review/query.rs:396", "tomlctl/src/review/query.rs:252"]
home = "tomlctl/src/review/query.rs"
class = "passed-over"
shipped = true
older = true

[[duplicate]]
what = "Test helper: reading the kind and message out of a refused call"
copies = ["tomlctl/tests/json.rs:303", "tomlctl/tests/review_query.rs:279", "tomlctl/tests/design.rs:100", "tomlctl/tests/plan_approve.rs:202"]
home = "tomlctl/tests/common/mod.rs"
class = "other"
shipped = false
older = true
```

## Answer

- **Descriptor**: the audit is right, the runner wrong. `cargo nextest run 2>log` reads as a run narrowed to a test named `2`, so the audit passes over a whole-suite run.
- **Heredocs**: `lex` is the better. The audit's text search takes a quoted `'<<EOF'` for a heredoc and hides the lines after it.
- **`split_segments`** (the reported place): a real duplicate. `lex` is the better, since the regex cuts inside quotes and comments.
- **Path walk**: `resolve_for_write` is the better, since it refuses a dangling link. `canonical_anchored`, which this change made the one walk behind containment, steps over it.
- **Date stamp**: the change joined two stores to `restamp_today`; the backlog keeps a third version. Each has one better half.
- **`ensure_parent_under_claude`**: after this change its check equals `path_under_root`, line for line in effect.
- **Role list and test helper**: small, and they agree today.
- **The 21 open findings**: none is in the block, since no line this change wrote is a side of any.

## Findings

- **Library/API or file**: `tomlctl/src/gate/runner/mod.rs:1437` `lex`, `:1554` `parse_command`; `tomlctl/src/agents/audit.rs:786` `simple_commands`
- **Source**: `tomlctl agents audit --transcripts <scratch>` with the installed binary: `cargo nextest run >log` is reported, `cargo nextest run 1>log` and `cargo nextest run 2>log` are not
- **Evidence-grade**: high
- **Finding**: Let `lex` put the descriptor into the redirection's token, so both readers drop it.
- **Details**: `lex` already works out `redirect_fd` for any digits but acts on it only for `2>&1`; its new doc comment leaves the rest to each caller. `simple_commands` pops the word, `parse_command` pushes it into `words`, and the nextest reader takes it for a test name. `simple_commands` then no longer needs its `pop_if`.
- **Counter**: The installed binary could differ from the tree; the worker's comparison in `task-154.md` found `parse_command` unchanged, and the code reads the same way. `run_end` would move to before the descriptor, which a rerun's tail must allow for.
- **Impact on plan / report**: a behaviour fix as well as a merge; it changes `parse_command`'s answers, which task 154 was told to keep.

- **Library/API or file**: `tomlctl/src/agents/audit.rs:1320` `heredoc_delimiters`, beside `tomlctl/src/gate/runner/mod.rs:1469` in `lex`
- **Source**: the same audit call over three commands: `grep '<<EOF' notes.md`, `cargo build`, `EOF` on three lines is not reported, though the same lines with `'EOF'` are; `cat <<'A B'` with a body of `cargo build` is reported, though the body is file content
- **Evidence-grade**: high
- **Finding**: Take the delimiters from `lex`: the word after a `<<` or `<<-` operator.
- **Details**: This change taught `lex` the operators `<<`, `<<-` and `<<<`. The older function searches the text for `<<`, ignores quotes around the operator, and ends a quoted delimiter at its first space. It is called a line at a time, so a quote opened on an earlier line stays unseen unless the caller changes too.
- **Counter**: An unclosed quote on the line, as an apostrophe in a comment, makes `lex` swallow a later `<<`; the text search does not. That gap is recorded in `task-154.md` and should be closed first.
- **Impact on plan / report**: `REDIRECTION` at `audit.rs:1370` is a third, looser reading of redirections and could follow.

- **Library/API or file**: `tomlctl/src/plan/run_report.rs:511` `SEPARATOR` and `:518` `split_segments`
- **Source**: `tomlctl/src/gate/runner/mod.rs:1354` `lex`, whose tokens now carry byte spans and line breaks
- **Evidence-grade**: high for the difference, medium for its effect, which was read and not run
- **Finding**: Cut segments at the `&&`, `||`, `;` and `Break` tokens of `lex`.
- **Details**: In `git commit -m "x; cargo clippy passes"` the regex makes a segment `cargo clippy passes"`, which the report then judges as a command. `lex` reads one quoted word. The spans `split_segments` needs are what this change added.
- **Counter**: The report keeps a pipe inside its segment on purpose, so it cannot simply call `simple_commands`, which cuts at `|` and `&`.
- **Impact on plan / report**: confirms the worker's report; owner entry O127 already names the runner as the home.

- **Library/API or file**: `tomlctl/src/io.rs:2094` `canonical_anchored`; `tomlctl/src/review/store.rs:1278` `resolve_for_write`
- **Source**: both functions, read whole
- **Evidence-grade**: high for the difference, medium for its effect
- **Finding**: Give `canonical_anchored` the dangling-link rule and have `resolve_for_write` call it on the absolute path.
- **Details**: Both climb to an existing ancestor, rejoin the rest, and give `None` for a `..` in the missing part. `resolve_for_write` tests with `symlink_metadata`, so a dangling link stops it. `canonical_anchored` tests with `canonicalize`, so a link pointing outside at nothing is judged by its spelling and counts as inside.
- **Counter**: No way to write outside was found: `create_dir_all` fails on a dangling link, and later checks guard the leaf. Callers that only want a stable name, such as the lock key and `flow/active.rs`, may rely on getting a path back.
- **Impact on plan / report**: neither walk's code is new here; the change made `path_under_root` and `ensure_parent_under_claude` depend on the weaker one. `store_guard.rs:95` `resolve` is a third walk, but folds a `..` on purpose, so it is left out.

- **Library/API or file**: `tomlctl/src/backlog/schema.rs:416` `stamp_root` and `:51` `FIELD_LAST_UPDATED`
- **Source**: `tomlctl/src/io.rs:999` `restamp_today` and `:984` `LAST_UPDATED`, both made `pub(crate)` by this change
- **Evidence-grade**: high
- **Finding**: Make `restamp_today` refuse a root that is no table, then move the backlog's callers to it and use the one constant.
- **Details**: `restamp_today` is better at keeping a date held as text as text; `stamp_root` is better at refusing a bad root, which the other skips in silence. This is the difference the change just removed from the inputs and owners stores.
- **Counter**: `stamp_root` takes `today` from its caller, which backlog tests may use to fix the date; that would need a parameter.
- **Impact on plan / report**: only a store edited by hand shows the difference, so it is low in urgency.

- **Library/API or file**: `tomlctl/src/io.rs:1717` `ensure_parent_under_claude`
- **Source**: `tomlctl/src/io.rs:1938` `path_under_root`
- **Evidence-grade**: high
- **Finding**: Replace the three checks from `canonical_anchored(parent)` to `starts_with` with `if !path_under_root(&repo_or_cwd_root()?.join(".claude"), parent) { return Ok(()); }`.
- **Details**: Both return "not contained" when the root does not canonicalise, when the candidate has no anchored form, and when the prefix does not match. The change rewrote both functions and left the check in each.
- **Counter**: A wish to keep the two apart would be stated at the site; its comment states none.
- **Impact on plan / report**: trivial edit. It also meets F360's condition that this function stop when `.claude` does not resolve.

- **Library/API or file**: `tomlctl/src/review/query.rs:252` `show`
- **Source**: `tomlctl/src/review/query.rs:396` `refuse_unprinted`
- **Evidence-grade**: high
- **Finding**: Build the cell refusal's role list from `Role::ALL` and `role_sees`, as the new refusal builds its own.
- **Details**: The new code filters `Role::ALL` by the catalogue; the older message writes "finder, orchestrator or report". A role given a cell field later would be missing from the older text only.
- **Counter**: The two lists agree today, and the wording would change from "or" to a comma.
- **Impact on plan / report**: trivial.

- **Library/API or file**: `tomlctl/tests/json.rs:303` `json_refusal`; `tomlctl/tests/review_query.rs:279` `refused`
- **Source**: `tomlctl/tests/design.rs:100` and `tomlctl/tests/plan_approve.rs:202`
- **Evidence-grade**: high
- **Finding**: Add to `tests/common/mod.rs` one function giving the kind and message of a failed `Assert`, and call it from each.
- **Details**: Each decodes stderr, calls `parse_json_error_envelope` and picks the two fields. What differs is how the command is started and what else is checked, which stays with each test.
- **Counter**: The shared parser already holds the hard part, so the gain is a few lines a site.
- **Instances**: the four listed; other test files hold the same decoding in other shapes; incomplete (≥4)
- **Impact on plan / report**: optional.

Coverage: read the whole diff of the 17 files; none is untracked. Read in part: the changed functions and their surroundings, `output.rs`, `query.rs`, `store_guard.rs`, `review/store.rs`, `backlog/schema.rs`, the shipped code of `run_report.rs`, and the test helpers. Checks run: the owner record for the 17 files, the 21 findings, tasks 150 and 154's notes, searches for each helper and literal, and `agents audit` over transcripts made in the scratchpad; no build or test. Ruled out: `print_json_line_after` and `print_json_compact`, two meant answers for a verb that writes; `refuse_unprinted` cutting a filter at `=` beside `predicate_kv`, since it needs only the key and the refusal comes later; the first-segment idiom, one line at each site; `prints` beside `role_sees`, which share `shows`; the `Vis` match in `project`, which reads a row's state as well; `dry_run_set`, which now calls the live setter; the new paragraph in `review.md`, which states a review-only rule and links the general one; the shell tokenizer in `cli/dispatch/tests/lint.rs`, which reads documentation snippets with nested substitutions. Seen but outside this change: `split_word` in `audit.rs:1140` splits at plain whitespace inside `without_wrappers`.
