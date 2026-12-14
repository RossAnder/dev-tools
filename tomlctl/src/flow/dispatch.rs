//! Central FlowOp dispatch. Each variant delegates to its leaf module's
//! `dispatch` fn.

use anyhow::Result;

use crate::cli::FlowOp;

pub(crate) fn dispatch(op: FlowOp) -> Result<()> {
    match op {
        FlowOp::Active { op } => crate::flow::active::dispatch(op),
        FlowOp::Resolve {
            flow,
            path,
            branch,
            integrity,
        } => crate::flow::resolve::dispatch(flow, path, branch, integrity),
        FlowOp::Doctor {
            slug,
            fix,
            _json: _,
            dry_run,
            integrity,
        } => crate::flow::doctor::dispatch(slug, fix, dry_run, integrity),
        FlowOp::List {
            status,
            branch,
            active_only,
            integrity,
        } => crate::flow::list::dispatch(status, branch, active_only, integrity),
        FlowOp::Tracking { set, untrack } => crate::flow::tracking::dispatch(set, untrack),
    }
}
