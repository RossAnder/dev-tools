Status: done — glimpse reads and writes RFC 3339 times through tomlctl's time module and takes the flow folders from its layout module

```toml run-note
files_touched = ["glimpse/src/flows.rs", "glimpse/src/hook.rs", "glimpse/src/source/doc.rs", "glimpse/src/source/scan.rs", "glimpse/src/watch.rs", "tomlctl/src/lib.rs", "tomlctl/src/time.rs", "tomlctl/tests/library_facade.rs"]

[[deviations]]
what = "watch::Roots::new takes the flows folder's name from layout::store_name(FLOWS_DIR) under the .claude path it is given, not from layout::flows_dir"
why = "it is handed the .claude directory, not the root; going through that path's parent would add a step that can miss for a path with no parent"
means = "call layout::flows_dir from watch::Roots::new"

[[deviations]]
what = "scan::flow_dir also calls layout::flow_dir, which the task's detail does not name"
why = "it joined the slug by hand beside the helper that does exactly that; the path is the same"
means = "the detail's list of callers to move"

[[provides]]
symbol = "tomlctl::epoch_seconds"
path = "tomlctl/src/lib.rs"
use = "whole seconds since the epoch of an RFC 3339 text, none before the epoch"
changed = ""

[[provides]]
symbol = "tomlctl::utc_text"
path = "tomlctl/src/lib.rs"
use = "epoch seconds as RFC 3339 text in UTC"
changed = ""

[[provides]]
symbol = "hook::parse_utc"
path = "glimpse/src/hook.rs"
use = "epoch seconds of a stored stamp, for glimpse's views and rollups"
changed = "reads every form jiff does, an offset without a colon such as +0200 among them; a day its month does not have, such as 30 February, is now refused"

[[provides]]
symbol = "hook::format_utc"
path = "glimpse/src/hook.rs"
use = "the timestamp of a hook log line"
changed = "seconds past the end of year 9999 render as the last instant jiff holds"

[[reuse]]
need = "read and write RFC 3339 times as epoch seconds"
found = "tomlctl/src/time.rs, over jiff"
did = "extended"

[[reuse]]
need = "the folders of a flow's stores and documents"
found = "tomlctl/src/layout.rs flows_dir, flow_dir, docs_flows_dir, flow_docs_dir, DOCS_FLOWS_DIR, store_name"
did = "called"

[[tangential]]
kind = "debt"
area = "glimpse/src/hook.rs"
summary = "log_error turns the system clock into epoch seconds by hand, as rollup::epoch_seconds in glimpse/src/rollup.rs does"
why = "the same rule, zero for a clock before the epoch, is written twice in the crate"
proposal = "call rollup::epoch_seconds(SystemTime::now()) from log_error"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 87"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path glimpse/Cargo.toml -E 'test(_utc_) | test(/^watch::/)'"
result = "pass"
```

## What changed

- `tomlctl/src/time.rs`, `tomlctl/src/lib.rs`: `epoch_seconds` and `utc_text`, with public wrappers. An
  instant a fraction of a second before the epoch reads as none; jiff's `as_second` alone would have
  truncated it to zero. No existing function in `time.rs` changed, so its present users see nothing new.
- `tomlctl/tests/library_facade.rs`: `epoch_seconds_and_utc_text_round_trip` covers the round trip, a
  fraction, an offset, times before the epoch, a bare date and empty text.
- `glimpse/src/hook.rs`: `parse_utc` and `format_utc` call the two functions; `days_from_civil` and the hand
  parsing are gone. The `+0200` refusal was dropped from the test, since the locked jiff 1.1.1 documents
  the basic offset format as supported (comment in its `src/fmt/offset.rs`). The other assertions stay.
- `glimpse/src/flows.rs`, `source/scan.rs`, `source/doc.rs`, `watch.rs`: the flow folders come from
  `tomlctl::layout`. Every path and the document title are the same as before.

The narrow glimpse run passed 18 tests. The tests in `glimpse/src` that spell the folders out as fixtures were left.
