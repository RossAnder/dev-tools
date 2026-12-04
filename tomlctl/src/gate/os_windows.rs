//! Windows: a gate command runs in a named Job Object created with
//! `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`. The command starts suspended, joins
//! the job, and only then runs, so every process it starts joins the job
//! whatever its parent chain; ending the job ends all of them at once.

use std::ffi::OsStr;
use std::fs;
use std::os::windows::ffi::OsStrExt;
use std::os::windows::io::AsRawHandle;
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::{Child, Command};
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use windows_sys::Win32::Foundation::{
    CloseHandle, ERROR_ALREADY_EXISTS, ERROR_FILE_NOT_FOUND, ERROR_INVALID_PARAMETER,
    ERROR_MORE_DATA, GetLastError, HANDLE, INVALID_HANDLE_VALUE, WAIT_TIMEOUT,
};
use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, TH32CS_SNAPTHREAD, THREADENTRY32, Thread32First, Thread32Next,
};
use windows_sys::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectBasicProcessIdList,
    JobObjectExtendedLimitInformation, OpenJobObjectW, QueryInformationJobObject,
    SetInformationJobObject, TerminateJobObject,
};
use windows_sys::Win32::System::Threading::{
    CREATE_SUSPENDED, OpenProcess, OpenThread, PROCESS_QUERY_LIMITED_INFORMATION,
    PROCESS_SYNCHRONIZE, ResumeThread, THREAD_SUSPEND_RESUME, WaitForSingleObject,
};

use crate::errors::{ErrorKind, tagged_err};

pub(super) const JOB_PREFIX: &str = "tomlctl-gate-";
/// What a pid file's second line names, for messages.
pub(super) const CONTAINER: &str = "job";

// Job access rights, from `Win32::System::SystemServices`, a module far too
// large to enable for two constants.
const JOB_OBJECT_QUERY: u32 = 0x0004;
const JOB_OBJECT_TERMINATE: u32 = 0x0008;

/// The exit code `gate reap` ends a job with, the `128 + SIGKILL` a shell
/// reports for a killed command.
const REAPED_EXIT: u32 = 137;
const TIMED_OUT_EXIT: u32 = 124;
const POLL: Duration = Duration::from_millis(50);

struct Handle(HANDLE);

impl Drop for Handle {
    fn drop(&mut self) {
        // SAFETY: the handle was returned open by a Win32 call and is closed
        // only here.
        unsafe { CloseHandle(self.0) };
    }
}

/// The job the command runs in; dropping it closes the only handle, which
/// ends whatever the command left running.
pub(super) struct Container {
    job: Handle,
}

pub(super) struct Ended {
    pub(super) forced: bool,
    pub(super) survivors: Vec<u32>,
}

fn os_err(what: &str) -> anyhow::Error {
    tagged_err(
        ErrorKind::Other,
        None,
        format!("{what}: {}", std::io::Error::last_os_error()),
    )
}

fn wide(text: &str) -> Vec<u16> {
    OsStr::new(text).encode_wide().chain(Some(0)).collect()
}

