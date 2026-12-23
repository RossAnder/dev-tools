//! dispatch — `fn run()`, the `blocks`/`inputs`/`owners` sub-dispatchers, plus the
//! integrity-opts translators that glue clap types to `IntegrityOpts`. The
//! `items` dispatcher lives in the `items` child and the TOML document
//! writers (`set`, `set-json`) in `doc`. The clap surface lives in
//! `super::types` and the output helpers in `crate::output`.
//!
//! Pure plumbing; no business logic — every `Cmd` / `ItemsOp` / `BlocksOp`
//! arm delegates to `items::` / `blocks::` / `io::` helpers that own the
//! underlying behaviour.

use anyhow::{Context, Result, anyhow};

use super::types::{
    AgentsOp, BlocksOp, Cli, Cmd, ErrorFormat, FEATURES, InputsOp, OwnersOp, ReadIntegrityArgs,
    SUBCOMMANDS, WriteIntegrityArgs,
};

use crate::blocks::blocks_verify;
use crate::convert::{navigate, toml_to_json};
use crate::integrity::{IntegrityOpts, verify_integrity};
use crate::io::{
    read_doc, read_doc_borrowed, read_json_arg, read_json_value_from_arg, read_ndjson_source,
    repo_or_cwd_root, strict_read_check, warn_if_created, with_shared_lock,
};
use crate::items::{parse_ndjson, parse_ndjson_batch, row_err};
use crate::output::{
    OutputOpts, Rows, print_json, print_json_compact, print_json_line, print_raw_value,
    print_report,
};
use crate::query;
use crate::sweep::{self, SweepOptions};

/// Translate the flattened integrity-args structs from a subcommand variant
/// into the module-local `IntegrityOpts` bundle. Kept next to the CLI
/// definition (rather than in `integrity.rs`) so the integrity module stays
/// free of the clap-derived types. Read paths hand us `ReadIntegrityArgs`
/// (only `verify_integrity` matters), write paths hand us
/// `WriteIntegrityArgs` (the full set). Both flow through the same
/// `IntegrityOpts` so every downstream consumer
/// (`maybe_verify_integrity` / `write_toml_with_sidecar`) sees one type.
pub(crate) fn read_integrity_opts(args: &ReadIntegrityArgs) -> IntegrityOpts {
    IntegrityOpts {
        // Read-side paths never write a sidecar; default to true so that if
        // a future refactor funnels the same opts into a writer we don't
        // accidentally suppress the sidecar. `write_toml_with_sidecar` is
        // only reached on write paths, which use `write_integrity_opts`.
        write_sidecar: true,
        verify_on_read: args.verify_integrity,
    }
}

pub(crate) fn write_integrity_opts(args: &WriteIntegrityArgs) -> IntegrityOpts {
    IntegrityOpts {
        write_sidecar: !args.no_write_integrity,
        verify_on_read: args.verify_integrity,
    }
}

/// Emit the canonical success envelope for the `set` / `set-json` write arms
/// and pair it with the `warn_if_created` stderr note. Key order is
/// load-bearing — `serde_json`'s `preserve_order` keeps insertion order, so
/// the emitted order is `ok`→`created`→`path`.
fn write_envelope(file: &std::path::Path, created: bool) -> Result<()> {
    warn_if_created(file, created);
    print_json_compact(&serde_json::json!({
        "ok": true,
        "created": created,
        "path": file.display().to_string(),
    }))
}

/// `navigate_json` that moves the target out of `root` instead of borrowing
/// it, so `get` copies no subtree. Segment rules must stay `navigate`'s: key
/// on an object, `usize` index on an array, `None` on anything else.
fn take_json_path(mut cur: serde_json::Value, path: &str) -> Option<serde_json::Value> {
    use serde_json::Value;
    for seg in path.split('.') {
        cur = match cur {
            Value::Object(mut map) => map.swap_remove(seg)?,
            Value::Array(mut arr) => {
                let idx: usize = seg.parse().ok()?;
                if idx >= arr.len() {
                    return None;
                }
                arr.swap_remove(idx)
            }
            _ => return None,
        };
    }
    Some(cur)
}

/// The borrowed DeTable read unless `verify_on_read` needs `read_doc`'s lock
/// and sidecar check. A borrowed read that fails is redone owned, so a bad
/// file reports the owned parser's error text.
fn read_borrowed_first<T>(
    file: &std::path::Path,
    verify_on_read: bool,
    owned: impl FnOnce() -> Result<T>,
    borrowed: impl FnOnce(serde_json::Value) -> Result<T>,
) -> Result<T> {
    if verify_on_read {
        return owned();
    }
    match read_doc_borrowed(file) {
        Ok(doc) => borrowed(doc),
        Err(_) => owned(),
    }
}

