//! JSON-document `get`/`set`/`unset` on a dotted path. Sibling of the
//! TOML side's `get` / `set` / `set-json`, scoped to JSON files (e.g.
//! `.claude/settings.json`).
//!
//! Mirrors the TOML pipeline byte-for-byte where it can:
//!   - Containment guard via `io::guard_write_path` (write paths only).
//!   - Exclusive lock around the read+mutate+write critical section.
//!   - In-lock pre-persist `recheck_claude_containment` for TOCTOU narrowing.
//!   - Atomic-replace tempfile via `io::atomic_write`.
//!   - Sidecar refresh via `integrity::refresh_sidecar`, **except**
//!     for `**/settings.json` where Claude Code is a co-writer — its
//!     `/config` writes bypass tomlctl, so a sidecar would drift after every
//!     UI flip and downstream `--verify-integrity` reads would fail forever.
//!     The skip is path-name-keyed so a project's own `settings.json`
//!     under `.claude/flows/<slug>/...` is also exempt.
//!
//! JSON writers refuse a `.toml` target (`kind=validation`); the symmetric
//! TOML-side refusal lives in
//! `cli::dispatch::doc::refuse_json_extension_for_toml_writers`.

use crate::io::advise;
use anyhow::{Context, Result, bail};
use serde_json::Value as JsonValue;
use std::fs;
use std::path::Path;

use crate::cli::{
    JsonOp, ReadIntegrityArgs, WriteIntegrityArgs, read_integrity_opts, write_integrity_opts,
};
use crate::convert::{navigate_json, path_not_found};
use crate::errors::{ErrorKind, tagged_err};
use crate::integrity::{maybe_verify_integrity, refresh_sidecar};
use crate::io::{
    atomic_write, guard_write_path, is_not_found, read_json_value_from_arg,
    recheck_claude_containment, strict_read_check, verify_before_write, with_exclusive_lock,
    with_shared_lock,
};
use crate::output::{print_json, print_json_compact};

pub(crate) fn dispatch(op: JsonOp) -> Result<()> {
    match op {
        JsonOp::Get {
            file,
            path,
            raw,
            json: json_flag,
            integrity,
        } => handle_get(&file, &path, raw, json_flag, integrity),
        JsonOp::Set {
            file,
            path,
            json,
            dry_run,
            integrity,
        } => handle_set(&file, &path, &json, dry_run, integrity),
        JsonOp::Unset {
            file,
            path,
            dry_run,
            integrity,
        } => handle_unset(&file, &path, dry_run, integrity),
    }
}

/// JSON writers refuse `.toml` targets. The symmetric half (TOML writers
/// refuse `.json`) lives in
/// `cli::dispatch::doc::refuse_json_extension_for_toml_writers`.
fn refuse_toml_extension(file: &Path) -> Result<()> {
    if file
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("toml"))
    {
        return Err(tagged_err(
            ErrorKind::Validation,
            Some(file.to_path_buf()),
            format!(
                "tomlctl json operations refuse .toml targets — use `tomlctl set {} ...` (or `tomlctl set-json` / `tomlctl items ...`) for TOML files",
                file.display()
            ),
        ));
    }
    Ok(())
}

/// Writes to any `**/settings.json` skip the sidecar refresh because
/// Claude Code itself is a co-writer (its `/config` UI rewrites the file
/// without going through tomlctl, so any sidecar we emit would be stale on
/// the next read). The check is path-name-keyed rather than directory-keyed
/// so a per-flow `settings.json` is also exempt.
fn should_skip_sidecar(file: &Path) -> bool {
    file.file_name().is_some_and(|n| n == "settings.json")
}