pub(super) fn spawn(
    cmd: &mut Command,
    name: &str,
    pid_path: &Path,
    own_pid: u32,
) -> Result<(Child, Container)> {
    let wide_name = wide(name);
    // SAFETY: null security attributes take the defaults; the name is a
    // NUL-terminated UTF-16 buffer that outlives the call.
    let raw = unsafe { CreateJobObjectW(std::ptr::null(), wide_name.as_ptr()) };
    if raw.is_null() {
        return Err(os_err("CreateJobObjectW"));
    }
    // SAFETY: reads the calling thread's last error, set by the call above.
    let existed = unsafe { GetLastError() } == ERROR_ALREADY_EXISTS;
    let job = Handle(raw);
    if existed {
        return Err(tagged_err(
            ErrorKind::Validation,
            None,
            format!(
                "a gate command with this run directory and id is still running in job {name}; end it with `tomlctl gate reap` first"
            ),
        ));
    }
    let mut info = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
    info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
    // SAFETY: `info` is a live struct of the size passed for this class.
    let set = unsafe {
        SetInformationJobObject(
            job.0,
            JobObjectExtendedLimitInformation,
            (&raw const info).cast(),
            size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
        )
    };
    if set == 0 {
        return Err(os_err("SetInformationJobObject"));
    }

    cmd.creation_flags(CREATE_SUSPENDED);
    let mut child = cmd.spawn().map_err(|e| {
        tagged_err(
            ErrorKind::Other,
            None,
            format!("starting the gate command: {e}"),
        )
    })?;
    let container = Container { job };
    // From here the child exists but has run nothing, so any failure ends
    // it before it can start.
    let abandon = |child: &mut Child, container: &Container, err: anyhow::Error| {
        // SAFETY: the job handle is open; terminating an empty job is harmless.
        unsafe { TerminateJobObject(container.job.0, 1) };
        let _ = child.kill();
        let _ = child.wait();
        err
    };
    // SAFETY: both handles are open; the child's is borrowed for the call.
    let assigned =
        unsafe { AssignProcessToJobObject(container.job.0, child.as_raw_handle() as HANDLE) };
    if assigned == 0 {
        let err = os_err("AssignProcessToJobObject");
        return Err(abandon(&mut child, &container, err));
    }
    if let Err(err) = fs::write(pid_path, format!("{own_pid}\n{name}\n"))
        .with_context(|| format!("writing {}", pid_path.display()))
    {
        return Err(abandon(&mut child, &container, err));
    }
    if let Err(err) = resume(child.id()) {
        return Err(abandon(&mut child, &container, err));
    }
    Ok((child, container))
}

/// Resumes the threads of a process created suspended: only its first
/// thread, since a suspended process has run no code to start another.
fn resume(pid: u32) -> Result<()> {
    // SAFETY: a thread snapshot takes no process id and returns a handle or
    // `INVALID_HANDLE_VALUE`.
    let snap = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0) };
    if snap == INVALID_HANDLE_VALUE {
        return Err(os_err("CreateToolhelp32Snapshot"));
    }
    let snap = Handle(snap);
    let mut entry = THREADENTRY32 {
        dwSize: size_of::<THREADENTRY32>() as u32,
        ..Default::default()
    };
    let mut resumed = 0;
    // SAFETY: `entry` is a live THREADENTRY32 with `dwSize` set, as both
    // calls require.
    let mut more = unsafe { Thread32First(snap.0, &mut entry) } != 0;
    while more {
        if entry.th32OwnerProcessID == pid {
            // SAFETY: opens a thread by id; a null return is handled.
            let thread = unsafe { OpenThread(THREAD_SUSPEND_RESUME, 0, entry.th32ThreadID) };
            if thread.is_null() {
                return Err(os_err("OpenThread"));
            }
            let thread = Handle(thread);
            // SAFETY: the handle is open with THREAD_SUSPEND_RESUME.
            if unsafe { ResumeThread(thread.0) } == u32::MAX {
                return Err(os_err("ResumeThread"));
            }
            resumed += 1;
        }
        // SAFETY: as for `Thread32First`.
        more = unsafe { Thread32Next(snap.0, &mut entry) } != 0;
    }
    if resumed == 0 {
        return Err(tagged_err(
            ErrorKind::Other,
            None,
            format!("found no thread of the gate command (pid {pid}) to resume"),
        ));
    }
    Ok(())
}

impl Container {
    /// Ends the job on a timeout. Windows has no graceful step: a console
    /// process ignores the message a non-forced `taskkill` sends.
    pub(super) fn end(&self, _child: &mut Child, _grace: Duration) -> Result<()> {
        // SAFETY: the job handle is open.
        if unsafe { TerminateJobObject(self.job.0, TIMED_OUT_EXIT) } == 0 {
            return Err(os_err("TerminateJobObject"));
        }
        Ok(())
    }

    /// Closing the job ends whatever the command left running.
    pub(super) fn finish(self) {}
}

/// A pid file's second line names a job `gate run` made.
pub(super) fn tag_is_valid(tag: &str) -> bool {
    tag.starts_with(JOB_PREFIX)
}