/// The global output options from the parsed root and the argument list it
/// was parsed from, program name first. Empty `--select` and `--omit`
/// segments are kept so `OutputOpts::validate` can refuse them.
fn output_opts(cli: &Cli, args: &[std::ffi::OsString]) -> OutputOpts {
    let out = &cli.output;
    let paths = |list: &Option<String>| {
        list.as_deref()
            .map(|s| s.split(',').map(|p| p.trim().to_string()).collect())
    };
    OutputOpts {
        select: paths(&out.select),
        limit: out.limit,
        lines: out.lines,
        get: out.get.clone(),
        template: out.template.clone(),
        quiet: out.quiet,
        json_errors: cli.error_format == ErrorFormat::Json,
        rows: out.rows.clone(),
        header: out.header,
        max_chars: out.max_chars,
        omit: paths(&out.omit),
        text_view: out.text_view,
        filters: out.filters.to_filters(),
        command: crate::output::command_words(args.iter().skip(1)),
    }
}

/// Top-level dispatch entrypoint, called by the library root's `run` (which
/// the binary's `main` wraps) and `run_with`; all the dispatch/output
/// plumbing lives in a normal module rather than the crate root.
///
/// The `Cli` is parsed once by the caller and threaded in here, with the
/// argument list it was parsed from (program name first) for the `--where*`
/// placement check. A second parse here (a `try_parse()` peek for
/// `--error-format`, then a full `Cli::parse()` on entry) would silently
/// swallow errors on the peek path and risk double `--help` rendering.
pub(crate) fn run(cli: Cli, args: &[std::ffi::OsString]) -> Result<()> {
    let opts = output_opts(&cli, args);
    crate::output::check_where_placement(args.iter().skip(1), &opts.filters)?;
    crate::output::configure(opts)?;
    match cli.cmd {
        Cmd::Parse { file, integrity } => {
            strict_read_check(&file, integrity.strict_read)?;
            let opts = read_integrity_opts(&integrity);
            // The borrowed DeTable parse skips the per-scalar `String` clone
            // `toml::from_str::<TomlValue>` makes.
            let out = read_borrowed_first(
                &file,
                opts.verify_on_read,
                || read_doc(&file, opts, |doc| Ok(toml_to_json(doc))),
                Ok,
            )?;
            print_json(&out)?;
        }
        Cmd::Get {
            file,
            path,
            raw,
            integrity,
        } => {
            strict_read_check(&file, integrity.strict_read)?;
            let opts = read_integrity_opts(&integrity);
            let not_found = |p: &str| {
                anyhow!(
                    "key path `{}` not found (run `tomlctl parse <file>` to inspect the document tree, or `tomlctl get <file>` with no --path to print the whole doc)",
                    p
                )
            };
            let owned = || {
                read_doc(&file, opts, |doc| {
                    Ok(match path.as_deref() {
                        None | Some("") => toml_to_json(doc),
                        Some(p) => toml_to_json(navigate(doc, p).ok_or_else(|| not_found(p))?),
                    })
                })
            };
            let out = read_borrowed_first(&file, opts.verify_on_read, owned, |doc| {
                Ok(match path.as_deref() {
                    None | Some("") => doc,
                    Some(p) => take_json_path(doc, p).ok_or_else(|| not_found(p))?,
                })
            })?;
            if raw {
                // Bare-scalar emit; `emit_raw` refuses an array or table. A
                // missing path never reaches here (surfaced as "key path not
                // found" above), but a non-finite float (`nan`, `inf`) maps to
                // JSON null in `toml_to_json`, which `--raw` rejects.
                print_raw_value(&out, query::RawArrayHint::Get)?;
            } else {
                print_json(&out)?;
            }
        }
        c @ Cmd::Set { .. } => doc::set(c)?,
        c @ Cmd::SetJson { .. } => doc::set_json(c)?,
        Cmd::Validate { file, integrity } => {
            strict_read_check(&file, integrity.strict_read)?;
            let opts = read_integrity_opts(&integrity);
            read_doc(&file, opts, |_doc| Ok(()))?;
            print_json_line(&serde_json::json!({"ok": true}))?;
        }
        Cmd::Items { op } => items::items_dispatch(op)?,
        Cmd::Blocks { op } => blocks_dispatch(op)?,
        Cmd::Flow { op } => crate::flow::dispatch(op)?,
        Cmd::Backlog { op } => crate::backlog::dispatch::dispatch(op)?,
        Cmd::Tasks { op } => crate::tasks::dispatch::dispatch(op)?,
        Cmd::Agents { op } => match op {
            AgentsOp::Record {
                harness,
                payload,
                integrity,
            } => crate::agents::dispatch::dispatch_record(&harness, &payload, &integrity)?,
            AgentsOp::List { slug, integrity } => {
                crate::agents::dispatch::dispatch_list(&slug, &integrity)?
            }
            AgentsOp::Audit {
                transcripts,
                pattern,
                read_path,
                read_prefix,
                gate,
            } => crate::agents::dispatch::dispatch_audit(
                &transcripts,
                &pattern,
                &read_path,
                &read_prefix,
                &gate,
            )?,
            AgentsOp::Guard {
                read_path,
                read_prefix,
            } => crate::agents::dispatch::dispatch_guard(&read_path, &read_prefix)?,
        },
        Cmd::Inputs { op } => inputs_dispatch(op)?,
        Cmd::Owners { op } => owners_dispatch(op)?,
        Cmd::Review { op } => crate::review::dispatch(op)?,
        Cmd::Plan { op } => crate::plan::dispatch::dispatch(op)?,
        Cmd::Gate { op } => crate::gate::dispatch(op)?,
        Cmd::Capture { op } => crate::capture::dispatch(op)?,
        Cmd::Design { op } => crate::design::dispatch(op)?,
        Cmd::Sweep {
            pattern,
            max_file_bytes,
            max_hits,
            exclude,
        } => {
            let root = repo_or_cwd_root()?;
            let mut opts = SweepOptions {
                max_file_bytes,
                max_hits,
                ..SweepOptions::default()
            };
            opts.exclude.extend(exclude);
            let report = sweep::run(&root, &pattern, &opts)?;
            print_report(sweep::report_json(&report), Rows::Field("hits"))?;
        }
        Cmd::Json { op } => {
            // Resolve `--json -` stdin sentinel for `json set` at the CLI
            // boundary, mirroring TOML `set-json` behaviour. Without this,
            // `json::handle_set` receives the literal string `"-"` and fails
            // with `parsing --json value `-`: EOF while parsing a value`.
            // `read_json_arg` honours the STDIN_CONSUMED + TTY + size guards
            // already in force across the TOML write paths.
            let op = match op {
                crate::cli::types::JsonOp::Set {
                    file,
                    path,
                    json,
                    dry_run,
                    integrity,
                } => {
                    let json = read_json_arg(&json).context("parsing --json")?;
                    crate::cli::types::JsonOp::Set {
                        file,
                        path,
                        json,
                        dry_run,
                        integrity,
                    }
                }
                other => other,
            };
            crate::json::dispatch(op)?
        }
        Cmd::Capabilities { require } if !require.is_empty() => {
            let missing: Vec<&str> = require
                .iter()
                .map(|name| name.trim())
                .filter(|name| {
                    !name.is_empty() && !FEATURES.contains(name) && !SUBCOMMANDS.contains(name)
                })
                .collect();
            if !missing.is_empty() {
                return Err(crate::errors::tagged_arg_err(
                    crate::errors::ErrorKind::Validation,
                    "require",
                    format!(
                        "this tomlctl ({}) lacks {}; reinstall it with `cargo xtask install tomlctl` from the dev-tools repo root",
                        env!("CARGO_PKG_VERSION"),
                        missing.join(", ")
                    ),
                ));
            }
            print_json(&serde_json::json!({ "ok": true }))?;
        }
        Cmd::Capabilities { .. } => {
            // Pretty-print matches the rest of the read-path surface
            // (`parse`, `get`, `items list`) — `print_json` is the same
            // helper they use. The `version` string is resolved at compile
            // time via `env!("CARGO_PKG_VERSION")`, so it tracks the
            // Cargo.toml bump automatically on the next rebuild. `FEATURES`
            // and `SUBCOMMANDS` are static consts at module scope — see
            // their docstrings for the drift contract.
            let output = serde_json::json!({
                "version": env!("CARGO_PKG_VERSION"),
                "features": FEATURES,
                "subcommands": SUBCOMMANDS,
                "global_flags": crate::capabilities::build_global_flags(),
                "commands": crate::capabilities::build_agent_context(),
            });
            print_json(&output)?;
        }
    }
    Ok(())
}