/// JSON-side dotted-path write. Mirrors `convert::set_at_path` for TOML.
/// Auto-vivifies missing intermediate objects. The final segment overwrites
/// (or inserts if missing). Array-index segments must point at an existing
/// slot — auto-vivify of array slots is not supported, matching the TOML
/// side.
fn set_at_path_json(root: &mut JsonValue, path: &str, value: JsonValue) -> Result<()> {
    let parts: Vec<&str> = path.split('.').collect();
    let Some((last, parents)) = parts.split_last() else {
        bail!(
            "empty key path; path must be a non-empty `.`-separated dotted path (e.g. `permissions.allow`)"
        );
    };

    // Walk parents, auto-vivifying missing object segments.
    let mut cur: &mut JsonValue = root;
    for p in parents {
        if cur.is_array() {
            let idx: usize = p.parse().with_context(|| {
                format!(
                    "path segment `{}` is not a valid array index (must be a non-negative integer; e.g. `items.0.id`)",
                    p
                )
            })?;
            cur = cur
                .as_array_mut()
                .and_then(|arr| arr.get_mut(idx))
                .ok_or_else(|| {
                    anyhow::anyhow!(
                        "array index `{}` out of bounds (use `tomlctl json get <file> <parent>` to inspect array length first)",
                        idx
                    )
                })?;
            continue;
        }
        // Auto-vivify a missing or non-object segment as a fresh object.
        // `as_object_mut().is_none()` covers null / scalar / array (but
        // we've already split on array above), so clobbering here is the
        // documented semantics: the user asked for an object path.
        if !cur.is_object() {
            *cur = JsonValue::Object(serde_json::Map::new());
        }
        let map = cur.as_object_mut().expect("just-set object");
        cur = map
            .entry(p.to_string())
            .or_insert_with(|| JsonValue::Object(serde_json::Map::new()));
    }

    // Final segment: insert into the parent object/array.
    if cur.is_array() {
        let idx: usize = last.parse().with_context(|| {
            format!(
                "final path segment `{}` is not a valid array index (must be a non-negative integer; e.g. `items.0`)",
                last
            )
        })?;
        let arr = cur
            .as_array_mut()
            .ok_or_else(|| anyhow::anyhow!("array lost during traversal"))?;
        if idx >= arr.len() {
            bail!("array index `{}` out of bounds (len {})", idx, arr.len());
        }
        arr[idx] = value;
        return Ok(());
    }
    if !cur.is_object() {
        *cur = JsonValue::Object(serde_json::Map::new());
    }
    let map = cur
        .as_object_mut()
        .ok_or_else(|| anyhow::anyhow!("target parent is not an object"))?;
    map.insert((*last).to_string(), value);
    Ok(())
}

/// JSON-side dotted-path delete. Returns `true` if a value was actually
/// removed, `false` if the leaf was already absent (no-op semantics —
/// `unset` of a missing key is a successful no-op, mirroring `rm -f`).
fn unset_at_path_json(root: &mut JsonValue, path: &str) -> Result<bool> {
    let parts: Vec<&str> = path.split('.').collect();
    let Some((last, parents)) = parts.split_last() else {
        bail!(
            "empty key path; path must be a non-empty `.`-separated dotted path (e.g. `permissions.allow`)"
        );
    };

    let mut cur: &mut JsonValue = root;
    for p in parents {
        match cur {
            JsonValue::Object(map) => {
                let Some(next) = map.get_mut(*p) else {
                    return Ok(false);
                };
                cur = next;
            }
            JsonValue::Array(arr) => {
                let idx: usize = match p.parse() {
                    Ok(n) => n,
                    Err(_) => return Ok(false),
                };
                let Some(next) = arr.get_mut(idx) else {
                    return Ok(false);
                };
                cur = next;
            }
            _ => return Ok(false),
        }
    }
    match cur {
        JsonValue::Object(map) => Ok(map.shift_remove(*last).is_some()),
        JsonValue::Array(arr) => {
            let Ok(idx) = last.parse::<usize>() else {
                return Ok(false);
            };
            if idx >= arr.len() {
                return Ok(false);
            }
            arr.remove(idx);
            Ok(true)
        }
        _ => Ok(false),
    }
}