/// Whether the named job still exists. Anything short of proof that it
/// does not counts as running, so a live run is never overwritten.
pub(super) fn is_running(tag: &str) -> bool {
    let wide_name = wide(tag);
    // SAFETY: the name is a NUL-terminated UTF-16 buffer; a null return is
    // handled.
    let raw = unsafe { OpenJobObjectW(JOB_OBJECT_QUERY, 0, wide_name.as_ptr()) };
    if raw.is_null() {
        // SAFETY: reads the calling thread's last error, set by the call above.
        return unsafe { GetLastError() } != ERROR_FILE_NOT_FOUND;
    }
    drop(Handle(raw));
    true
}

/// Ends the named job; `None` when no such job exists any more.
pub(super) fn end_recorded(tag: &str, grace: Duration) -> Result<Option<Ended>> {
    let wide_name = wide(tag);
    // SAFETY: the name is a NUL-terminated UTF-16 buffer; a null return is
    // handled.
    let raw = unsafe {
        OpenJobObjectW(
            JOB_OBJECT_TERMINATE | JOB_OBJECT_QUERY,
            0,
            wide_name.as_ptr(),
        )
    };
    if raw.is_null() {
        // SAFETY: reads the calling thread's last error, set by the call above.
        if unsafe { GetLastError() } == ERROR_FILE_NOT_FOUND {
            return Ok(None);
        }
        return Err(os_err("OpenJobObjectW"));
    }
    let job = Handle(raw);
    // SAFETY: the job handle is open with JOB_OBJECT_TERMINATE.
    if unsafe { TerminateJobObject(job.0, REAPED_EXIT) } == 0 {
        return Err(os_err("TerminateJobObject"));
    }
    let deadline = Instant::now() + grace;
    let mut survivors = job_pids(&job)?;
    while !survivors.is_empty() && Instant::now() < deadline {
        std::thread::sleep(POLL);
        survivors = job_pids(&job)?;
    }
    Ok(Some(Ended {
        forced: true,
        survivors,
    }))
}

/// The pids still in the job.
fn job_pids(job: &Handle) -> Result<Vec<u32>> {
    #[repr(C)]
    struct IdList {
        _assigned: u32,
        listed: u32,
        ids: [usize; 1024],
    }
    let mut list = IdList {
        _assigned: 0,
        listed: 0,
        ids: [0; 1024],
    };
    // SAFETY: `IdList` has the layout of JOBOBJECT_BASIC_PROCESS_ID_LIST
    // with a longer id array, and the size passed is its own.
    let ok = unsafe {
        QueryInformationJobObject(
            job.0,
            JobObjectBasicProcessIdList,
            (&raw mut list).cast(),
            size_of::<IdList>() as u32,
            std::ptr::null_mut(),
        )
    };
    // SAFETY: reads the calling thread's last error, set by the call above.
    // More processes than the buffer holds still fills it, which is enough
    // to report survivors.
    if ok == 0 && unsafe { GetLastError() } != ERROR_MORE_DATA {
        return Err(os_err("QueryInformationJobObject"));
    }
    let listed = (list.listed as usize).min(list.ids.len());
    Ok(list.ids[..listed].iter().map(|&id| id as u32).collect())
}

/// Whether `pid` names a running process. Anything short of proof that it
/// does not counts as running, so a lock is only removed on that proof.
pub(super) fn pid_alive(pid: u32) -> bool {
    // SAFETY: opens a process by id; a null return is handled.
    let raw = unsafe {
        OpenProcess(
            PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SYNCHRONIZE,
            0,
            pid,
        )
    };
    if raw.is_null() {
        // SAFETY: reads the calling thread's last error, set by the call above.
        return unsafe { GetLastError() } != ERROR_INVALID_PARAMETER;
    }
    let process = Handle(raw);
    // SAFETY: the handle is open with PROCESS_SYNCHRONIZE; a zero wait polls.
    unsafe { WaitForSingleObject(process.0, 0) == WAIT_TIMEOUT }
}
