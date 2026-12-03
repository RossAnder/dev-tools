# windows-sys

## Job-object constants, the extended limit struct and ToolHelp live behind specific features

In windows-sys 0.101, JOB_OBJECT_QUERY = 4 and JOB_OBJECT_TERMINATE = 8 live in Win32::System::SystemServices, JOBOBJECT_EXTENDED_LIMIT_INFORMATION is gated on Win32_System_Threading, and the ToolHelp thread snapshot is under Win32_System_Diagnostics_ToolHelp.

- url: https://docs.rs/windows-sys/0.101.0/
- how_verified: read the crate source in the local cargo registry (windows-sys-0.101.0/src/Windows/Win32/System/{SystemServices,JobObjects,Diagnostics/ToolHelp}/mod.rs) and compiled against it
- fetched_at: 2026-12-03
- version: windows-sys 0.101.0
- from: v2-run-loop task 6
