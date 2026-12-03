Status: done — verification agent launches every command through tomlctl gate run, reaps after a timeout, tests keep_going first and parses MTP and VSTest output

```toml run-note
files_touched = ["claude/agents/verification.md"]

[[deviations]]
what = "Step 0 prints an SH= line, the shell's full path (cygpath -m on MSYS), and every gate run launches that path rather than a bare bash; the TIMEOUT_BIN probe and <T> are gone"
why = "On Windows, tomlctl gate run started a bare `bash` that resolved to System32's WSL bash.exe, which could not read the C:/ run directory (probed: EXIT=127, 'No such file or directory'); gate run enforces the budget itself, so no timeout binary is needed"
means = "launch every command through tomlctl gate run with the command's timeout"

[[deviations]]
what = "The Step 1a foreground launch wraps tomlctl gate run in `bash -c '...'`, as the detached Step 1b launch already does"
why = "The guidance lint (cli::dispatch::tests::lint::guidance_lint) flags any tomlctl command carrying 2>&1, and the log has to capture the command's stderr"
means = "launch every command through tomlctl gate run with the command's timeout"

[[deviations]]
what = "The MTP and VSTest failed-id patterns run only when that runner's summary line is in the log"
why = "The constraint says behaviour for the runners it already parses is unchanged; gating keeps a lowercase `failed ...` or an indented `Failed ... [..]` line from another runner out of its ids. The old and new extract.sh were diffed over nextest, libtest, vitest, bun, go and pytest samples and printed the same output"
means = "extract.sh patterns from notes/verification-preflight.md"

[[tangential]]
kind = "question"
area = "claude/agents/verification.md"
summary = "{ids_each:--filter-method} with an xUnit v3 theory id such as `Ns.Calc.Adds(a: 1)` is unverified against a real Microsoft.Testing.Platform run"
why = "D33's revisit-if: a refused filter would turn every dotnet narrow rerun into a fail"

[[checks]]
command = "grep -q 'Test run summary' claude/agents/verification.md"
result = "pass"

[[checks]]
command = "grep -q 'tomlctl gate reap' claude/agents/verification.md"
result = "pass"

[[checks]]
command = "extract.sh MTP and VSTest fixture check (accept 3)"
result = "pass"

[[checks]]
command = "grep -q 'tomlctl gate run' claude/agents/verification.md && grep -E '^\\*\\*Step 5' claude/agents/verification.md | grep -q keep_going"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"
```

## What changed

`claude/agents/verification.md`:

- Frontmatter, Step 5 and the skip rule under Hard rules now test `keep_going` first. Step 5's heading line names it.
- Input: `rerun:` documents `{ids_each:<flag>}`; a new repeatable `lock: <path>` option line; a dotnet example. The rerun-form paragraph gives MTP dotnet `dotnet test <same args> {ids_each:--filter-method}`; a VSTest dotnet run gets no `rerun:` and is rerun whole by the caller.
- extract.sh: MTP summary (`Test run summary:` plus its indented total, failed, succeeded and skipped lines); VSTest summary (`(Passed|Failed)! +- Failed:`); `PASSED_ANY` also on `succeeded: [1-9]`; MTP and VSTest failed ids, each read only when its summary is present. MTP ids keep their theory arguments, since only the trailing duration is stripped.
- Step 1: both launches run `tomlctl gate run --run-dir <D> --id cN --timeout-s <B> -q -- <SH> <D>/cN.sh`, which writes `cN.pid` and `cN.exit` itself. The MSYS `ps`/`taskkill` recipe and the POSIX `pkill` note are gone.
- Step 3: a new "Reap after a timeout" paragraph. After a `cN`, `cNt` or `cNr` run with no `EXIT=` line or `EXIT=124`, it runs `tomlctl gate reap --run-dir '<D>'` with one `--lock` per `lock:` line. Step 3.4.2 documents the `{ids_each:<flag>}` substitution.
- Hard rule "Write nothing outside `<D>`" now has one exception: the lock files `gate reap` removes.

The behaviour was probed on this machine: a foreground `gate run` with `-q` (pass, fail, timeout to `EXIT=124`), a detached launch that survived the end of its Bash call, and a `gate reap` that ended a running job and removed a lock whose holder was dead.
