Status: done — `tomlctl gate run` and `tomlctl gate reap` added, with tests, output-option cases and their reference.

```toml run-note
files_touched = [
  "tomlctl/Cargo.toml",
  "tomlctl/src/cli/types/cmd.rs",
  "tomlctl/src/gate/mod.rs",
  "tomlctl/src/gate/base.rs",
  "tomlctl/src/gate/run.rs",
  "tomlctl/src/gate/reap.rs",
  "tomlctl/src/gate/os_windows.rs",
  "tomlctl/src/gate/os_unix.rs",
  "tomlctl/tests/gate_reap.rs",
  "tomlctl/tests/it.rs",
  "tomlctl/tests/output_options.rs",
  "claude/skills/tomlctl/references/gate.md",
]

[[deviations]]
what = "Added the windows-sys feature Win32_System_Diagnostics_ToolHelp beside Win32_System_JobObjects, and resumed the suspended child by snapshotting its threads"
why = "std's Child exposes no main-thread handle before Rust 1.100 (ChildExt::main_thread_handle is stable since 1.100.0), and the crate's rust-version is 1.98. The other options were raising the MSRV, calling the undocumented NtResumeProcess, or calling CreateProcessW by hand and re-implementing std's argument quoting. The ToolHelp feature adds no crate."
means = "add Win32_System_JobObjects (and any Threading or Security items the job calls need)"

[[deviations]]
what = "gate run prints a one-line JSON report after the command's own output: {id, exit, duration_s, timed_out}"
why = "The design gives no report for gate run. The gate group's rule is one JSON object per leaf, and the output-options test needs one for each leaf. The command's stdout passes through unchanged ahead of the report."
means = "design/gate.md#gate-run"

[[deviations]]
what = "Smaller choices the spec leaves open: a missing run dir for gate reap has nothing to reap (not an error); gate run makes the run dir; relative --run-dir and --lock paths resolve from the repo root, as gate base --at does; a job ended by reap exits 137; .reaped is not written while survivors remain, so a later reap retries; on POSIX gate run SIGKILLs what is left in the session once the command exits, to match job close on Windows; on POSIX the child writes the pid file itself between setsid and exec; an existing job of the same name is refused; a spawn failure writes EXIT=127"
why = "Each choice keeps the verbs consistent with gate base and makes a stop always safe to run. Each is easy to undo and changes nothing a user sees."
means = "design/gate.md#gate-run and #gate-reap"

[[deviations]]
what = "output_options.rs: run() now puts the option flags ahead of a literal `--` in a case's argv, and snapshot() masks the run-dir hash in gate job names"
why = "Otherwise `--lines`, `--select` and the other options would land in the wrapped command's argv. Each isolated copy of the fixture also has its own run-dir path, so the job name in c1.pid differs from copy to copy."
means = ""

[[checks]]
command = "cargo clippy --manifest-path tomlctl/Cargo.toml --all-targets"
result = "pass"

[[checks]]
command = "rustfmt --edition 2024 --check (each edited leaf .rs file; stdin form for gate/mod.rs and tests/it.rs)"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-tests=fail -E 'test(/^gate_reap::/)'"
result = "not-run"

[[sources]]
url = "https://docs.rs/windows-sys/0.101.0/"
query = ""
claim = "In windows-sys 0.101, JOB_OBJECT_QUERY = 4 and JOB_OBJECT_TERMINATE = 8 live in Win32::System::SystemServices, JOBOBJECT_EXTENDED_LIMIT_INFORMATION is gated on Win32_System_Threading, and the ToolHelp thread snapshot is under Win32_System_Diagnostics_ToolHelp"
how_verified = "read the crate source in the local cargo registry (windows-sys-0.101.0/src/Windows/Win32/System/{SystemServices,JobObjects,Diagnostics/ToolHelp}/mod.rs) and compiled against it"
fetched_at = 2026-12-03
version = "windows-sys 0.101.0"

[[sources]]
url = ""
query = "rust std os::windows::process::ChildExt::main_thread_handle stability"
claim = "ChildExt::main_thread_handle is stable since Rust 1.100.0"
how_verified = "read the #[stable(since = \"1.100.0\")] attribute in the local toolchain's library/std/src/os/windows/process.rs (rustc 1.100.1)"
fetched_at = 2026-12-03
version = "rust 1.100.0"
```