/// Read a JSON file off disk. Mirrors `io::read_toml`'s NotFound + Parse
/// tagging contract so the JSON envelope shape is consistent across the
/// TOML and JSON CLIs.
fn read_json_file(file: &Path) -> Result<JsonValue> {
    let s = match fs::read_to_string(file) {
        Ok(s) => s,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Err(tagged_err(
                ErrorKind::NotFound,
                Some(file.to_path_buf()),
                format!("reading {}: {}", file.display(), e),
            ));
        }
        Err(e) => {
            return Err(anyhow::Error::new(e))
                .with_context(|| format!("reading {}", file.display()));
        }
    };
    match serde_json::from_str::<JsonValue>(&s) {
        Ok(v) => Ok(v),
        Err(e) => Err(tagged_err(
            ErrorKind::Parse,
            Some(file.to_path_buf()),
            format!("parsing {}: {}", file.display(), e),
        )),
    }
}

/// The document a write starts from: checks the sidecar, then reads the file,
/// a missing one as `{}` unless `--no-create`.
fn verify_and_read_json_or_empty(file: &Path, integrity: &WriteIntegrityArgs) -> Result<JsonValue> {
    verify_before_write(file, write_integrity_opts(integrity))?;
    match read_json_file(file) {
        Err(e) if !integrity.no_create && is_not_found(&e) => {
            Ok(JsonValue::Object(serde_json::Map::new()))
        }
        read => read,
    }
}

/// Format a JSON document for on-disk persistence. Two-space indent +
/// trailing newline. `serde_json::to_string_pretty` defaults to two-space
/// indent so a direct call suffices, but we add the trailing `\n` ourselves
/// (the helper does not emit one).
fn format_json_for_disk(v: &JsonValue) -> Result<Vec<u8>> {
    let mut s = serde_json::to_string_pretty(v).context("serialising JSON")?;
    s.push('\n');
    Ok(s.into_bytes())
}

/// Runs `read` under the shared lock when it checks the sidecar, so a writer
/// cannot land between the check and the read and fake a mismatch.
fn read_consistently<R>(
    file: &Path,
    verify_integrity: bool,
    read: impl FnOnce() -> Result<R>,
) -> Result<R> {
    if verify_integrity {
        with_shared_lock(file, read)
    } else {
        read()
    }
}

fn handle_get(
    file: &Path,
    path: &str,
    raw: bool,
    json_flag: bool,
    integrity: ReadIntegrityArgs,
) -> Result<()> {
    refuse_toml_extension(file)?;
    strict_read_check(file, integrity.strict_read)?;

    let doc = read_consistently(file, integrity.verify_integrity, || {
        maybe_verify_integrity(file, read_integrity_opts(&integrity))?;
        read_json_file(file)
    })?;

    let leaf = navigate_json(&doc, path).ok_or_else(|| path_not_found(file, path, true))?;

    // `--raw` short-circuits scalar leaves to bare values. Strings unquote;
    // numbers and bools render as themselves. Null renders as `null`. For
    // arrays/objects we fall through to pretty JSON regardless of `--raw`
    // — there is no well-defined bare-scalar form for a composite value.
    // `--json` forces pretty JSON even for scalars; `--raw` and `--json`
    // are not mutex (clap accepts both), and `--raw` wins when both are
    // passed (it is the more restrictive shape).
    if raw && !leaf.is_object() && !leaf.is_array() {
        let bare = match leaf {
            JsonValue::String(s) => s.clone(),
            JsonValue::Null => "null".to_string(),
            JsonValue::Bool(b) => b.to_string(),
            JsonValue::Number(n) => n.to_string(),
            // Composite types handled by the early `is_object`/`is_array`
            // branch above; this is unreachable.
            _ => leaf.to_string(),
        };
        return crate::output::print_text(&format!("{bare}\n"));
    }

    // `--json` is the default for non-raw output; it's accepted as a
    // discoverability flag without semantic effect.
    let _ = json_flag;
    print_json(leaf)
}

