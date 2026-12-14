//! The `items` verb group's dispatcher: the generic array readers `list` and
//! `get`, delegating to `crate::items` / `crate::io` for the work and printing
//! through `crate::output`.

use anyhow::Result;

use crate::cli::types::{ItemsOp, LegacyShortcuts};
use crate::io::{read_doc, read_doc_either, strict_read_check};
use crate::items::{items_get_from, items_get_from_json};
use crate::output::{print_one_or_rows, print_query_list};
use crate::query::Query;

use super::read_integrity_opts;

/// The ledger text fields `items list --grep` searches when no `--grep-field`
/// is given.
const LEDGER_GREP_FIELDS: &[&str] = &["summary", "description", "file", "symbol"];

pub(super) fn items_dispatch(op: ItemsOp) -> Result<()> {
    match op {
        ItemsOp::List {
            file,
            status,
            category,
            newer_than,
            file_filter,
            count,
            array,
            query,
            integrity,
        } => {
            strict_read_check(&file, integrity.strict_read)?;
            let opts = read_integrity_opts(&integrity);
            let legacy = LegacyShortcuts {
                status: &status,
                category: &category,
                file: &file_filter,
                newer_than: &newer_than,
                count,
            };
            let mut input = query.to_query_input(&legacy, crate::output::opts());
            input.default_grep_fields = LEDGER_GREP_FIELDS;
            let q = Query::from_query_input(&input)?;
            read_doc(&file, opts, |doc| print_query_list(doc, &array, &q))?;
        }
        ItemsOp::Get {
            file,
            ids,
            array,
            integrity,
        } => {
            strict_read_check(&file, integrity.strict_read)?;
            let opts = read_integrity_opts(&integrity);
            let mut seen = std::collections::BTreeSet::new();
            let ids: Vec<String> = ids
                .into_ids()
                .into_iter()
                .filter(|id| seen.insert(id.clone()))
                .collect();
            let rows = read_doc_either(
                &file,
                opts,
                |doc| {
                    ids.iter()
                        .map(|id| items_get_from(doc, &array, id))
                        .collect::<Result<Vec<_>>>()
                },
                |doc| {
                    ids.iter()
                        .map(|id| items_get_from_json(doc, &array, id))
                        .collect::<Result<Vec<_>>>()
                },
            )?;
            print_one_or_rows(rows)?;
        }
    }
    Ok(())
}
