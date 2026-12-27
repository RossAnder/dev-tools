//! `PlanOp` fan-out to the verb modules, one entry point per verb. Each verb
//! receives its parsed arguments and resolves the stores it needs from `--slug`:
//! a verb may touch `plan.toml`, `tasks.toml`, `brief.md` or `context.toml`.

use anyhow::Result;

use super::{
    approve, check, checkpoint, close, critique, drift, drop, duplicates, emit, gate, milestone,
    next, open, page, probes, progress, records, request, run_duplicates, run_look, run_notes,
    run_report, run_visual, stage, surface, task_check, view,
};
use crate::cli::{
    PlanHandoverOp, PlanMilestoneOp, PlanOp, PlanRequestOp, PlanRunAbandonArgs, PlanRunOp,
    PlanSurfaceOp,
};

pub(crate) fn dispatch(op: PlanOp) -> Result<()> {
    match op {
        PlanOp::Open(args) => open::run(args),
        PlanOp::Decide(args) => records::decide(args),
        PlanOp::Contract(args) => records::contract(args),
        PlanOp::Handover { op } => match op {
            PlanHandoverOp::Set(args) => records::handover_set(args),
            PlanHandoverOp::Done(args) => records::handover_done(args),
            PlanHandoverOp::Reopen(args) => records::handover_reopen(args),
        },
        PlanOp::Request { op } => match op {
            PlanRequestOp::Add(args) => request::add(args),
            PlanRequestOp::Rule(args) => request::rule(args),
            PlanRequestOp::List(args) => request::list(args),
            PlanRequestOp::Applied(args) => request::applied(args),
        },
        PlanOp::Run { op } => match op {
            PlanRunOp::Start(args) => records::run_start(args),
            PlanRunOp::Finish(args) => records::run_finish(args),
            PlanRunOp::Abandon(PlanRunAbandonArgs {
                target,
                step,
                reason,
                integrity,
            }) => records::run_abandon(&target.slug, &step, &reason, &integrity),
            PlanRunOp::Skip(args) => records::run_skip(args),
            PlanRunOp::Notes(args) => run_notes::run(args),
            PlanRunOp::Gate(args) => gate::record::run(args),
            PlanRunOp::Report(args) => run_report::run(args),
            PlanRunOp::Visual(args) => run_visual::run(args),
            PlanRunOp::Look(args) => run_look::run(args),
            PlanRunOp::Duplicates(args) => run_duplicates::run(args),
        },
        PlanOp::Milestone { op } => match op {
            PlanMilestoneOp::Add(args) => milestone::add(args),
            PlanMilestoneOp::Update(args) => milestone::update(args),
            PlanMilestoneOp::Drop(args) => drop::run(args),
        },
        PlanOp::Surface { op } => match op {
            PlanSurfaceOp::Set(args) => surface::set(args),
            PlanSurfaceOp::List(args) => surface::list(args),
            PlanSurfaceOp::Remove(args) => surface::remove(args),
        },
        PlanOp::Critique { op } => critique::dispatch(op),
        PlanOp::Page(args) => page::run(args),
        PlanOp::Check(args) => check::run(args),
        PlanOp::View(args) => view::run(args),
        PlanOp::TaskCheck(args) => task_check::run(args),
        PlanOp::Probes(args) => probes::run(args),
        PlanOp::Stage(args) => stage::run(args),
        PlanOp::Next(args) => next::run(args),
        PlanOp::Checkpoint(args) => checkpoint::run(args),
        PlanOp::Duplicates(args) => duplicates::run(args),
        PlanOp::Progress(args) => progress::progress(args),
        PlanOp::Drain(args) => progress::drain(args),
        PlanOp::Gate(args) => approve::gate(args),
        PlanOp::Approve(args) => approve::approve(args),
        PlanOp::Close(args) => close::run(args),
        PlanOp::Drift(args) => drift::run(args),
        PlanOp::Emit { op } => emit::dispatch(op),
    }
}