/// The write pipeline of `set` and `unset`, `io::mutate_doc_conditional` for a
/// JSON document: `f` edits the document and returns whether to write it. A
/// missing file is `{}`, or `kind=not_found` under `--no-create`. When `f`
/// returns `false` the file and sidecar are left as they are, so a missing file
/// is not created.
fn mutate_json(
    file: &Path,
    integrity: &WriteIntegrityArgs,
    f: impl FnOnce(&mut JsonValue) -> Result<bool>,
) -> Result<()> {
    with_exclusive_lock(file, || {
        // Inside the lock, so a swap of the leaf symlink while waiting for it
        // is caught.
        guard_write_path(file, integrity.allow_outside)?;
        let mut doc = verify_and_read_json_or_empty(file, integrity)?;
        if !f(&mut doc)? {
            return Ok(());
        }
        if !integrity.allow_outside {
            recheck_claude_containment(file)?;
        }
        atomic_write(file, &format_json_for_disk(&doc)?)?;
        refresh_sidecar_after_write(file, should_skip_sidecar(file), integrity)
    })
}

fn handle_set(
    file: &Path,
    path: &str,
    value_json: &str,
    dry_run: bool,
    integrity: WriteIntegrityArgs,
) -> Result<()> {
    refuse_toml_extension(file)?;
    let parsed = read_json_value_from_arg(value_json).context("parsing --json")?;

    if dry_run {
        return dry_run_set(file, path, parsed, integrity);
    }

    mutate_json(file, &integrity, |doc| {
        set_at_path_json(doc, path, parsed)?;
        Ok(true)
    })?;
    emit_set_unset_envelope(file, path, "set", should_skip_sidecar(file))
}

fn handle_unset(
    file: &Path,
    path: &str,
    dry_run: bool,
    integrity: WriteIntegrityArgs,
) -> Result<()> {
    refuse_toml_extension(file)?;

    if dry_run {
        return dry_run_unset(file, path, integrity);
    }

    mutate_json(file, &integrity, |doc| unset_at_path_json(doc, path))?;
    emit_set_unset_envelope(file, path, "unset", should_skip_sidecar(file))
}

/// Refresh the sidecar after a successful JSON write, honouring the
/// co-writer skip (`settings.json`) and the `--no-write-integrity` /
/// `--strict-integrity` flags. The primary write has already landed, so a
/// sidecar failure warns on stderr by default and fails hard under
/// `--strict-integrity`.
fn refresh_sidecar_after_write(
    file: &Path,
    skip: bool,
    integrity: &WriteIntegrityArgs,
) -> Result<()> {
    if skip || integrity.no_write_integrity {
        return Ok(());
    }
    let Err(e) = refresh_sidecar(file) else {
        return Ok(());
    };
    if integrity.strict_integrity {
        return Err(e).with_context(|| {
            format!(
                "wrote {} but sidecar refresh failed (--strict-integrity was set, so this is a hard error)",
                file.display()
            )
        });
    }
    advise!(
        "tomlctl: warning: wrote {} but sidecar refresh failed: {:#}",
        file.display(),
        e
    );
    Ok(())
}

/// Emit the success envelope for a write operation. Compact single-line
/// JSON, matching `print_json_compact`'s contract elsewhere in tomlctl
/// so downstream agents can parse with `serde_json::from_str` over a
/// single line.
fn emit_set_unset_envelope(
    file: &Path,
    path: &str,
    _action: &str,
    sidecar_skipped: bool,
) -> Result<()> {
    let mut env = serde_json::json!({
        "ok": true,
        "file": file.display().to_string(),
        "path": path,
    });
    if sidecar_skipped && let Some(map) = env.as_object_mut() {
        map.insert(
            "sidecar_skipped".to_string(),
            JsonValue::String("co-writer-protected".to_string()),
        );
    }
    print_json_compact(&env)
}

