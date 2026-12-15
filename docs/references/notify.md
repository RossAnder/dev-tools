# notify

## The Windows backend of notify 9.0.0 blocks when idle and reports failed watches and lost notifications

notify 9.0.0's Windows backend waits without a timeout when idle, delivers an Err when a watch fails to read or rearm, and delivers a rescan event when notifications were lost.

- query: notify 9.0.0 src/windows.rs, read in the local cargo registry
- how_verified: read the server loop, completion_rescan_event and handle_event in the crate source; Cargo.lock pins 9.0.0; not run on Windows
- fetched_at: 2026-12-15
- version: notify 9.0.0
- from: harness-consolidation task 110
