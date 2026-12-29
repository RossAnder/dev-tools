//! The `gate` group: machinery a gate run stands on, for the orchestrator and
//! the `verification` agent alike. It takes no slug and reads or writes no
//! flow store. Each leaf prints one JSON object, save `extract` and `rerun`,
//! which print the text lines the `verification` agent reads.

use anyhow::Result;

use crate::cli::{GateBaseOp, GateOp};

mod base;
mod extract;
#[cfg_attr(windows, path = "os_windows.rs")]
#[cfg_attr(unix, path = "os_unix.rs")]
mod os;
mod reap;
mod run;
pub(crate) mod run_dir;
mod run_list;
pub(crate) mod runner;

// The plan group runs a task's checks through the list runner, and dates a
// premise's verdict by the content digest, warning of what that leaves out.
pub(crate) use run_dir::CommandResult;
pub(crate) use run_list::{RunListOpts, content_digest, outside_content_digest, run_list};

pub(crate) fn dispatch(op: GateOp) -> Result<()> {
    match op {
        GateOp::Run(args) => run::run(args),
        GateOp::RunList(args) => run_list::run_list_verb(args),
        GateOp::Reap(args) => reap::reap(args),
        GateOp::Extract(args) => extract::extract(args),
        GateOp::Rerun(args) => extract::rerun(args),
        GateOp::Base { op } => match op {
            GateBaseOp::Add(args) => base::add(args),
            GateBaseOp::Remove(args) => base::remove(args),
        },
    }
}