## What changed

- `tomlctl/Cargo.toml`: adds the windows-sys features `Win32_System_JobObjects` and `Win32_System_Diagnostics_ToolHelp`. No crate was added.
- `tomlctl/src/cli/types/cmd.rs`: adds the `GateOp::Run` and `GateOp::Reap` leaves with their argument structs. `gate run` takes its command after `--`, using clap's `last = true`; `--timeout-s` must be at least 1, and `--grace-ms` defaults to 5000.
- `tomlctl/src/gate/run.rs`: the `gate run` verb. It checks the id, makes the run dir and names the job `tomlctl-gate-<16 hex of sha256 of the canonical run dir>-<id>`. It removes any stale `.exit` or `.reaped` for the id, spawns the command through the OS layer, and polls for the timeout. It writes `EXIT=<code> DUR=<s>`, prints the report, and exits with the command's code (124 on a timeout).
- `tomlctl/src/gate/os_windows.rs`: the Windows side.
  - Launch: creates the named job with KILL_ON_JOB_CLOSE, refusing one that already exists. Spawns the child `CREATE_SUSPENDED`, assigns it to the job, writes the `.pid`, then resumes it. If any step fails, the job is terminated before the command has run.
  - Reap: opens the job by name (a missing job means `None`) and calls TerminateJobObject. It then polls the job's process list until it is empty or the grace period ends; whatever is still listed is a survivor.
  - Lock holders: `pid_alive` counts a pid as dead only when OpenProcess fails with ERROR_INVALID_PARAMETER, or when the process handle is already signalled.
- `tomlctl/src/gate/os_unix.rs`: the POSIX side. `setsid` and the `.pid` write run in `pre_exec` and allocate nothing. The session is signalled as the process group `-sid`, plus each member `/proc` lists on Linux. Reap sends SIGTERM, waits for the grace period, then sends SIGKILL; a session of init or of the reaper itself is never signalled.
- `tomlctl/src/gate/reap.rs`: the `gate reap` verb. It reads each pending `<id>.pid`, checks its second line before ending anything, writes `.reaped` once the job or session is fully ended, and then clears the declared locks. The lock reasons are `holder-dead`, `holder-alive`, `no-pid` and `absent`. It exits 1 when there are survivors. A unit test covers `first_integer`.
- `tomlctl/src/gate/mod.rs`, `base.rs`: wire the new modules, choosing the OS file by `cfg_attr(path)`. `main_root`, `resolve_at` and `shown` become `pub(super)`.
- `tomlctl/tests/gate_reap.rs`, registered in `tests/it.rs`. Every tomlctl call runs as a real process, with output going to files and a 60 s bound that kills it on expiry. The tests:
  - exit code and both files;
  - timeout gives 124 and no child is left;
  - on Windows, a Git Bash `ping` is gone after reap, both directly and after the launching bash has exited, with a second reap reading nothing; these are skipped when no MSYS bash is on PATH;
  - the POSIX versions of the same;
  - only a declared lock with a dead holder is removed.
- `tomlctl/tests/output_options.rs`: cases for `gate run` (wrapping `git check-ref-format refs/heads/main`, which is silent) and `gate reap`, plus the splice and mask described in the deviations.
- `claude/skills/tomlctl/references/gate.md`: sections for both leaves, with their flags, behaviour, report keys and exit codes.

## Not verified here

- The accept check (`gate_reap::` under nextest) is the gate's to run, so I did not run it. Before writing the Windows tests I checked their shell assumptions by hand in Git Bash: `/proc/$!/winpid` gives PING.EXE's Windows pid, and a backgrounded native ping outlives the inner bash that launched it.
- `os_unix.rs` was not compiled. This host has only the `x86_64-pc-windows-msvc` target, so clippy checked the Windows path only. I read the POSIX file by eye against libc's signatures; the gate's own platform is Windows.