fn inputs_dispatch(op: InputsOp) -> Result<()> {
    use crate::inputs;
    let root = repo_or_cwd_root()?;
    let out = match op {
        InputsOp::List {
            pending,
            kind,
            ledger,
            flow,
            scope,
            item,
            integrity,
        } => {
            let path = inputs::path(&root);
            strict_read_check(&path, integrity.strict_read)?;
            let filter = inputs::Filter {
                pending,
                kinds: kind,
                ledger,
                flow,
                scope,
                item,
            };
            // A missing store lists as empty, so there is no sidecar to check.
            // The check and the read share one shared lock so they observe a
            // single (TOML, sidecar) pair.
            let report = if integrity.verify_integrity && path.exists() {
                with_shared_lock(&path, || {
                    verify_integrity(&path)?;
                    inputs::list(&root, &filter)
                })?
            } else {
                inputs::list(&root, &filter)?
            };
            return print_report(report, Rows::Field("inputs"));
        }
        InputsOp::Add { json, integrity } => {
            let record = read_json_value_from_arg(&json).context("parsing --json")?;
            inputs::add(&root, &record, write_integrity_opts(&integrity))?
        }
        InputsOp::Ack { ids, by, integrity } => {
            inputs::ack(&root, &ids, &by, write_integrity_opts(&integrity))?
        }
        InputsOp::Handle {
            ids,
            by,
            note,
            ndjson,
            integrity,
        } => {
            let opts = write_integrity_opts(&integrity);
            match (ndjson, note) {
                (Some(src), _) => {
                    let rows = parse_ndjson(&read_ndjson_source(&src)?)?;
                    inputs::handle_each(&root, &inputs::handle_rows(&rows)?, &by, opts)?
                }
                (None, Some(note)) => inputs::handle(&root, &ids, &by, &note, opts)?,
                (None, None) => unreachable!("clap requires --note without --ndjson"),
            }
        }
        InputsOp::Withdraw { ids, integrity } => {
            inputs::withdraw(&root, &ids, write_integrity_opts(&integrity))?
        }
        InputsOp::Answer {
            question,
            pick,
            text,
            integrity,
        } => inputs::answer(
            &root,
            &question,
            &pick,
            text.as_deref(),
            write_integrity_opts(&integrity),
        )?,
    };
    print_json_compact(&out)
}

