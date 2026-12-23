Status: done — both modes of render.sh share one function per common step, and self-test.sh reads and matches a page's expected list in one function

```toml run-note
files_touched = ["claude/skills/ui-capture/scripts/render.sh", "claude/skills/ui-capture/fixtures/self-test.sh"]

[[deviations]]
what = "The exit trap removes every file carrying the run's own prefix beside the page, with the paths shell-quoted, instead of a list of names"
why = "One trap serves both modes, though render makes two more copies than drive. An unquoted form exited 2 on a page path holding an apostrophe; quoting keeps exit 0 and also removes the copies the earlier trap left behind there. The alternative, a list passed by each mode, repeats the names."
means = "none; a choice the spec left open"

[[deviations]]
what = "The self-test's failure lines now name the report and the list in one form for both files"
why = "One matcher prints for both. The constraint on messages covers render.sh only."
means = "none; a choice the spec left open"

[[tangential]]
kind = "defect"
area = "claude/skills/ui-capture/scripts/render.sh"
summary = "A page named host.html cannot be captured: the run fails with 'the geometry probe returned nothing'"
why = "Its working copy gets the same name as the host page written beside it, so one overwrites the other. Seen before and after this change."
proposal = "Give the page's working copy a name part of its own in open_page, such as <prefix>-page-<name>"

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 38"
result = "pass"

[[checks]]
command = "bash claude/skills/ui-capture/scripts/render.sh --self-test"
result = "pass"
```

## What changed

- `render.sh`: `parse_size`, `open_page` (browser, working copies, exit trap), `load_page` (the framed load
  and the page's own error), `dumped` (now decodes as well), `need_viewport` and `die_with_log` hold the steps
  `drive` and `render` each wrote out. Wording that differs is an argument. `host_html` takes a page path and
  does the URL escaping both its callers did.
- `self-test.sh`: `compare <geometry|capture> <page> <report>` replaces the two compare functions. Geometry
  entries are compared whole and capture entries by the start of their text.

## How it was compared

The earlier render.sh and this one were run over the same cases: bad usage, a missing browser, real renders
and drives, a page that throws, an unusable existing report, and stand-in browsers that write no screenshot,
no DOM, a wrong viewport or no viewport. Printed lines, exit codes, output files, both JSON reports and the PNG
checksums were identical. This comparison ran again after the trap was quoted. `--help` matched as well.
`--self-test` was run once, before the trap was quoted.

The matcher was also run alone on small lists: `#a` does not pass for `#ab` in either report, a missing or extra
entry fails, and a page with no geometry list fails.

## Left written twice

- The three lines that close the page's script and append the driver: a shared function with its two calls is
  longer than the two copies.
- The one-line check that the HTML file exists, which each mode makes at a different point in its order of
  errors.
- The few lines `driver_js` and `drive_js` have in common (wait for load, clean an error's text, read the
  viewport). Sharing them needs a third script put into the page, longer than what it saves.
