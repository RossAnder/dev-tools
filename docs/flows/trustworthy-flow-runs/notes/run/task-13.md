Status: done — pinned gate_runner fixtures to LF in .gitattributes

```toml run-note
files_touched = [".gitattributes"]

[[checks]]
command = "tomlctl plan task-check --slug trustworthy-flow-runs --task 13"
result = "pass"
```

## What changed
.gitattributes: added `tomlctl/tests/fixtures/gate_runner/** text=auto eol=lf` after the xtask fixtures rule.