fn dry_run_set(
    file: &Path,
    path: &str,
    new_value: JsonValue,
    integrity: WriteIntegrityArgs,
) -> Result<()> {
    // No containment guard: a dry run writes nothing.
    let mut doc = read_consistently(file, integrity.verify_integrity, || {
        verify_and_read_json_or_empty(file, &integrity)
    })?;
    let old_value = navigate_json(&doc, path).cloned();
    set_at_path_json(&mut doc, path, new_value.clone())?;
    emit_dry_run_envelope(file, path, "set", old_value, Some(new_value))
}

fn dry_run_unset(file: &Path, path: &str, integrity: WriteIntegrityArgs) -> Result<()> {
    let doc = read_consistently(file, integrity.verify_integrity, || {
        verify_and_read_json_or_empty(file, &integrity)
    })?;
    let old_value = navigate_json(&doc, path).cloned();
    emit_dry_run_envelope(file, path, "unset", old_value, None)
}

/// Compact dry-run envelope. Includes `sidecar_skipped:"co-writer-protected"`
/// when the co-writer skip applies (so the dry-run output rehearses the
/// live write's envelope shape), `null` otherwise.
fn emit_dry_run_envelope(
    file: &Path,
    path: &str,
    action: &str,
    old_value: Option<JsonValue>,
    new_value: Option<JsonValue>,
) -> Result<()> {
    let sidecar_skipped = if should_skip_sidecar(file) {
        JsonValue::String("co-writer-protected".to_string())
    } else {
        JsonValue::Null
    };
    let envelope = serde_json::json!({
        "would_change": {
            "file": file.display().to_string(),
            "path": path,
            "action": action,
            "new_value": new_value.unwrap_or(JsonValue::Null),
            "old_value": old_value.unwrap_or(JsonValue::Null),
            "sidecar_skipped": sidecar_skipped,
        },
    });
    print_json_compact(&envelope)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_at_path_json_autovivifies_missing_parents() {
        let mut v = JsonValue::Object(serde_json::Map::new());
        set_at_path_json(&mut v, "a.b.c", JsonValue::Bool(true)).unwrap();
        assert_eq!(navigate_json(&v, "a.b.c"), Some(&JsonValue::Bool(true)));
    }

    #[test]
    fn unset_at_path_json_returns_false_on_missing_leaf() {
        let mut v: JsonValue = serde_json::from_str(r#"{"a":{"b":1}}"#).unwrap();
        assert!(!unset_at_path_json(&mut v, "a.x").unwrap());
        assert!(unset_at_path_json(&mut v, "a.b").unwrap());
        assert_eq!(navigate_json(&v, "a.b"), None);
    }

    #[test]
    fn should_skip_sidecar_matches_settings_json_basename() {
        assert!(should_skip_sidecar(Path::new(".claude/settings.json")));
        assert!(should_skip_sidecar(Path::new("/abs/path/settings.json")));
        assert!(!should_skip_sidecar(Path::new(".claude/foo.json")));
        assert!(!should_skip_sidecar(Path::new(".claude/settings.toml")));
    }

    #[test]
    fn refuse_toml_extension_rejects_dot_toml() {
        let err = refuse_toml_extension(Path::new("foo.toml")).unwrap_err();
        let s = format!("{:#}", err);
        assert!(s.contains("refuse .toml"), "got: {s}");
    }

    #[test]
    fn format_json_for_disk_emits_two_space_indent_and_trailing_newline() {
        let v: JsonValue = serde_json::from_str(r#"{"a":1,"b":[2,3]}"#).unwrap();
        let bytes = format_json_for_disk(&v).unwrap();
        let s = String::from_utf8(bytes).unwrap();
        assert!(s.ends_with('\n'), "must end in newline: {s:?}");
        // serde_json::to_string_pretty default is two-space indent.
        assert!(s.contains("  \"a\""), "expected two-space indent, got: {s}");
    }
}
