//! `BacklogOp` fan-out to the per-verb leaf modules.
//!
//! Every variant is destructured field-by-field with no `..` rest pattern, so
//! a flag added to a variant fails to compile here rather than being silently
//! dropped on the way to its leaf.

use std::path::PathBuf;

use anyhow::Result;

use crate::backlog::focus::FocusOp;
use crate::cli::{BacklogOp, EvidenceOp};
use crate::errors::{ErrorKind, tagged_arg_err};
use crate::io::{read_flag_file, repo_or_cwd_root};

/// Resolve a triage companion given as `--<flag>` or `--<flag>-file`. The
/// file form is read through `read_flag_file`, which drops a leading BOM and
/// one trailing newline.
fn literal_or_file(
    literal: Option<String>,
    file: Option<PathBuf>,
    flag: &str,
) -> Result<Option<String>> {
    let (Some(path), None) = (file, literal.as_ref()) else {
        return Ok(literal);
    };
    read_flag_file(&path, &format!("{flag}-file")).map(Some)
}

pub(crate) fn dispatch(op: BacklogOp) -> Result<()> {
    match op {
        BacklogOp::Add {
            summary,
            kind,
            area,
            tag,
            evidence,
            related,
            context,
            origin,
            flow,
            base_sha,
            auto_base_sha,
            set,
            set_file,
            on_duplicate,
            json,
            dry_run,
            integrity,
        } => crate::backlog::add::dispatch(
            summary,
            kind,
            area,
            tag,
            evidence,
            related,
            context,
            origin,
            flow,
            base_sha,
            auto_base_sha,
            set,
            set_file,
            on_duplicate,
            json,
            dry_run,
            integrity,
        ),
        BacklogOp::AddMany {
            ndjson,
            auto_base_sha,
            on_duplicate,
            dry_run,
            integrity,
        } => crate::backlog::add_many::dispatch(
            ndjson,
            auto_base_sha,
            on_duplicate,
            dry_run,
            integrity,
        ),
        BacklogOp::Check {
            summary,
            ndjson,
            area,
            kind,
            tag,
            evidence,
            integrity,
        } => crate::backlog::check::dispatch(summary, ndjson, area, kind, tag, evidence, integrity),
        BacklogOp::List {
            status,
            kind,
            tag,
            open,
            live,
            area_prefix,
            has_evidence,
            touching,
            need,
            unsorted,
            flow,
            count,
            query,
            integrity,
        } => crate::backlog::query::dispatch_list(
            status,
            kind,
            tag,
            open,
            live,
            area_prefix,
            has_evidence,
            touching,
            need,
            unsorted,
            flow,
            count,
            query,
            integrity,
        ),
        BacklogOp::Show { ids, integrity } => {
            crate::backlog::query::dispatch_show(&ids.into_ids(), integrity)
        }
        BacklogOp::Get { ids, integrity } => {
            crate::backlog::query::dispatch_get(&ids.into_ids(), integrity)
        }
        BacklogOp::Edit {
            id: _,
            context: _,
            context_file: _,
            tags: _,
            add_tag: _,
            remove_tag: _,
            evidence: _,
            add_evidence: _,
            origin: _,
            flow: _,
            base_sha: _,
            tier: _,
            clear_tier: _,
            set: _,
            set_file: _,
            clear: _,
            ndjson: Some(src),
            dry_run,
            integrity,
        } => crate::backlog::edit::dispatch_batch(&src, dry_run, integrity),
        BacklogOp::Edit {
            id,
            context,
            context_file,
            tags,
            add_tag,
            remove_tag,
            evidence,
            add_evidence,
            origin,
            flow,
            base_sha,
            tier,
            clear_tier,
            set,
            set_file,
            clear,
            ndjson: None,
            dry_run,
            integrity,
        } => crate::backlog::edit::dispatch(
            id,
            literal_or_file(context, context_file, "context")?,
            tags,
            add_tag,
            remove_tag,
            evidence,
            add_evidence,
            origin,
            flow,
            base_sha,
            if clear_tier {
                Some(None)
            } else {
                tier.map(|t| Some(t.as_str().to_string()))
            },
            set,
            set_file,
            clear,
            dry_run,
            integrity,
        ),
        // The parser's conflicts leave every flag-form field empty here.
        BacklogOp::Seen {
            id: _,
            summary: _,
            summary_file: _,
            area: _,
            evidence: _,
            tag: _,
            ndjson: Some(src),
            integrity,
        } => crate::backlog::seen::dispatch_batch(&src, integrity),
        BacklogOp::Seen {
            id,
            summary,
            summary_file,
            area,
            evidence,
            tag,
            ndjson: None,
            integrity,
        } => crate::backlog::seen::dispatch(
            id,
            literal_or_file(summary, summary_file, "summary")?,
            area,
            evidence,
            tag,
            integrity,
        ),
        BacklogOp::Next {
            tier,
            fill,
            integrity,
        } => crate::backlog::next::dispatch_next(tier.map(|t| t.as_str()), fill, integrity),
        BacklogOp::Focus {
            ids,
            at,
            remove,
            up,
            down,
            dry_run,
            integrity,
        } => {
            let ids = ids.into_ids();
            let op = if up || down {
                let [id] = <[String; 1]>::try_from(ids).map_err(|_| {
                    tagged_arg_err(
                        ErrorKind::Validation,
                        "ids",
                        "`backlog focus --up` and `--down` take exactly one id",
                    )
                })?;
                FocusOp::Move { id, up }
            } else if remove {
                FocusOp::Remove { ids }
            } else {
                FocusOp::Add { ids, at }
            };
            crate::backlog::focus::run_focus(&repo_or_cwd_root()?, &op, &integrity, dry_run)
        }
        BacklogOp::Relate {
            a,
            to,
            relation,
            integrity,
        } => crate::backlog::relate::dispatch(a, to, relation, integrity),
        // The parser's conflicts leave every flag-form field empty here.
        BacklogOp::Triage {
            ids: _,
            mode: _,
            to: _,
            reason: _,
            reason_file: _,
            resolution: _,
            resolution_file: _,
            rationale: _,
            rationale_file: _,
            external: _,
            allow_closed: _,
            expect_status,
            ndjson: Some(src),
            dry_run,
            integrity,
        } => crate::backlog::triage::dispatch_batch(&src, expect_status, dry_run, integrity),
        BacklogOp::Triage {
            ids,
            mode,
            to,
            reason,
            reason_file,
            resolution,
            resolution_file,
            rationale,
            rationale_file,
            external,
            allow_closed,
            expect_status,
            ndjson: None,
            dry_run: _,
            integrity,
        } => crate::backlog::triage::dispatch(
            ids.into_ids(),
            mode,
            to,
            literal_or_file(reason, reason_file, "reason")?,
            literal_or_file(resolution, resolution_file, "resolution")?,
            literal_or_file(rationale, rationale_file, "rationale")?,
            external,
            allow_closed,
            expect_status,
            integrity,
        ),
        BacklogOp::Reconcile {
            flow,
            apply,
            adopt,
            integrity,
        } => crate::backlog::reconcile::dispatch(flow, apply, adopt, integrity),
        BacklogOp::Cluster {
            by,
            min_size,
            min_shared_tags,
            per_tag,
            all_statuses,
            integrity,
        } => crate::backlog::cluster::dispatch(
            by,
            min_size,
            min_shared_tags,
            per_tag,
            all_statuses,
            integrity,
        ),
        BacklogOp::Compact {
            older_than,
            dry_run,
            integrity,
        } => crate::backlog::compact::dispatch(older_than, dry_run, integrity),
        BacklogOp::Evidence { op } => match op {
            EvidenceOp::Dir {
                id,
                no_create,
                integrity,
            } => crate::backlog::evidence_ops::dispatch_dir(id, no_create, integrity),
            EvidenceOp::Audit {
                strict,
                max_bytes,
                integrity,
            } => crate::backlog::evidence_ops::dispatch_audit(strict, max_bytes, integrity),
        },
    }
}
