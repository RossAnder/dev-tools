Status: done — Python::report_ids maps pytest JUnit cases (xunit1 and xunit2) to node ids relative to the gate's start directory

```toml run-note
files_touched = ["tomlctl/src/gate/runner/python.rs", "tomlctl/tests/fixtures/gate_runner/report/pytest-junit.xml"]

[[deviations]]
what = "A case with an empty classname, which is how pytest writes a collection error, maps to the module path alone (tests/test_c.py), the same id the console's ERROR line gives"
why = "pytest's mangle_test_address puts the module's dotted path in name when the node id has no '::'. Mapping it keeps a collection error among the failed ids instead of dropping it. The detail did not cover this case"
means = "detail: file attribute or longest classname prefix, then ::<name>"

[[deviations]]
what = "The search order is longest classname prefix first, and for each prefix root first and then each ancestor outward. A module outside root becomes a ../ path, as the console prints it"
why = "This is one reading of the detail's wording. It matches pytest's cwd_relative_nodeid output for tests outside the start directory (notes/runner-ids.md answer 3)"
means = ""

[[checks]]
command = "tomlctl plan task-check --slug trustworthy-flow-runs --task 7"
result = "pass"
```

## What changed

- `tomlctl/src/gate/runner/python.rs`:
  - New `Python::report_ids`. Each JUnit case maps through a new `junit_node_id`, giving passed ids (less any that also failed) and failed ids. Skipped cases are in neither list.
  - With a `file` attribute (xunit1), the classes are the classname less the file's own dotted form, and the file is resolved under root or the nearest ancestor where it exists.
  - Without one (xunit2), the longest classname prefix whose `.py` exists under root or an ancestor is the module, and the rest are classes. The name, with its parametrisation, is appended unsplit.
  - `find_module` makes the module path relative to root, using `../` when the module lies outside root. It is component-based, so no canonicalisation and no strip of an absolute prefix.
  - Not mapped, as the detail says: dotted directory names and `--junit-prefix` cases, and any case whose module file cannot be found.
  - Test `junit_cases_map_to_node_ids` builds a temporary rootdir `proj/` with root `proj/pkg`.
- `tomlctl/tests/fixtures/gate_runner/report/pytest-junit.xml` (new):
  - an xunit1 suite: a class case `test_p[a.b]` and a failure
  - an xunit2 suite: a class case `test_q[x.y]`, a setup error, a skip, a module outside root, a collection error, and a dotted-directory case that stays unmapped.

The uncommitted ERROR and subdir changes already in python.rs are task 6's work and were left as they were.
