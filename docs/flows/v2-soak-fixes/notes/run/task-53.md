Status: done — the dotnet runner's tests now quote the Windows temp path they cd into, and all 19 pass

```toml run-note
files_touched = ["tomlctl/src/gate/runner/dotnet.rs"]

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 53"
result = "pass"
```

## What changed

`tomlctl/src/gate/runner/dotnet.rs`, test module only. The runner was right and the tests were wrong.

Before the edit, the reproducer failed 8 of the 19 `gate::runner::dotnet::tests`. They all failed for one reason. The test helper `in_dir` built `cd C:\Users\...\Temp\.tmpX && dotnet test`, with the path unquoted. The command lexer in `gate::runner::parse_command` reads an unquoted backslash as a POSIX escape, which is what bash does with that command too. So the directory became `C:Users...`, `global.json` was never found, and each MTP case fell back to VSTest. The rerun assertions also expected the raw path, but `rerun_text` single-quotes any word that contains a backslash (`shell_word`).

The fix adds a test helper, `cd_word`, which quotes the directory with `shell_word`. `in_dir`, the `sub` directory case and both rerun expectations now use it. As the constraint requires, the absolute path keeps its separators and is not rewritten to forward slashes. On a Unix temp path `shell_word` returns the path unchanged, so those platforms see no change. No runner code changed, and no expectation of runner behaviour changed.

After the edit the task check passes: all 19 tests pass.