fn owners_dispatch(op: OwnersOp) -> Result<()> {
    use crate::concern_owners as owners;
    use crate::errors::{ErrorKind, tagged_arg_err};
    let root = repo_or_cwd_root()?;
    let out = match op {
        OwnersOp::Add {
            json,
            ndjson,
            integrity,
        } => {
            let rows = match (ndjson, json) {
                (Some(src), _) => parse_ndjson_batch(&read_ndjson_source(&src)?)?
                    .iter()
                    .map(|(line, fields)| owners::parse_new(fields).map_err(|e| row_err(*line, e)))
                    .collect::<Result<Vec<_>>>()?,
                (None, Some(json)) => {
                    let refuse = |e: String| tagged_arg_err(ErrorKind::Validation, "json", e);
                    let row = read_json_value_from_arg(&json).context("parsing --json")?;
                    let fields = row.as_object().ok_or_else(|| {
                        refuse(
                            "an owner row must be one JSON object; use --ndjson for several".into(),
                        )
                    })?;
                    vec![owners::parse_new(fields).map_err(refuse)?]
                }
                (None, None) => unreachable!("clap requires --json without --ndjson"),
            };
            let done = owners::append_all(&root, &rows, write_integrity_opts(&integrity))?;
            let (replaced, added): (Vec<_>, Vec<_>) = done.into_iter().partition(|a| a.replaced);
            let ids = |rows: Vec<owners::Appended>| -> Vec<String> {
                rows.into_iter().map(|a| a.id).collect()
            };
            serde_json::json!({
                "ok": true,
                "path": owners::STORE,
                "added": ids(added),
                "replaced": ids(replaced),
            })
        }
        OwnersOp::Remove { ids, integrity } => {
            let removed = owners::remove(&root, &ids, write_integrity_opts(&integrity))?;
            serde_json::json!({"ok": true, "path": owners::STORE, "removed": removed})
        }
        OwnersOp::List {
            touching,
            integrity,
        } => {
            let path = root.join(owners::STORE);
            strict_read_check(&path, integrity.strict_read)?;
            // As for `inputs list`: a missing store has no sidecar to check,
            // and the check and the read share one lock.
            let report = if integrity.verify_integrity && path.exists() {
                with_shared_lock(&path, || {
                    verify_integrity(&path)?;
                    owners::list(&root, &touching)
                })?
            } else {
                owners::list(&root, &touching)?
            };
            return print_report(report, Rows::Field("owners"));
        }
    };
    print_json_compact(&out)
}

fn blocks_dispatch(op: BlocksOp) -> Result<()> {
    match op {
        BlocksOp::Verify { files, block } => {
            let report = blocks_verify(&files, &block)?;
            print_report(report.report, Rows::Field("blocks"))?;
            if !report.ok {
                return Err(crate::invocation::ExitWith(1).into());
            }
        }
    }
    Ok(())
}

mod doc;
mod items;

#[cfg(test)]
mod tests;
