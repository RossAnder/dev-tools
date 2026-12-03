# rust-std

## ChildExt::main_thread_handle is stable since Rust 1.100.0

std::os::windows::process::ChildExt::main_thread_handle is stable since Rust 1.100.0, so a crate with an older MSRV cannot call it.

- query: rust std os::windows::process::ChildExt::main_thread_handle stability
- how_verified: read the #[stable(since = "1.100.0")] attribute in the local toolchain's library/std/src/os/windows/process.rs (rustc 1.100.1)
- fetched_at: 2026-12-03
- version: rust 1.100.0
- from: v2-run-loop task 6
