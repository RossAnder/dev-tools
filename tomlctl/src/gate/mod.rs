//! The `gate` group: machinery a gate run stands on, for the orchestrator and
//! the `verification` agent alike. It takes no slug and reads or writes no
//! flow store; each leaf prints one JSON object.

use anyhow::Result;

use crate::cli::{GateBaseOp, GateOp};

mod base;
#[cfg_attr(windows, path = "os_windows.rs")]
#[cfg_attr(unix, path = "os_unix.rs")]
mod os;
mod reap;
mod run;

pub(crate) fn dispatch(op: GateOp) -> Result<()> {
    match op {
        GateOp::Run(args) => run::run(args),
        GateOp::Reap(args) => reap::reap(args),
        GateOp::Base { op } => match op {
            GateBaseOp::Add(args) => base::add(args),
            GateBaseOp::Remove(args) => base::remove(args),
        },
    }
}
