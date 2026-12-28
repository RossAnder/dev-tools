Status: done — `glimpse setup` reloads herdr's config through `Herdr::reload_config`, and the second runner is gone

```toml run-note
files_touched = ["glimpse/src/herdr.rs", "glimpse/src/setup.rs"]

[[provides]]
symbol = "Herdr::reload_config"
path = "glimpse/src/herdr.rs"
use = "ask herdr to reload its config, with the same errors as every other herdr call"
changed = ""

[[provides]]
symbol = "Herdr::exec"
path = "glimpse/src/herdr.rs"
use = "run the herdr CLI"
changed = "a failure with nothing on stderr now reads `herdr exited with <status>` instead of an empty string"

[[reuse]]
need = "run `herdr server reload-config`"
found = "glimpse/src/herdr.rs Herdr::exec"
did = "extended"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 88"
result = "pass"
```

## What changed

`glimpse/src/herdr.rs`: added `Herdr::reload_config`; `Herdr::exec` builds its error through `failure_message`, which falls back to the exit status when herdr's stderr is empty. A test covers that message without spawning a process, so it runs the same on every platform.

`glimpse/src/setup.rs`: `setup` calls `Herdr::from_env().reload_config()`; `reload_herdr` and the `Command` import are gone.

What users see: a rejected reload in `glimpse setup` reports herdr's message rather than its raw JSON, and a herdr that cannot be started is named by its resolved binary (`cannot run <bin>: …`) rather than always `herdr`. Every `Herdr` caller, the hook log included, now gets a cause for a silent failure.
