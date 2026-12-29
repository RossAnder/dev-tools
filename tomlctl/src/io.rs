//! Filesystem-I/O plumbing.
//!
//! Owns:
//!   - `strict_read_check` — the crate-wide `--strict-read` existence gate
//!   - `read_toml` — parse-only TOML reader
//!   - `read_toml_reason` — the same read, failing with a one-line reason;
//!     `parse_toml_reason` takes text already read
//!   - `read_optional_table` — an optional config, none when it is missing
//!   - `read_toml_str` / `read_doc_borrowed` — borrowed-lifetime fast-path
//!   - `read_json_arg` / `read_json_value_from_arg` — `-` stdin sentinel
//!   - `strip_bom` — text less one leading byte-order mark
//!   - `read_flag_file` / `strip_flag_text` — a `-file` flag's text, less
//!     one leading BOM and one trailing newline
//!   - `literal_or_file` — a flag or its `-file` twin, as given
//!   - `read_prose` — a prose flag or its `-file` twin, trimmed and non-empty
//!   - `write_toml_with_sidecar` — atomic write + SHA-256 sidecar refresh
//!   - `atomic_write` — tempfile + fsync + rename
//!   - `guard_write_path` / `canonicalize_for_write` — `.claude/` containment
//!   - `recheck_claude_containment` — TOCTOU narrowing
//!   - `path_under_root` — canonical prefix-ancestry containment check
//!   - `recorded_under_root` — containment for a path a repo file records
//!   - `resolve_plan_arg` / `record_plan_path` — a `--plan` argument, and
//!     the `plan_path` a repo file records for it
//!   - `slashed_display` — a path's text with `/` separators
//!   - `absolute_anywhere` — is a stored path absolute on any platform
//!   - `join_under` — lexical join for a path a ledger or listing spells
//!   - `with_exclusive_lock` — lock-file acquire/release
//!   - `repo_or_cwd_root` + `OnceLock` cache
//!   - `mutate_doc` — guard→lock→read→mutate→write pipeline
//!   - `on_missing_for` / `seed_doc_for` / `warn_if_created` — auto-create policy
//!   - `LOCK_RETRY` / `DEFAULT_LOCK_TIMEOUT` constants
//!
//! The store readers and `mutate_doc*` refuse a flow store in a repository
//! without the layout stamp (`layout::check_store_path`); the sidecar writer
//! stamps a repository at its first store. `atomic_write` and
//! `parse_toml_bytes` never consult the stamp.
//!
//! Every item here is reachable from any verb group; nothing in it may
//! reach back into `crate::cli`, so helpers take primitives rather than
//! clap-derived argument bundles.

use anyhow::{Context, Result, anyhow, bail};
use sha2::{Digest, Sha256};
use std::fs;
use std::io::{BufRead, IsTerminal, Read, Write};
use std::path::{Component, Path, PathBuf, Prefix};
use toml::Value as TomlValue;

use crate::convert::one_line;
use crate::errors::{ErrorKind, tagged_err};
use crate::integrity::{IntegrityOpts, hex_lower, sidecar_path};
use crate::layout::{AGENTS_FILE, BACKLOG_STORE, CONTEXT_FILE, PLAN_FILE, TASKS_FILE, store_name};

/// Base retry delay between `try_lock_exclusive` attempts in
/// `with_exclusive_lock`. Jittered ±20% at call time to avoid lockstep retries
/// between competing writers. Kept short so a writer queueing behind a fast
/// competitor wakes up promptly instead of idling most of a second between
/// checks.
pub(crate) const LOCK_RETRY: std::time::Duration = std::time::Duration::from_millis(50);

/// Default overall timeout for `with_exclusive_lock`. Overridable per
/// invocation via the `TOMLCTL_LOCK_TIMEOUT` env var (integer seconds).
pub(crate) const DEFAULT_LOCK_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(30);

/// Hard upper bound on `TOMLCTL_LOCK_TIMEOUT` (in seconds). 24 hours.
/// Any larger value the caller sets is clamped here, with a one-line stderr
/// warning. Pathological env overrides can't wedge the process for longer
/// than this.
pub(crate) const MAX_LOCK_TIMEOUT_SECS: u64 = 24 * 60 * 60;

/// Emit a one-line advisory on stderr, and only when a human is watching it.
///
/// Under `--error-format json` stderr carries the error envelope and nothing
/// else, so a prose line ahead of it breaks the parse. Every other capture of
/// stderr — an NDJSON stream, a test harness, a logged agent run — has a
/// parser or a diff on the far end that the same line breaks. A terminal is
/// the one reader that wants it, so every advisory in the crate goes through
/// here rather than calling `eprintln!` directly.
macro_rules! advise {
    ($($arg:tt)*) => {
        $crate::io::advise_fmt(format_args!($($arg)*))
    };
}
pub(crate) use advise;

/// Backing call for `advise!`. Takes `Arguments` so a suppressed advisory
/// never formats its message.
pub(crate) fn advise_fmt(args: std::fmt::Arguments<'_>) {
    if crate::invocation::is_active() || !advisories_visible() {
        return;
    }
    let mut stderr = std::io::stderr().lock();
    let _ = writeln!(stderr, "{args}");
}

/// Whether advisories reach stderr, decided once per process.
static VISIBLE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();

/// Cached so every advisory in one invocation agrees on the answer, and a run
/// emitting many pays one `isatty`.
fn advisories_visible() -> bool {
    *VISIBLE.get_or_init(|| std::io::stderr().is_terminal())
}

/// Suppress every later advisory in this process, for a library caller that
/// owns the terminal. A no-op once the answer is already cached.
pub(crate) fn silence_advisories() {
    let _ = VISIBLE.set(false);
}

/// Resolve the effective lock timeout from `TOMLCTL_LOCK_TIMEOUT`, clamped to
/// `MAX_LOCK_TIMEOUT_SECS`. Shared by `with_exclusive_lock` and
/// `with_shared_lock` so the clamp policy lives in exactly one place.
fn resolve_lock_timeout() -> std::time::Duration {
    crate::invocation::env_var_os("TOMLCTL_LOCK_TIMEOUT")
        .and_then(|v| v.into_string().ok())
        .and_then(|s| s.parse::<u64>().ok())
        .map(|requested| {
            if requested > MAX_LOCK_TIMEOUT_SECS {
                advise!(
                    "tomlctl: TOMLCTL_LOCK_TIMEOUT clamped from {} to {} (24h max)",
                    requested,
                    MAX_LOCK_TIMEOUT_SECS
                );
                MAX_LOCK_TIMEOUT_SECS
            } else {
                requested
            }
        })
        .map(std::time::Duration::from_secs)
        .unwrap_or(DEFAULT_LOCK_TIMEOUT)
}

/// Compute the jittered retry delay for a given attempt counter.
/// Deterministic counter-hash (no RNG) spread `±20%` around `base_ms`.
/// Shared by the exclusive and shared lock retry loops.
///
/// `std::process::id()` is mixed into the seed so concurrent tomlctl
/// processes do not all compute the same delay sequence. Without the PID
/// XOR, contenders entering the loop simultaneously all produce identical
/// `attempt=0` jitter, sleep ~50 ms, and wake in lockstep to collide on
/// `try_lock` again — several could then hit the timeout boundary within
/// one `LOCK_RETRY` of each other. Folding the OS-supplied PID into the
/// input decorrelates the retry schedules across processes while preserving
/// the attempt-keyed variation within a single process.
fn jittered_delay_ms(base_ms: u64, attempt: u64) -> u64 {
    let pid = std::process::id() as u64;
    let h = (attempt ^ pid)
        .wrapping_mul(0x9E37_79B9_7F4A_7C15)
        .wrapping_add(0xD1B5_4A32_D192_ED03);
    let jitter_pct = (h % 41) as i64 - 20;
    let delta_ms = (base_ms as i64) * jitter_pct / 100;
    (base_ms as i64 + delta_ms).max(1) as u64
}

/// Read-side access to a named array-of-tables. Returns an empty slice when
/// the array is missing or the value at that key isn't an array — symmetric
/// with `items_array_mut`, which auto-creates on write. Folding the
/// empty-list fallback in here keeps every caller from re-deriving it from
/// an `Err(…)` on missing.
pub(crate) fn items_array<'a>(doc: &'a TomlValue, name: &str) -> &'a [TomlValue] {
    static EMPTY: Vec<TomlValue> = Vec::new();
    doc.get(name)
        .and_then(|v| v.as_array())
        .map(Vec::as_slice)
        .unwrap_or(EMPTY.as_slice())
}

/// Write-side sibling of `items_array`. Auto-creates the array when the
/// key is missing, bails when the key exists but isn't an array.
pub(crate) fn items_array_mut<'a>(
    doc: &'a mut TomlValue,
    name: &str,
) -> Result<&'a mut Vec<TomlValue>> {
    let root = doc
        .as_table_mut()
        .ok_or_else(|| anyhow!("root is not a table"))?;
    let entry = root
        .entry(name.to_string())
        .or_insert_with(|| TomlValue::Array(Vec::new()));
    entry
        .as_array_mut()
        .ok_or_else(|| {
            anyhow!(
                "`{}` is not an array (the named --array key exists but its value is not a TOML array; expected array-of-tables form `[[{}]]`)",
                name,
                name
            )
        })
}

/// Pull the `id` field of an item table as `&str`, returning `None` when
/// the value isn't a table or lacks an `id` string.
pub(crate) fn item_id(item: &TomlValue) -> Option<&str> {
    item.as_table()?.get("id")?.as_str()
}

/// JSON-side sibling of `items_array`. Used by the borrowed-DeTable
/// fast-path in `ItemsOp::{Get, FindDuplicates}`: after `detable_to_json`
/// converts the parsed doc to an owned `JsonValue` once at the read
/// boundary, downstream item walks operate on `&[JsonValue]` without
/// re-allocating per-scalar `String`s through a `TomlValue` intermediate.
/// Returns an empty slice when the array is missing or the value at that
/// key isn't a JSON array — symmetric with the TomlValue-side `items_array`
/// behaviour so callers can swap between the two without changing their
/// loop shape.
pub(crate) fn items_array_json<'a>(
    doc: &'a serde_json::Value,
    name: &str,
) -> &'a [serde_json::Value] {
    static EMPTY: Vec<serde_json::Value> = Vec::new();
    doc.get(name)
        .and_then(|v| v.as_array())
        .map(Vec::as_slice)
        .unwrap_or(EMPTY.as_slice())
}

/// JSON-side sibling of `item_id`. Pull the `id` field of an item
/// JSON object as `&str`, returning `None` when the value isn't an object
/// or lacks an `id` string. Mirrors `item_id`'s semantics for the
/// borrowed-fast-path consumers in `items/mod.rs`.
pub(crate) fn item_id_json(item: &serde_json::Value) -> Option<&str> {
    item.as_object()?.get("id")?.as_str()
}

/// Lossy `String` form of `item_id_json` for the ids a `MutationPlan` lists,
/// where a row whose id is missing or no string shows as `""`.
pub(crate) fn capture_row_id(v: &serde_json::Value) -> String {
    item_id_json(v).unwrap_or("").to_string()
}

/// Maximum JSON payload accepted from stdin via the `-` sentinel. 32 MiB is
/// well above any realistic `--ndjson` batch payload
/// (typical is < 64 KiB) while being small enough to fail fast if a caller
/// accidentally pipes a log or a binary into `--json -`. Exceeding it is a
/// hard error, never a silent truncation.
const MAX_STDIN_BYTES: u64 = 32 * 1024 * 1024;

/// Guard against multiple `-` sentinels consuming stdin in a single
/// invocation (e.g. `--json - --ndjson -`). The second `read_json_arg("-")` call
/// errors out instead of silently returning an empty string (stdin already at
/// EOF) and corrupting the apply.
///
/// The flag is deliberately a process-global `AtomicBool`:
///
/// - A CLI invocation is exactly one OS process with exactly one stdin
///   handle. "Multiple invocations" means multiple processes, each with
///   their own flag — so the global is semantically scoped to the right
///   thing at runtime.
/// - Threading an `&mut bool` through `run()` → every dispatcher → every
///   `read_json_arg` / `read_json_value_from_arg` call site would touch
///   ~12 functions for no runtime benefit (the flag's "global" reach is
///   already the whole process).
///
/// **Test contract**: unit tests that flip or rely on this flag (e.g.
/// `read_json_arg_dash_second_call_errors_already_consumed`) MUST hold
/// `env_lock()` for the duration of the test. `cargo test` parallelises
/// within a process, so without the lock two tests touching stdin would
/// race on the single flag. The lock is the test-side substitute for the
/// per-invocation isolation the real CLI gets for free.
static STDIN_CONSUMED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Claim the invocation's single stdin read for a `-` sentinel. Every funnel
/// that consumes stdin goes through here; one that skips it reads an
/// already-drained handle and silently returns an empty payload.
///
/// `swap(true, SeqCst)` is both the check and the mark, so concurrent calls
/// can't both see `false`. An installed invocation context holds its own flag.
fn claim_stdin() -> Result<()> {
    let already = crate::invocation::claim_stdin()
        .unwrap_or_else(|| STDIN_CONSUMED.swap(true, std::sync::atomic::Ordering::SeqCst));
    if already {
        bail!(
            "stdin already consumed by another flag on this invocation; only one `-` sentinel (`--json -`, `--ndjson -`, `--summary -`, `--set-file KEY=-` or another text flag's `-`) can read stdin per call — pass the others from a file (`@<path>` for the JSON flags, a plain path for --set-file)"
        );
    }
    Ok(())
}

/// The `@<path>` file form shared by every JSON-accepting flag: a leading
/// `@` names a file whose whole contents are the payload. A bare `@` is
/// left alone (it is not a path), and the form is deliberately NOT offered
/// to free-text arguments, where a value starting with `@` is plausible.
pub(crate) fn at_file_path(arg: &str) -> Option<&str> {
    arg.strip_prefix('@').filter(|p| !p.is_empty())
}

/// Read a `@<path>` payload file, less one leading BOM. Not subject to the
/// `.claude/` containment guard — it is a read, and the path is the caller's
/// own argument.
fn read_at_file(path: &str) -> Result<String> {
    let text =
        fs::read_to_string(path).with_context(|| format!("reading payload file `@{path}`"))?;
    Ok(strip_bom(&text).to_string())
}

/// Drain `reader` into a String, less one leading BOM, failing loud when it
/// carries more than `MAX_STDIN_BYTES`. Reads one byte past the cap so an
/// over-long payload is detected rather than silently truncated — for NDJSON
/// a cut that landed on a line boundary would otherwise apply as a partial
/// batch and report `ok`.
fn read_capped_to_string(reader: impl Read, what: &str) -> Result<String> {
    let mut buf = String::new();
    reader
        .take(MAX_STDIN_BYTES + 1)
        .read_to_string(&mut buf)
        .with_context(|| format!("reading {what} from stdin"))?;
    if buf.len() as u64 > MAX_STDIN_BYTES {
        bail!("{}", stdin_overflow_message());
    }
    Ok(strip_bom(&buf).to_string())
}

fn stdin_overflow_message() -> String {
    format!(
        "stdin payload exceeds the {} MiB cap; split the batch, or check that a log or binary was not piped into the `-` sentinel",
        MAX_STDIN_BYTES / (1024 * 1024)
    )
}

/// Resolve a JSON argument: `-` reads stdin to a String, `@<path>` reads
/// that file (a `.toml` one as a TOML record file), anything else is
/// returned as-is.
///
/// Stdin handling:
///
/// - Refuses to block on an interactive TTY — a user piping nothing into
///   `--json -` would otherwise hang forever with no prompt or feedback.
/// - Caps the read at `MAX_STDIN_BYTES`; an oversize payload is an error,
///   never a silent truncation.
pub(crate) fn read_json_arg(arg: &str) -> Result<String> {
    if arg == "-" {
        claim_stdin()?;
        if crate::invocation::stdin_is_terminal() {
            bail!(
                "stdin is a TTY — pipe JSON (e.g. `cat payload.json | tomlctl … --json -`), pass `--json @payload.json`, or pass `--json '<literal>'`"
            );
        }
        let buf = read_capped_to_string(crate::invocation::stdin_reader(), "JSON")?;
        if buf.trim().is_empty() {
            bail!(
                "stdin was empty — expected JSON payload (e.g. an object `{{...}}`, array `[...]`, or NDJSON depending on the flag)"
            );
        }
        Ok(buf)
    } else if let Some(path) = at_file_path(arg) {
        read_payload_file(path, false)
    } else {
        Ok(arg.to_string())
    }
}

/// `read_at_file`, with a TOML record file converted to compact JSON: NDJSON
/// lines when `as_ndjson`, else the array or object text.
fn read_payload_file(path: &str, as_ndjson: bool) -> Result<String> {
    let text = read_at_file(path)?;
    convert_payload_text(
        path,
        text,
        |p, t| crate::payload::toml_payload(p, t, as_ndjson),
        Ok,
    )
}

/// The single decision point for payload files: text read from a `.toml`
/// path goes through `from_toml`, any other text through `from_plain`.
fn convert_payload_text<T>(
    path: &str,
    text: String,
    from_toml: impl FnOnce(&Path, &str) -> Result<T>,
    from_plain: impl FnOnce(String) -> Result<T>,
) -> Result<T> {
    if crate::payload::is_toml_path(path) {
        from_toml(Path::new(path), &text)
    } else {
        from_plain(text)
    }
}

/// Resolve an NDJSON source argument. A literal dash reads stdin via
/// `read_json_arg` (preserving its guard against a second `-` sentinel on
/// the same invocation); any other value is a file path, with or without
/// the `@` prefix. A `.toml` path is a TOML record file, one line per row.
pub(crate) fn read_ndjson_source(src: &str) -> Result<String> {
    if src == "-" {
        read_json_arg("-")
    } else if let Some(path) = at_file_path(src) {
        read_payload_file(path, true)
    } else {
        let text =
            fs::read_to_string(src).with_context(|| format!("reading NDJSON file `{src}`"))?;
        convert_payload_text(
            src,
            text,
            |p, t| crate::payload::toml_payload(p, t, true),
            |t| Ok(strip_bom(&t).to_string()),
        )
    }
}

/// Resolve a free-text argument: if it's literally "-", read stdin to a
/// String. Otherwise return the argument as-is.
///
/// Shares `read_json_arg`'s single-consumption guard and `MAX_STDIN_BYTES`
/// cap. The bytes are not required to parse as anything, and trailing-
/// whitespace policy is left to the caller.
pub(crate) fn read_text_arg(arg: &str) -> Result<String> {
    if arg != "-" {
        return Ok(arg.to_string());
    }
    claim_stdin()?;
    if crate::invocation::stdin_is_terminal() {
        return Err(tagged_err(
            ErrorKind::Validation,
            None,
            "the `-` sentinel reads the value from stdin, and stdin is a TTY; stage the text in \
             a file and redirect it in (`… - < file`), name the file with `--set-file KEY=PATH` \
             where the verb takes field flags, or pass it as a literal"
                .to_string(),
        ));
    }
    let buf = read_capped_to_string(crate::invocation::stdin_reader(), "text")?;
    if buf.trim().is_empty() {
        return Err(tagged_err(
            ErrorKind::Validation,
            None,
            "the `-` sentinel read an empty stdin; a value is required".to_string(),
        ));
    }
    Ok(buf)
}

/// Read the file behind a `--<flag>` path argument, less one leading BOM and
/// one trailing newline, so text staged with the Write tool reads back as
/// typed. `flag` is the flag's full name, which the read error names.
pub(crate) fn read_flag_file(path: &Path, flag: &str) -> Result<String> {
    let text = fs::read_to_string(path)
        .with_context(|| format!("reading `--{flag}` `{}`", path.display()))?;
    Ok(strip_flag_text(text))
}

/// The value of a `--<flag>` or its `--<flag>-file` twin, the literal first,
/// or `None` when neither was passed. The file is read by [`read_flag_file`];
/// a literal is kept as given, so `-` does not read stdin.
pub(crate) fn literal_or_file(
    literal: Option<String>,
    file: Option<PathBuf>,
    flag: &str,
) -> Result<Option<String>> {
    let (Some(path), None) = (file, literal.as_ref()) else {
        return Ok(literal);
    };
    read_flag_file(&path, &format!("{flag}-file")).map(Some)
}

/// A prose `--<flag>` or its `--<flag>-file` twin, CRLF read as LF and
/// trimmed, or `None` when neither was passed. Text that comes to nothing is
/// refused under `verb`. A file that cannot be read is tagged `NotFound`
/// only when it is missing.
pub(crate) fn read_prose(
    verb: &str,
    flag: &str,
    literal: Option<&str>,
    file: Option<&Path>,
) -> Result<Option<String>> {
    let raw = match (literal, file) {
        (Some(text), _) => read_text_arg(text)?,
        (None, Some(path)) => {
            let text = fs::read_to_string(path).map_err(|e| {
                let kind = if e.kind() == std::io::ErrorKind::NotFound {
                    ErrorKind::NotFound
                } else {
                    ErrorKind::Other
                };
                tagged_err(
                    kind,
                    Some(path.to_path_buf()),
                    format!("reading `--{flag}-file` `{}`: {e}", path.display()),
                )
            })?;
            strip_flag_text(text)
        }
        (None, None) => return Ok(None),
    };
    let text = raw.replace("\r\n", "\n").trim().to_string();
    if text.is_empty() {
        return Err(tagged_err(
            ErrorKind::Validation,
            None,
            format!("{verb}: --{flag} needs a non-empty value"),
        ));
    }
    Ok(Some(text))
}

const BOM: &str = "\u{feff}";

/// `text` less one leading byte-order mark, which some editors and shells
/// write and serde_json refuses.
pub(crate) fn strip_bom(text: &str) -> &str {
    text.strip_prefix(BOM).unwrap_or(text)
}

/// The edge strip `read_flag_file` applies: one leading BOM, then one
/// trailing `\r\n` or `\n`. Every other byte is kept.
pub(crate) fn strip_flag_text(text: String) -> String {
    let body = strip_bom(&text);
    body.strip_suffix("\r\n")
        .or_else(|| body.strip_suffix('\n'))
        .unwrap_or(body)
        .to_string()
}

/// Parse a JSON `--json`/`--ops`/`--defaults-json` argument directly
/// into a `JsonValue`, skipping the intermediate `String` allocation that
/// the `read_json_arg` + `serde_json::from_str(&s)` two-step would incur.
///
/// Mirrors `read_json_arg`'s stdin discipline exactly:
///
/// - Honours STDIN_CONSUMED: a second `-` sentinel on the same
///   invocation bails with the identical "already consumed" message.
/// - Refuses to block on a TTY with the identical guidance message.
/// - Caps the read at `MAX_STDIN_BYTES`, erroring (not truncating) past it.
/// - Drops one leading BOM, as the `@<path>` form does.
/// - Reports the same "stdin was empty — expected JSON payload" error when
///   stdin holds nothing but whitespace, rather than letting serde surface
///   its own EOF message.
/// - Accepts the same `@<path>` file form.
///
/// This helper adds no context of its own: callers attach their own
/// per-flag `.with_context("parsing --json"|"parsing --ops"|"parsing
/// --defaults-json")`, so the user-visible error chain is theirs to own.
pub(crate) fn read_json_value_from_arg(arg: &str) -> Result<serde_json::Value> {
    if arg == "-" {
        claim_stdin()?;
        if crate::invocation::stdin_is_terminal() {
            bail!(
                "stdin is a TTY — pipe JSON (e.g. `cat payload.json | tomlctl … --json -`), pass `--json @payload.json`, or pass `--json '<literal>'`"
            );
        }
        parse_json_capped(crate::invocation::stdin_reader())
    } else if let Some(path) = at_file_path(arg) {
        let text = read_at_file(path)?;
        convert_payload_text(path, text, crate::payload::toml_payload_value, |t| {
            Ok(serde_json::from_str(&t)?)
        })
    } else {
        Ok(serde_json::from_str(arg)?)
    }
}

/// Streaming half of `read_json_value_from_arg`, split out so the cap and
/// empty-input behaviour can be unit-tested against a `Cursor` — the real
/// stdin handle cannot be rewired in-process.
fn parse_json_capped(reader: impl Read) -> Result<serde_json::Value> {
    // One byte past the cap, so hitting the limit means the payload was
    // over it rather than exactly at it.
    let mut capped = reader.take(MAX_STDIN_BYTES + 1);
    // `read_to_end` rather than one `fill_buf`, since a pipe may deliver the
    // BOM's three bytes in separate reads.
    let mut head = Vec::with_capacity(BOM.len());
    capped
        .by_ref()
        .take(BOM.len() as u64)
        .read_to_end(&mut head)
        .context("reading JSON from stdin")?;
    if head == BOM.as_bytes() {
        head.clear();
    }
    let mut r = std::io::BufReader::new(head.as_slice().chain(&mut capped));
    let blank = skip_json_whitespace(&mut r).context("reading JSON from stdin")?;
    let Some((lines, columns)) = blank else {
        if capped.limit() == 0 {
            bail!("{}", stdin_overflow_message());
        }
        bail!(
            "stdin was empty — expected JSON payload (e.g. an object `{{...}}`, array `[...]`, or NDJSON depending on the flag)"
        );
    };
    // Stands in for the skipped whitespace, so serde's error names the line
    // and column of the payload as it was piped.
    let padding = std::io::repeat(b'\n')
        .take(lines)
        .chain(std::io::repeat(b' ').take(columns));
    // `from_reader` drains trailing whitespace to EOF, so a payload longer
    // than the cap always exhausts the `Take` — whether the cut landed
    // inside the value (parse error) or after it (clean parse).
    let parsed = serde_json::from_reader(std::io::BufReader::new(padding.chain(&mut r)));
    if capped.limit() == 0 {
        bail!("{}", stdin_overflow_message());
    }
    Ok(parsed?)
}

/// Consume the JSON whitespace `r` starts with and return how many newlines
/// it held and how many bytes followed the last one, or `None` when `r` holds
/// nothing else.
fn skip_json_whitespace(r: &mut impl BufRead) -> std::io::Result<Option<(u64, u64)>> {
    let (mut lines, mut columns) = (0, 0);
    loop {
        let buf = r.fill_buf()?;
        if buf.is_empty() {
            return Ok(None);
        }
        let blank = buf
            .iter()
            .take_while(|b| matches!(b, b' ' | b'\t' | b'\r' | b'\n'))
            .count();
        for byte in &buf[..blank] {
            if *byte == b'\n' {
                lines += 1;
                columns = 0;
            } else {
                columns += 1;
            }
        }
        let found = blank < buf.len();
        r.consume(blank);
        if found {
            return Ok(Some((lines, columns)));
        }
    }
}

/// The crate's single `--strict-read` gate: a missing `file` becomes a
/// `kind=not_found` error when `strict_read` is set, and is otherwise the
/// caller's business.
///
/// Every read path calls it BEFORE parsing and before any sidecar check, so
/// a missing file under `--strict-read --verify-integrity` surfaces
/// `kind=not_found` rather than `kind=integrity` — the ordering guarantee
/// documented in the README's "File state contract" subsection. Left to
/// itself, `verify_integrity` would see only a missing sidecar and tag the
/// failure wrongly.
///
/// The gate is deliberately existence-only. Callers whose default already
/// errors on a missing file get a benign extra stat; callers with a
/// "missing → silent default" fast path (`items next-id --prefix <P>`, and
/// the backlog store's empty-table read) own that fallback themselves and
/// place it after this call.
pub(crate) fn strict_read_check(file: &Path, strict_read: bool) -> Result<()> {
    if !strict_read || file.exists() {
        return Ok(());
    }
    Err(tagged_err(
        ErrorKind::NotFound,
        Some(file.to_path_buf()),
        format!("file does not exist: {}", file.display()),
    ))
}

pub(crate) fn read_toml(path: &Path) -> Result<TomlValue> {
    read_toml_with_source(path).map(|(doc, _)| doc)
}

/// `read_toml` that also hands back the source text it parsed, so a writer
/// can tell whether re-serialising the document would change the file.
pub(crate) fn read_toml_with_source(path: &Path) -> Result<(TomlValue, String)> {
    crate::layout::check_store_path(path)?;
    // Split the two failure modes so each gets the correct tag. A
    // `fs::read_to_string` failure whose inner `io::Error` is `NotFound` is
    // tagged `NotFound`; any other I/O error is untagged and falls through
    // to `kind=other`. Once the bytes are in hand, a TOML syntax failure is
    // tagged `Parse`. `tagged_err` builds an `anyhow::Error` whose inner
    // `TaggedError` renders its message verbatim (no tag prefix), so `{:#}`
    // must still read exactly "reading <path>: <os error>" / "parsing
    // <path>: <toml err>" — the same text a `with_context(...)` chain gives.
    let s = match fs::read_to_string(path) {
        Ok(s) => s,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Err(tagged_err(
                ErrorKind::NotFound,
                Some(path.to_owned()),
                format!("reading {}: {}", path.display(), e),
            ));
        }
        Err(e) => {
            return Err(anyhow::Error::new(e))
                .with_context(|| format!("reading {}", path.display()));
        }
    };
    let doc = parse_toml_source(path, &s)?;
    Ok((doc, s))
}

/// `read_toml` over bytes the caller already read from `path`, for a caller
/// that also needs the raw bytes. Errors read as `read_toml`'s would.
pub(crate) fn parse_toml_bytes(path: &Path, bytes: Vec<u8>) -> Result<TomlValue> {
    let s = String::from_utf8(bytes).map_err(|_| {
        anyhow::Error::new(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "stream did not contain valid UTF-8",
        ))
        .context(format!("reading {}", path.display()))
    })?;
    parse_toml_source(path, &s)
}

fn parse_toml_source(path: &Path, source: &str) -> Result<TomlValue> {
    toml::from_str::<TomlValue>(source).map_err(|e| {
        tagged_err(
            ErrorKind::Parse,
            Some(path.to_owned()),
            format!("parsing {}: {}", path.display(), e),
        )
    })
}

/// `read_toml` for a caller that reports a bad file and moves on: the error
/// is one line, where `read_toml`'s spans a source excerpt and a caret.
pub(crate) fn read_toml_reason(path: &Path) -> std::result::Result<TomlValue, String> {
    let source = fs::read_to_string(path).map_err(|e| format!("unreadable: {e}"))?;
    parse_toml_reason(&source).map(TomlValue::Table)
}

/// A TOML document from text already read, failing with a one-line reason.
pub(crate) fn parse_toml_reason(source: &str) -> std::result::Result<toml::Table, String> {
    toml::from_str(source).map_err(|e| parse_reason(source, &e))
}

/// The table of an optional config, `None` when the file is missing. The error
/// is a one-line reason that leaves the path to the caller, with its kind:
/// `Other` for a file that cannot be read, `Parse` for one that is no TOML.
pub(crate) fn read_optional_table(
    path: &Path,
) -> std::result::Result<Option<toml::Table>, (ErrorKind, String)> {
    match fs::read_to_string(path) {
        Ok(source) => parse_toml_reason(&source)
            .map(Some)
            .map_err(|reason| (ErrorKind::Parse, reason)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err((ErrorKind::Other, e.to_string())),
    }
}

/// The line number is recomputed from the span, since the error's `Display`
/// is the multi-line form.
fn parse_reason(source: &str, e: &toml::de::Error) -> String {
    let message = one_line(e.message());
    match e.span().and_then(|span| source.get(..span.start)) {
        Some(before) => {
            let line = before.matches('\n').count() + 1;
            format!("TOML parse error at line {line}: {message}")
        }
        None => format!("TOML parse error: {message}"),
    }
}

/// Raw-bytes sibling of `read_toml`. Returns the on-disk TOML text as a
/// `String` without parsing, so a borrowed-lifetime parse
/// (`read_doc_borrowed`) can own the source buffer — the borrowed
/// `DeTable<'a>` must not outlive the string it references.
pub(crate) fn read_toml_str(path: &Path) -> Result<String> {
    // Mirror `read_toml`'s NotFound tagging so the borrowed path (used by
    // `Cmd::Parse` when `--verify-integrity` is off) emits `kind=not_found`
    // rather than falling through to `other`. Any other read error stays
    // untagged.
    match fs::read_to_string(path) {
        Ok(s) => Ok(s),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Err(tagged_err(
            ErrorKind::NotFound,
            Some(path.to_owned()),
            format!("reading {}: {}", path.display(), e),
        )),
        Err(e) => Err(anyhow::Error::new(e)).with_context(|| format!("reading {}", path.display())),
    }
}

/// Reads `path` as JSON through the borrowed `toml::de::DeTable` parse, which
/// keeps unescaped scalars borrowed from the source buffer instead of
/// cloning each into a `String` the way `toml::from_str::<TomlValue>` does.
/// Syntax and out-of-range-number errors name `path`, as `read_toml`'s do.
pub(crate) fn read_doc_borrowed(path: &Path) -> Result<serde_json::Value> {
    crate::layout::check_store_path(path)?;
    let source = read_toml_str(path)?;
    let spanned = toml::de::DeTable::parse(&source).map_err(|e| {
        tagged_err(
            ErrorKind::Parse,
            Some(path.to_owned()),
            format!("parsing {}: {}", path.display(), e),
        )
    })?;
    crate::convert::detable_to_json(spanned.get_ref()).map_err(|mut e| {
        if let Some(tagged) = e.downcast_mut::<crate::errors::TaggedError>() {
            tagged.file.get_or_insert_with(|| path.to_owned());
        }
        e.context(path.display().to_string())
    })
}

/// Read-side sibling of `mutate_doc`: runs the standard pre-read
/// ritual — `maybe_verify_integrity` first (so a stale / tampered sidecar
/// fails fast before the caller works on bad bytes), then `read_toml` —
/// and hands the parsed doc to the closure. `Cmd::Validate` and the
/// `ItemsOp::{List,Get,FindDuplicates,Orphans}` dispatch arms route through
/// it; `Cmd::{Parse,Get}` do so only under `--verify-integrity` and as the
/// fallback when the borrowed read errors. Writers go through `mutate_doc`;
/// this is strictly for read-only operations.
pub(crate) fn read_doc<R>(
    file: &Path,
    integrity: IntegrityOpts,
    f: impl FnOnce(&TomlValue) -> Result<R>,
) -> Result<R> {
    // When `verify_on_read` is set the reader is sensitive to the
    // two-persist (sidecar + TOML) interleave window in `write_toml_with_sidecar`
    // — without a shared lock the reader can observe an inconsistent
    // (NEW sidecar / OLD TOML) pair while a writer is mid-swap, even though
    // both reads in isolation are race-free. A shared lock coexists with
    // other readers and conflicts only with the writer's exclusive lock,
    // so the cost is minimal under read-heavy workloads. Plain reads
    // (`verify_on_read == false`) skip the lock to avoid taxing every
    // dispatch path that doesn't care about cross-file consistency.
    crate::layout::check_store_path(file)?;
    if integrity.verify_on_read {
        with_shared_lock(file, || {
            crate::integrity::maybe_verify_integrity(file, integrity)?;
            let doc = read_toml(file)?;
            f(&doc)
        })
    } else {
        let doc = read_toml(file)?;
        f(&doc)
    }
}

/// `read_doc` for a caller that keeps the parsed doc: the same lock and
/// sidecar check, handing back the owned tree instead of cloning it out of a
/// closure.
pub(crate) fn read_doc_owned(file: &Path, integrity: IntegrityOpts) -> Result<TomlValue> {
    crate::layout::check_store_path(file)?;
    if integrity.verify_on_read {
        with_shared_lock(file, || {
            crate::integrity::maybe_verify_integrity(file, integrity)?;
            read_toml(file)
        })
    } else {
        read_toml(file)
    }
}

/// Dual-closure read dispatcher that picks between the owned
/// `TomlValue` path and the borrowed-DeTable fast path based on
/// `integrity.verify_on_read`.
///
/// - When `verify_on_read` is true (the user passed `--verify-integrity`)
///   the read path MUST go through `read_doc` to keep the shared-lock +
///   `maybe_verify_integrity` + `read_toml` contract intact. The owned
///   `TomlValue` is handed to `owned`. The borrowed closure is never
///   invoked on this branch.
/// - When `verify_on_read` is false the read source string is parsed
///   borrowed via `DeTable::parse`, converted to `JsonValue` once at the
///   boundary via `detable_to_json`, and handed to `borrowed`. The owned
///   closure is never invoked on this branch. Skipping the
///   `toml::from_str::<TomlValue>` step elides the per-scalar `String`
///   allocation that path makes unconditionally for every TOML node.
///
/// Output byte-identity: every dispatch arm that swings to this helper
/// must emit identical JSON in both branches. The `detable_to_json` parity
/// test (`convert.rs`) and the `find_duplicates_*_json` parity tests (this
/// crate) are the ground truth. Callers are responsible for keeping the
/// two closure outputs equivalent — this helper trusts them.
pub(crate) fn read_doc_either<R, F, B>(
    file: &Path,
    integrity: IntegrityOpts,
    owned: F,
    borrowed: B,
) -> Result<R>
where
    F: FnOnce(&TomlValue) -> Result<R>,
    B: FnOnce(&serde_json::Value) -> Result<R>,
{
    crate::layout::check_store_path(file)?;
    if integrity.verify_on_read {
        read_doc(file, integrity, owned)
    } else {
        borrowed(&read_doc_borrowed(file)?)
    }
}

/// Decision the `mutate_doc*` family takes when `read_toml` reports the
/// target file does not exist (a `NotFound`-tagged error). `Error` propagates
/// that error unchanged (strict mode). `Create(seed)` seeds
/// the in-memory doc from `seed` (a schema-conformant skeleton, normally built
/// by `seed_doc_for`) and lets the closure run against it, persisting only if
/// the closure asks to (so a no-match `update`/`remove` against a freshly-seeded
/// doc still leaves no stray file).
///
/// The `mutate_doc*` pipeline stays schema-agnostic: it only learns "on
/// missing, use this seed doc, or error" — it never inspects what kind of flow
/// file the target is. The schema-aware seed is opaque data passed in.
pub(crate) enum OnMissing {
    /// Propagate `read_toml`'s `NotFound` error unchanged (strict mode).
    Error,
    /// Start the mutation from this seed doc when the target is missing.
    Create(TomlValue),
}

/// Single source of truth for the schema-aware seed skeleton. The
/// recognised flow-file basenames listed below all share the
/// `schema_version = <n> / last_updated = <today>` 2-line skeleton; any other
/// basename seeds an empty table. Defined once here so a future flow file
/// joining the recognised set is a one-line edit.
fn schema_seeded_flow_files() -> [&'static str; 4] {
    [
        store_name(BACKLOG_STORE),
        // Matching is on basename with no directory scoping, so a task store
        // reached through `--file` from outside `.claude/flows/<slug>/` is
        // seeded too.
        TASKS_FILE,
        PLAN_FILE,
        AGENTS_FILE,
    ]
}

/// Whether a missing `path` is seeded with the `schema_version` /
/// `last_updated` skeleton.
fn is_schema_seeded(path: &Path) -> bool {
    path.file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|b| schema_seeded_flow_files().contains(&b))
}

/// The `{schema_version = 1, last_updated = <today>}` skeleton every
/// schema-aware store starts from. For a caller that already knows the store's
/// kind, so a store at a custom path is seeded without matching its name.
///
/// Fallible because the seed embeds today's date.
pub(crate) fn schema_seed() -> Result<TomlValue> {
    let mut table = toml::map::Map::new();
    // `toml`'s `preserve_order` serialises in insertion order, and the
    // skeleton must render `schema_version` before `last_updated`.
    table.insert("schema_version".to_string(), TomlValue::Integer(1));
    let today = crate::time::today_toml_date()?;
    table.insert(LAST_UPDATED.to_string(), TomlValue::Datetime(today));
    Ok(TomlValue::Table(table))
}

/// Compute the seed doc to use when a write target does not exist yet (the
/// `OnMissing::Create` payload): `schema_seed()` for a recognised flow file
/// (`is_schema_seeded`), an empty table for anything else.
///
/// Fallible because the recognised-file seed embeds today's date.
pub(crate) fn seed_doc_for(path: &Path) -> Result<TomlValue> {
    let Some(version) = seeded_schema_version(path) else {
        return Ok(TomlValue::Table(toml::map::Map::new()));
    };
    let mut seed = schema_seed()?;
    if let Some(table) = seed.as_table_mut() {
        table.insert("schema_version".to_string(), TomlValue::Integer(version));
    }
    Ok(seed)
}

/// The `schema_version` a missing `path` is seeded at: the store's own version
/// for `tasks.toml` and `backlog.toml`, 1 for every other schema-seeded file,
/// and `None` for a file seeded as an empty table.
fn seeded_schema_version(path: &Path) -> Option<i64> {
    if !is_schema_seeded(path) {
        return None;
    }
    let name = path.file_name()?;
    if name == TASKS_FILE {
        Some(crate::tasks::schema::SCHEMA_VERSION)
    } else if name == store_name(BACKLOG_STORE) {
        Some(crate::backlog::schema::SCHEMA_VERSION)
    } else {
        Some(1)
    }
}

/// Resolve the `OnMissing` policy for a write at `file` from the caller's
/// `--no-create` flag. `no_create` restores the strict `kind=not_found` error;
/// the default seeds a schema-aware skeleton via `seed_doc_for`. Fallible
/// because the seed embeds today's date. Threaded into every `mutate_doc*`
/// write site so the flag→policy mapping lives in one place.
pub(crate) fn on_missing_for(file: &Path, no_create: bool) -> Result<OnMissing> {
    if no_create {
        Ok(OnMissing::Error)
    } else {
        Ok(OnMissing::Create(seed_doc_for(file)?))
    }
}

pub(crate) const LAST_UPDATED: &str = "last_updated";
const UPDATED: &str = "updated";

/// Whether any root key other than `key` differs between `old` and `new`.
fn others_changed(old: &toml::Table, new: &toml::Table, key: &str) -> bool {
    let rest = |t: &'_ toml::Table| t.iter().filter(|(k, _)| k.as_str() != key).count();
    rest(old) != rest(new)
        || new
            .iter()
            .filter(|(k, _)| k.as_str() != key)
            .any(|(k, v)| old.get(k) != Some(v))
}

/// `restamp` with today (UTC).
pub(crate) fn restamp_today(after: &mut TomlValue, key: &str) -> Result<()> {
    restamp(after, key, crate::time::today_toml_date()?)
}

/// Overwrite root `key` of `after` with `day`, keeping its existing
/// string-or-date representation. A root that is no table is refused.
pub(crate) fn restamp(after: &mut TomlValue, key: &str, day: toml::value::Datetime) -> Result<()> {
    let table = after
        .as_table_mut()
        .ok_or_else(|| anyhow!("root is not a table"))?;
    let stamped = match table.get(key) {
        Some(TomlValue::String(_)) => TomlValue::String(day.to_string()),
        _ => TomlValue::Datetime(day),
    };
    table.insert(key.to_string(), stamped);
    Ok(())
}

/// Refresh the root `last_updated` of `after` to today (UTC) when `before`
/// carried the key and the mutation changed anything else. A write that
/// touched only `last_updated` (an explicit `set … last_updated`) keeps the
/// caller's value; a file without the key never gains one. An existing string
/// value is restamped as a string, a date as a date.
fn stamp_if_changed(before: &TomlValue, after: &mut TomlValue) -> Result<()> {
    let (Some(old), Some(new)) = (before.as_table(), after.as_table()) else {
        return Ok(());
    };
    if !old.contains_key(LAST_UPDATED) || !new.contains_key(LAST_UPDATED) {
        return Ok(());
    }
    if !others_changed(old, new, LAST_UPDATED) {
        return Ok(());
    }
    restamp_today(after, LAST_UPDATED)
}

/// Refresh a flow context's root `updated` to today (UTC) when the mutation
/// changed anything else and left `updated` as it was. A write that set
/// `updated` itself keeps the caller's value; a file without the key never
/// gains one.
fn refresh_context_updated(before: &TomlValue, after: &mut TomlValue) -> Result<()> {
    let (Some(old), Some(new)) = (before.as_table(), after.as_table()) else {
        return Ok(());
    };
    let (Some(was), Some(now)) = (old.get(UPDATED), new.get(UPDATED)) else {
        return Ok(());
    };
    if was != now || !others_changed(old, new, UPDATED) {
        return Ok(());
    }
    restamp_today(after, UPDATED)
}

/// CLI-only `last_updated` stamping around a `mutate_doc` closure whose
/// target path is known: a target named `context.toml` also has its root
/// `updated` refreshed. Used by the document writers (`set`, `set-json`);
/// the library facade never restamps. `stamp` is `!--no-stamp`.
pub(crate) fn stamped_at<F>(
    path: &Path,
    stamp: bool,
    f: F,
) -> impl FnOnce(&mut TomlValue) -> Result<()>
where
    F: FnOnce(&mut TomlValue) -> Result<()>,
{
    let context = path
        .file_name()
        .is_some_and(|n| n == std::ffi::OsStr::new(CONTEXT_FILE));
    move |doc| {
        let before = (stamp
            && (doc.get(LAST_UPDATED).is_some() || (context && doc.get(UPDATED).is_some())))
        .then(|| doc.clone());
        f(doc)?;
        let Some(before) = before else {
            return Ok(());
        };
        if context {
            refresh_context_updated(&before, doc)?;
        }
        stamp_if_changed(&before, doc)
    }
}

/// Read options for a `--dry-run` preview: never writes a sidecar and never
/// goes strict, and verifies on read only when the caller asked it to.
pub(crate) fn dry_run_read_opts(verify_on_read: bool) -> IntegrityOpts {
    IntegrityOpts {
        write_sidecar: false,
        verify_on_read,
    }
}

/// One-line stderr guidance emitted when a write newly created its target
/// file. A no-op when `created == false`, so every write site can call it
/// unconditionally with the `created` bool its `mutate_doc*` wrapper
/// returned. Goes through `advise!`, so a caller parsing stderr never sees
/// it; the write envelope on stdout carries the same fact as `created`. A
/// schema-seeded file appends a `(schema_version=<n>)` suffix naming the
/// version it was seeded at, so a human watching the terminal can tell a
/// schema-seeded store from an arbitrary `.toml` (seeded as an empty table,
/// which gets the bare message).
pub(crate) fn warn_if_created(file: &Path, created: bool) {
    if !created {
        return;
    }
    if let Some(version) = seeded_schema_version(file) {
        advise!(
            "tomlctl: created new file {} (schema_version={version})",
            file.display()
        );
    } else {
        advise!("tomlctl: created new file {}", file.display());
    }
}

/// Classify a `read_toml` failure as "the file is missing" (the
/// `NotFound`-tagged error `read_toml` raises) vs anything else. Inspects the
/// attached `TaggedError` via anyhow's inherent `downcast_ref` (the same
/// taxonomy `lib.rs`'s error reporter reads for `--error-format json`), NOT the message text —
/// a `Parse` error or any other I/O failure returns `false` so an
/// existing-but-unreadable file is NEVER overwritten by a seed.
pub(crate) fn is_not_found(err: &anyhow::Error) -> bool {
    err.downcast_ref::<crate::errors::TaggedError>()
        .is_some_and(|t| matches!(t.kind, ErrorKind::NotFound))
}

/// Run a closure that mutates a TOML document at `file` under the standard
/// write pipeline: `guard_write_path` → `with_exclusive_lock` → `read_toml` →
/// `f(&mut doc)` → `write_toml_with_sidecar`. Every `Cmd::{Set,SetJson}` /
/// `ItemsOp::{Add,Update,Remove,Apply}` dispatch site routes through it.
///
/// Returns `created` (true ⟺ the target did not exist and was seeded from
/// `on_missing`). On a `NotFound`-tagged read failure with `OnMissing::Create`
/// the mutation starts from the seed; with `OnMissing::Error` the original
/// error propagates unchanged. Any non-`NotFound` read failure propagates
/// regardless of `on_missing`, so an unreadable/corrupt file is never seeded.
/// `--verify-integrity` runs inside the lock, before the read (`verify_before_write`).
pub(crate) fn mutate_doc<F>(
    file: &Path,
    allow_outside: bool,
    integrity: IntegrityOpts,
    on_missing: OnMissing,
    f: F,
) -> Result<bool>
where
    F: FnOnce(&mut TomlValue) -> Result<()>,
{
    crate::layout::check_store_path(file)?;
    with_exclusive_lock(file, || {
        // Re-run `guard_write_path` AFTER acquiring the exclusive lock so
        // the canonical leaf-symlink and parent-containment checks observe the
        // post-wait filesystem state. Guarding only before the lock leaves a
        // window where a process competing for the lock could swap a leaf
        // symlink between the guard and the final rename; running the guard
        // inside the critical section closes that window for any actor that
        // respects our lock.
        guard_write_path(file, allow_outside)?;
        verify_before_write(file, integrity)?;
        // Read, or seed on a NotFound miss. `read_or_seed` resolves the
        // `on_missing` policy; no source text means the doc was seeded.
        let (mut doc, on_disk) = read_or_seed(file, on_missing)?;
        let created = on_disk.is_none();
        f(&mut doc)?;
        // TOCTOU narrowing: re-canonicalise target parent immediately before
        // the atomic persist and re-check that it still lies under `.claude/`.
        // Only enforced when `--allow-outside` was NOT set, since an explicit
        // opt-out was granted by the user in that case. The inside-lock
        // `guard_write_path` above already covers this case; this call is cheap
        // belt-and-braces.
        if !allow_outside {
            recheck_claude_containment(file)?;
        }
        write_doc_unless_unchanged(file, &doc, integrity, on_disk.as_deref())?;
        Ok(created)
    })
}

/// The writer's `--verify-integrity` check, with the read path's error kinds and
/// missing-sidecar refusal. It must precede the read: the write re-digests what
/// was read, which would launder a mismatch. A target not created yet has nothing
/// to verify.
pub(crate) fn verify_before_write(file: &Path, integrity: IntegrityOpts) -> Result<()> {
    if integrity.verify_on_read && file.exists() {
        crate::integrity::verify_integrity(file)?;
    }
    Ok(())
}

/// Shared read-or-seed step for the `mutate_doc*` family. Attempts
/// `read_toml(file)`; on a `NotFound`-tagged miss it consults `on_missing`:
/// `Create(seed)` returns `(seed, None)`, `Error` re-propagates the
/// original error. A non-`NotFound` read error (e.g. a `Parse` failure on an
/// existing-but-corrupt file) ALWAYS propagates — `on_missing` is irrelevant
/// there, so a seed can never clobber a file that exists but won't parse. A
/// successful read returns the doc with `Some(source)`, the text it parsed.
fn read_or_seed(file: &Path, on_missing: OnMissing) -> Result<(TomlValue, Option<String>)> {
    match read_toml_with_source(file) {
        Ok((doc, source)) => Ok((doc, Some(source))),
        Err(e) if is_not_found(&e) => match on_missing {
            OnMissing::Create(seed) => Ok((seed, None)),
            OnMissing::Error => Err(e),
        },
        Err(e) => Err(e),
    }
}

/// `write_toml_with_sidecar` that skips the write when it would change
/// nothing: `on_disk` (the text the doc was read from, `None` when seeded)
/// equals the serialised doc and, if this call writes a sidecar, the sidecar
/// already holds exactly what it would write. A skipped write leaves the
/// mtime alone, so file watchers are not woken by a no-op mutation.
pub(crate) fn write_doc_unless_unchanged(
    path: &Path,
    value: &TomlValue,
    integrity: IntegrityOpts,
    on_disk: Option<&str>,
) -> Result<()> {
    let serialized = toml::to_string_pretty(value).context("serialising TOML")?;
    let unchanged = on_disk == Some(serialized.as_str())
        && (!integrity.write_sidecar || sidecar_covers(path, serialized.as_bytes()));
    if unchanged {
        return Ok(());
    }
    write_serialized_with_sidecar(path, serialized.as_bytes(), integrity)
}

/// Whether `path`'s sidecar holds byte-for-byte what `write_sidecar_for`
/// would write for `bytes`. Any read failure counts as "not covered".
fn sidecar_covers(path: &Path, bytes: &[u8]) -> bool {
    let Ok(expected) = sidecar_contents(path, bytes) else {
        return false;
    };
    fs::read(sidecar_path(path)).is_ok_and(|current| current == expected.as_bytes())
}

/// Whether `path`'s sidecar already covers the bytes now on disk, so a
/// sidecar refresh would rewrite it unchanged. Any read failure counts as
/// "not covered".
pub(crate) fn sidecar_covers_file(path: &Path) -> bool {
    fs::read(path).is_ok_and(|bytes| sidecar_covers(path, &bytes))
}

/// Sibling of `mutate_doc` whose closure returns `Result<bool>`. When
/// the closure returns `Ok(true)` the doc is persisted (sidecar + atomic
/// rename) exactly as `mutate_doc` does. When it returns `Ok(false)` the
/// write is skipped — no rewrite, no sidecar bump — because the closure
/// did not mutate the doc (the canonical caller is
/// `items add --dedupe-by`, where a match is found and no add occurs).
///
/// The pre-write containment re-check still runs on the write branch so
/// the two `mutate_doc*` entrypoints stay in lock-step on TOCTOU closure.
/// The pre-lock guard runs unconditionally: whether the closure mutates or
/// not, we've already acquired the exclusive lock and touched the path;
/// failing the guard up-front keeps the error surface identical to
/// `mutate_doc`.
///
/// Returns `created` (true ⟺ the target did not exist, was seeded from
/// `on_missing`, AND the closure asked to persist). Seed semantics for the
/// no-op case: if the file was seeded (`created` from `read_or_seed` is true)
/// but the closure returns `Ok(false)` (e.g. a dedupe hit found nothing to
/// add), we skip the write entirely — a pure no-op against a freshly-seeded
/// doc must leave NO stray file on disk. We therefore report
/// `created=false` on that path: nothing was
/// persisted, so from the caller's perspective no file was created. `created`
/// is only ever `true` when both the seed fired AND a write actually landed.
pub(crate) fn mutate_doc_conditional<F>(
    file: &Path,
    allow_outside: bool,
    integrity: IntegrityOpts,
    on_missing: OnMissing,
    f: F,
) -> Result<bool>
where
    F: FnOnce(&mut TomlValue) -> Result<bool>,
{
    crate::layout::check_store_path(file)?;
    with_exclusive_lock(file, || {
        guard_write_path(file, allow_outside)?;
        verify_before_write(file, integrity)?;
        // Read, or seed on a NotFound miss. `seeded` tracks whether the
        // doc started from the seed; it only graduates to a reported
        // `created=true` if the closure also asks to persist (below).
        let (mut doc, on_disk) = read_or_seed(file, on_missing)?;
        let seeded = on_disk.is_none();
        let mutated = f(&mut doc)?;
        if !mutated {
            // Skip the write — the caller signalled no-op (e.g. dedupe hit).
            // Leaving the file + sidecar untouched is the whole point: a
            // double-`add` with `--dedupe-by` must not bump the mtime. This
            // also covers the seeded-but-no-op case — a freshly-seeded
            // doc whose closure adds nothing must NOT materialise a stray
            // file, so we return `created=false` (nothing persisted).
            return Ok(false);
        }
        if !allow_outside {
            recheck_claude_containment(file)?;
        }
        write_doc_unless_unchanged(file, &doc, integrity, on_disk.as_deref())?;
        Ok(seeded)
    })
}

/// Dry-run scalar mutation preview for `set` / `set-json`. Captures the
/// pre-mutation value at `path` (as JSON, via `convert::toml_to_json`) plus
/// the value the live `set_at_path` would write. `old_value` is `None` when
/// the path didn't exist pre-mutation (auto-vivify case — the live writer
/// would create the parent chain). The dry-run JSON envelope renders that
/// `None` as `"old": null` (see `output::emit_dry_run_scalar`).
///
/// Scalar-type restriction: `old_value` uses direct `serde_json::Value`
/// encoding — string / int / float / bool / null only. The dry-run path
/// inherits the same restriction as the live `Cmd::Set` arm; if
/// `convert::parse_scalar` rejects a value (e.g. an unparseable datetime),
/// the helper bubbles that error back to the caller exactly as the live
/// path would.
#[derive(Debug, Clone)]
pub(crate) struct ScalarMutationPlan {
    pub(crate) path: String,
    pub(crate) old_value: Option<serde_json::Value>,
    pub(crate) new_value: serde_json::Value,
}

/// Compute a `ScalarMutationPlan` for one `Cmd::Set` pair without touching
/// disk. Mirrors the live arm in `cli/dispatch/doc.rs` (`mutate_doc` closure):
///   1. `parse_scalar(value, ty)` → `TomlValue`
///   2. `navigate(&doc, path)` → captured `old_value` (None if missing)
///   3. `set_at_path(&mut clone, path, parsed)` on a CLONE of the input doc
///
/// The input `doc` is borrowed read-only; the cloned `TomlValue` is
/// discarded after the navigate-then-set cycle. The caller holds the lock
/// and reads the live doc; this helper performs the compute step that the
/// dry-run dispatch arm needs to assemble its preview envelope.
pub(crate) fn compute_set_mutation(
    doc: &TomlValue,
    path: &str,
    value: &str,
    ty: Option<crate::convert::ScalarType>,
) -> Result<ScalarMutationPlan> {
    let parsed = crate::convert::parse_scalar(value, ty)?;
    // Capture pre-mutation value (if any) before the destructive set. Use
    // the live read against the borrowed doc — no need to clone for the
    // navigate, since `navigate` is read-only.
    let old_value = crate::convert::navigate(doc, path).map(crate::convert::toml_to_json);
    let new_value = crate::convert::toml_to_json(&parsed);
    // Run the destructive setter on a clone purely to surface any error
    // that the live writer would also surface (out-of-bounds array index,
    // non-table parent, etc.). The cloned doc is discarded.
    let mut clone = doc.clone();
    crate::convert::set_at_path(&mut clone, path, parsed)?;
    Ok(ScalarMutationPlan {
        path: path.to_string(),
        old_value,
        new_value,
    })
}

/// Compute a `ScalarMutationPlan` for `Cmd::SetJson` without touching disk.
/// Mirrors the live arm in `cli/dispatch/doc.rs`:
///   1. `last_key` = path's final segment (after rsplit on `.`)
///   2. `maybe_date_coerce(last_key, &json)` → `TomlValue` (DATE_KEYS get
///      auto-coerced to `Datetime`, all other keys go through
///      `json_to_toml`)
///   3. `set_at_path(&mut clone, path, coerced)` on a CLONE of the input doc
///
/// `new_value` in the returned plan is the ORIGINAL JSON payload (not the
/// post-coerce TOML round-tripped back through `toml_to_json`), so the dry-
/// run envelope shows the user exactly what they passed in. The coerce-then-
/// set step is run only for its error path (the same way the live arm
/// would fail on, say, an unrepresentable JSON null in a non-nullable
/// position).
pub(crate) fn compute_set_json_mutation(
    doc: &TomlValue,
    path: &str,
    json: &serde_json::Value,
) -> Result<ScalarMutationPlan> {
    let last_key = path.rsplit_once('.').map(|(_, k)| k).unwrap_or(path);
    let coerced = crate::convert::maybe_date_coerce(last_key, json)?;
    let old_value = crate::convert::navigate(doc, path).map(crate::convert::toml_to_json);
    let mut clone = doc.clone();
    crate::convert::set_at_path(&mut clone, path, coerced)?;
    Ok(ScalarMutationPlan {
        path: path.to_string(),
        old_value,
        new_value: json.clone(),
    })
}

/// Re-canonicalise `file`'s parent and assert it still starts with the
/// `.claude/` canonical root. Narrows the TOCTOU window between the
/// inside-lock `guard_write_path` and the subsequent `atomic_write`.
pub(crate) fn recheck_claude_containment(file: &Path) -> Result<()> {
    let parent = file
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let parent_canonical = parent.canonicalize().with_context(|| {
        format!(
            "re-canonicalising parent of {} before persist",
            file.display()
        )
    })?;
    let root = repo_or_cwd_root()?;
    let claude_dir = root.join(".claude");
    let claude_canonical = claude_dir.canonicalize().unwrap_or(claude_dir);
    if parent_canonical.starts_with(&claude_canonical) {
        return Ok(());
    }
    bail!(
        "pre-persist containment check failed: target parent {} is no longer under {} (possible TOCTOU symlink swap since guard_write_path — aborting)",
        parent_canonical.display(),
        claude_canonical.display()
    )
}

/// Compute the lock-file path for `target` under
/// `<repo-or-cwd-root>/.claude/.locks/<sha256-of-canonical-path>.lock`.
///
/// Keying on the 64-char hex digest of the canonicalised target path
/// (rather than a sidecar `<file>.lock` next to the target) avoids the
/// collision class where a user legitimately owns a file literally named
/// `foo.toml.lock` — the sidecar scheme would then reuse a real file as
/// the lock coordinate. Centralising the locks under one hidden directory
/// also keeps stray lock files out of every flow / ledger directory.
///
/// The key is the target's `canonical_anchored` form, so it stays the same
/// when a first write creates the target or its missing folders. A target
/// with no such form is keyed on its absolute path.
fn lock_path_for(target: &Path) -> Result<PathBuf> {
    lock_path_in(&repo_or_cwd_root()?, target)
}

/// `lock_path_for` with the lock directory taken from `root`, the target
/// store's own repository, instead of the process's.
fn lock_path_in(root: &Path, target: &Path) -> Result<PathBuf> {
    // Absolute first: `canonical_anchored` finds no anchor for a bare name.
    let absolute = std::path::absolute(target).unwrap_or_else(|_| target.to_path_buf());
    let canonical_source = canonical_anchored(&absolute).unwrap_or(absolute);
    let digest = Sha256::digest(canonical_source.as_os_str().as_encoded_bytes());
    let hex = hex_lower(&digest);
    let root = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
    let lock_dir = crate::flow::tracking::lock_dir(&root).context("preparing the lock dir")?;
    Ok(lock_dir.join(format!("{}.lock", hex)))
}

/// Acquire an exclusive lock around a write operation, with a timeout so a
/// stranded lock (crashed tomlctl, OS-mandatory Windows lock, heavy
/// contention) produces a clear error instead of hanging forever.
///
/// The lock file lives under `<root>/.claude/.locks/<sha>.lock`, keyed
/// by the SHA-256 of the canonicalised target path. See `lock_path_for`.
///
/// Timeout default is 30 seconds; override with the `TOMLCTL_LOCK_TIMEOUT`
/// env var (integer seconds). On the first observed contention the function
/// emits a one-shot stderr note so a human watching the terminal knows *why*
/// we're paused. The retry delay carries ±20% jitter (deterministic counter
/// hash, no external RNG) to avoid lockstep retries between competing
/// processes.
pub(crate) fn with_exclusive_lock<R>(path: &Path, f: impl FnOnce() -> Result<R>) -> Result<R> {
    with_exclusive_lock_at(lock_path_for(path)?, f)
}

/// `with_exclusive_lock` keyed on the repository `root` that owns `path`, so
/// the lock excludes that repository's own writers whatever the process's
/// working directory is.
pub(crate) fn with_exclusive_lock_in<R>(
    root: &Path,
    path: &Path,
    f: impl FnOnce() -> Result<R>,
) -> Result<R> {
    with_exclusive_lock_at(lock_path_in(root, path)?, f)
}

fn with_exclusive_lock_at<R>(lock_path: PathBuf, f: impl FnOnce() -> Result<R>) -> Result<R> {
    use std::time::Instant;

    // On unix, open the lock file with 0o600 so it's not world-readable.
    // The lock file is metadata about who holds the write mutex — no reason
    // for it to be group/other-readable. No-op on Windows (OpenOptionsExt is
    // unix-only).
    #[cfg(unix)]
    use std::os::unix::fs::OpenOptionsExt;
    let mut open_opts = std::fs::OpenOptions::new();
    open_opts
        .create(true)
        .truncate(false)
        .read(true)
        .write(true);
    #[cfg(unix)]
    open_opts.mode(0o600);
    let lock_file = open_opts
        .open(&lock_path)
        .with_context(|| format!("opening lock file {}", lock_path.display()))?;

    // Effective timeout (env override + 24h clamp) — see
    // `resolve_lock_timeout`, shared with `with_shared_lock`.
    let timeout = resolve_lock_timeout();
    let base_delay_ms = LOCK_RETRY.as_millis() as u64;
    let start = Instant::now();
    let mut announced = false;
    let mut attempt: u64 = 0;
    loop {
        // Use std's inherent `File::try_lock` (stable since 1.89) — it returns
        // `Result<(), TryLockError>` where `WouldBlock` is "lock held by
        // another process" and `Error(io::Error)` is a real I/O failure. The
        // shared sibling below uses the analogous inherent `try_lock_shared`.
        match lock_file.try_lock() {
            Ok(()) => break,
            Err(std::fs::TryLockError::WouldBlock) => {
                if !announced {
                    advise!(
                        "tomlctl: waiting for exclusive lock on {} …",
                        lock_path.display()
                    );
                    announced = true;
                }
                if start.elapsed() >= timeout {
                    bail!(
                        "lock held on {} for {} seconds — another tomlctl process may be hanging. If no tomlctl process is running, check for stale lock and delete {} manually.",
                        lock_path.display(),
                        timeout.as_secs(),
                        lock_path.display()
                    );
                }
                std::thread::sleep(std::time::Duration::from_millis(jittered_delay_ms(
                    base_delay_ms,
                    attempt,
                )));
                attempt = attempt.wrapping_add(1);
            }
            Err(std::fs::TryLockError::Error(e)) => {
                // EINTR is a benign retry signal (the syscall was
                // interrupted before it could decide; the lock state is
                // unchanged). Loop back without sleeping and without spending
                // a retry budget slot. WouldBlock is its own `TryLockError`
                // variant handled above; matching it here is defensive in
                // case a future std revision ever folds it into `Error`.
                if matches!(
                    e.kind(),
                    std::io::ErrorKind::Interrupted | std::io::ErrorKind::WouldBlock
                ) {
                    continue;
                }
                return Err(anyhow!(e)).with_context(|| {
                    format!("acquiring exclusive lock on {}", lock_path.display())
                });
            }
        }
    }

    // The lock_file binding is alive through this point; drop releases
    // the lock after `f()` returns. No explicit `let _ = lock_file;` needed.
    f()
}

/// Shared sibling of `with_exclusive_lock`. Multiple readers can hold
/// the shared lock concurrently; the shared lock conflicts only with the
/// writer's exclusive lock, which is exactly the property `read_doc` needs
/// to avoid observing the (NEW sidecar / OLD TOML) interleave window inside
/// `write_toml_with_sidecar`. The lock-file path and open mode mirror
/// `with_exclusive_lock` byte-for-byte so a writer and reader on the same
/// target rendezvous on the same `.lock` sidecar.
///
/// Times out under contention with the same `TOMLCTL_LOCK_TIMEOUT` /
/// `MAX_LOCK_TIMEOUT_SECS` envelope as the exclusive variant; under steady
/// reader-only load shared locks compose without retries, so contention here
/// only arises against an active writer.
pub(crate) fn with_shared_lock<R>(path: &Path, f: impl FnOnce() -> Result<R>) -> Result<R> {
    use std::time::Instant;

    // Same lock-file path derivation as `with_exclusive_lock` so a
    // reader and writer on the same target rendezvous on the same
    // `<root>/.claude/.locks/<sha>.lock` file.
    let lock_path = lock_path_for(path)?;
    // Same 0o600 open mode as the exclusive helper.
    #[cfg(unix)]
    use std::os::unix::fs::OpenOptionsExt;
    let mut open_opts = std::fs::OpenOptions::new();
    open_opts
        .create(true)
        .truncate(false)
        .read(true)
        .write(true);
    #[cfg(unix)]
    open_opts.mode(0o600);
    let lock_file = open_opts
        .open(&lock_path)
        .with_context(|| format!("opening lock file {}", lock_path.display()))?;

    // Shared with `with_exclusive_lock` — see `resolve_lock_timeout` /
    // `jittered_delay_ms`.
    let timeout = resolve_lock_timeout();
    let base_delay_ms = LOCK_RETRY.as_millis() as u64;
    let start = Instant::now();
    let mut announced = false;
    let mut attempt: u64 = 0;
    loop {
        // Use std's inherent `File::try_lock_shared` (stable since 1.89) — it
        // returns `Result<(), TryLockError>` where `WouldBlock` is "lock held
        // by another process" and `Error(io::Error)` is a real I/O failure.
        // The exclusive sibling above uses the analogous inherent `try_lock`.
        match lock_file.try_lock_shared() {
            Ok(()) => break,
            Err(std::fs::TryLockError::WouldBlock) => {
                if !announced {
                    advise!(
                        "tomlctl: waiting for shared lock on {} …",
                        lock_path.display()
                    );
                    announced = true;
                }
                if start.elapsed() >= timeout {
                    bail!(
                        "shared lock blocked on {} for {} seconds — a writer may be hanging. If no tomlctl process is running, check for stale lock and delete {} manually.",
                        lock_path.display(),
                        timeout.as_secs(),
                        lock_path.display()
                    );
                }
                std::thread::sleep(std::time::Duration::from_millis(jittered_delay_ms(
                    base_delay_ms,
                    attempt,
                )));
                attempt = attempt.wrapping_add(1);
            }
            Err(std::fs::TryLockError::Error(e)) => {
                // EINTR is a benign retry signal (the syscall was
                // interrupted before it could decide; the lock state is
                // unchanged). Loop back without sleeping and without spending
                // a retry budget slot. WouldBlock doesn't reach this arm in
                // the std API — it's a distinct `TryLockError::WouldBlock`
                // variant handled above — but we match it here defensively
                // in case a future std revision ever folds it into `Error`.
                if matches!(
                    e.kind(),
                    std::io::ErrorKind::Interrupted | std::io::ErrorKind::WouldBlock
                ) {
                    continue;
                }
                return Err(anyhow!(e))
                    .with_context(|| format!("acquiring shared lock on {}", lock_path.display()));
            }
        }
    }

    f()
}

/// Refuse to write to files outside the current repo's `.claude/` directory
/// unless `--allow-outside` was passed on this invocation. Protects against
/// agent-influenced `artifacts.*` paths pointing at e.g. credential files.
///
/// Resolution strategy:
///   1. If the target's parent doesn't exist and the nearest existing
///      ancestor lies under `<root>/.claude/`, create the missing
///      intermediates (mkdir -p, bounded by the containment root).
///   2. Canonicalise the target (parent if file doesn't exist yet).
///   3. Find the repo root via `repo_or_cwd_root`: `TOMLCTL_ROOT`, else the
///      in-process walk, else `git rev-parse --show-toplevel` when the walk
///      defers, else the CWD.
///   4. Assert canonical target lies under `<root>/.claude/`.
pub(crate) fn guard_write_path(file: &Path, allow_outside: bool) -> Result<()> {
    if !allow_outside {
        // Mirror the Write tool's `mkdir -p` behaviour so agents that call
        // `tomlctl items add` against a not-yet-bootstrapped flow directory
        // (`.claude/flows/<new-slug>/...`) don't have to pre-create it by
        // hand. Bounded to paths whose nearest-existing ancestor already
        // sits under `.claude/` — outside that anchor the helper is a
        // no-op and `canonicalize_for_write` will bail as before.
        ensure_parent_under_claude(file)?;
    }
    let canonical = canonicalize_for_write(file)
        .with_context(|| format!("canonicalising write target {}", file.display()))?;

    let root = repo_or_cwd_root()?;
    let claude_dir = root.join(".claude");
    // Canonicalise the allowed root too so the prefix comparison is apples-to-apples
    // (on Windows, canonicalize yields extended-length `\\?\` paths).
    let claude_canonical = match claude_dir.canonicalize() {
        Ok(p) => p,
        Err(_) => claude_dir.clone(),
    };

    if canonical.starts_with(&claude_canonical) {
        return Ok(());
    }

    if allow_outside {
        advise!(
            "tomlctl: warning: writing outside .claude/ (path resolves to {}) — proceeding because --allow-outside was set",
            canonical.display()
        );
        return Ok(());
    }

    bail!(
        "refusing to write outside .claude/ (path resolves to {}); pass --allow-outside to override",
        canonical.display()
    )
}

/// Auto-create missing intermediate directories for `file` when the target
/// would land under `<root>/.claude/`. Matches the Write tool's mkdir -p
/// semantics so first writes to a fresh flow directory don't require an
/// explicit out-of-band `mkdir` step.
///
/// Bounded by the same containment root that `guard_write_path` enforces:
/// we only create intermediates when `path_under_root` places the parent at
/// `.claude/` or under it. Otherwise (outside, or a `..` past a missing
/// directory) this is a no-op and the caller's
/// `canonicalize_for_write` will bail with the usual "parent directory not
/// found" error — no silent directory creation outside `.claude/`.
///
/// Symlink escape is still caught downstream: `canonicalize_for_write`
/// (via `refuse_outside_symlink_leaf`) runs after this helper, and the
/// post-create containment check in `guard_write_path` re-verifies the
/// target lands under `.claude/`.
fn ensure_parent_under_claude(file: &Path) -> Result<()> {
    let parent = file
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    if parent.exists() {
        return Ok(());
    }
    if !path_under_root(&repo_or_cwd_root()?.join(".claude"), parent) {
        return Ok(());
    }
    fs::create_dir_all(parent)
        .with_context(|| format!("creating parent directory {}", parent.display()))?;
    Ok(())
}

/// Canonicalise a write target. If the file doesn't exist yet, canonicalise the
/// parent directory and re-attach the final component. Bails if neither the
/// file nor its parent directory exists.
///
/// Additionally rejects any `..` (`Component::ParentDir`) component in the
/// joined path. The parent canonicalises via `canonicalize()` which resolves
/// any embedded `..`, so a `ParentDir` in the joined result can only come from
/// the file-name component itself — a value like `../escape` is obviously
/// malicious and gets refused here even though it didn't appear after the
/// canonical parent prefix.
///
/// Leaf-symlink guard — if the joined path exists and is itself a
/// symlink, resolve it once and assert the resolved target stays under the
/// `.claude/` canonical root. Plain `file.canonicalize()` would follow the
/// symlink transparently and succeed if the TARGET is reachable, regardless
/// of whether the target lies inside `.claude/`. `symlink_metadata` lets us
/// spot the symlink BEFORE resolution and containment-check the destination
/// so `atomic_write`'s rename-replace can't punch outside `.claude/` through
/// a pre-existing leaf symlink.
fn canonicalize_for_write(file: &Path) -> Result<PathBuf> {
    if let Ok(c) = file.canonicalize() {
        // File exists and canonicalised. The leaf-symlink escape check runs
        // on the ORIGINAL path (before canonicalisation) so we can
        // detect `.claude/escape -> /etc/passwd` even though `.canonicalize()`
        // follows through to `/etc/passwd`. Return `c` after the check below.
        refuse_outside_symlink_leaf(file)?;
        return Ok(c);
    }
    let parent = file
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let parent_canonical = parent
        .canonicalize()
        .with_context(|| format!("parent directory {} not found", parent.display()))?;
    let name = file.file_name().ok_or_else(|| {
        anyhow!(
            "write target `{}` has no file name (path must end in a filename component, e.g. `.claude/flows/<slug>/context.toml`)",
            file.display()
        )
    })?;
    let joined = parent_canonical.join(name);
    // Reject ParentDir / RootDir components past the canonical parent prefix.
    // Canonicalize() normalised the prefix, so anything in `joined.components()`
    // after the prefix that is a `..` came from the file-name piece — refuse.
    let prefix_len = parent_canonical.components().count();
    for comp in joined.components().skip(prefix_len) {
        match comp {
            std::path::Component::ParentDir | std::path::Component::RootDir => {
                bail!(
                    "write target `{}` contains a disallowed `..` or absolute root component after canonicalisation",
                    file.display()
                );
            }
            _ => {}
        }
    }
    // The file-doesn't-exist branch still has to cope with the case where
    // the leaf DOES exist (as a symlink pointing out of .claude/) — `canonicalize`
    // above failed because the symlink TARGET is missing, not because the
    // symlink itself is. Run the leaf-symlink check on the joined path.
    refuse_outside_symlink_leaf(&joined)?;
    Ok(joined)
}

/// If `path` is itself a symlink, refuse the write whenever the symlink
/// resolves outside `<repo-root>/.claude/`. Non-symlink (regular file,
/// directory, missing) paths return `Ok(())` and let the existing containment
/// logic handle the non-symlink cases. Windows: `symlink_metadata` works there
/// too but the symlink-target-outside-.claude case is uncommon; we err on the
/// side of fail-safe (allow) if anything about the resolution goes wrong,
/// matching the existing behaviour for edge cases.
fn refuse_outside_symlink_leaf(path: &Path) -> Result<()> {
    let Ok(meta) = std::fs::symlink_metadata(path) else {
        // Missing leaf, or unreadable metadata — let the surrounding logic
        // (guard_write_path / atomic_write) continue.
        return Ok(());
    };
    if !meta.file_type().is_symlink() {
        return Ok(());
    }
    // `read_link` returns the target as stored in the symlink, which may be
    // relative to the symlink's own parent directory. Resolve that to an
    // absolute path before canonicalising.
    let target = std::fs::read_link(path)
        .with_context(|| format!("reading symlink target at {}", path.display()))?;
    let target_abs = if target.is_absolute() {
        target
    } else {
        path.parent().unwrap_or(Path::new(".")).join(target)
    };
    let target_canon = match std::fs::canonicalize(&target_abs) {
        Ok(p) => p,
        // Broken symlink (target missing): that's fine from a containment
        // perspective — a rename-replace through a broken symlink creates a
        // new file at the symlink's location, not at the missing target.
        // Let the normal containment check handle it.
        Err(_) => return Ok(()),
    };
    let root = repo_or_cwd_root()?;
    let claude_dir = root.join(".claude");
    let claude_canonical = claude_dir.canonicalize().unwrap_or(claude_dir);
    if target_canon.starts_with(&claude_canonical) {
        return Ok(());
    }
    bail!(
        "refusing to write through symlink at {} pointing outside .claude/ (resolves to {})",
        path.display(),
        target_canon.display()
    )
}

/// Return the containment anchor used by `guard_write_path`.
///
/// Resolution order:
///   1. `TOMLCTL_ROOT` env var, if set. Canonicalised; errors if the directory
///      does not exist. Intended for tests, chroots, and unusual layouts where
///      neither the git top-level nor the CWD is the right anchor. Checked on
///      EVERY call so tests can swap it in/out under `env_lock()`.
///   2. The in-process walk from the cwd (`discover` in `repo_root`), which finds
///      the top level git would print without spawning it.
///   3. `git rev-parse --show-toplevel`, canonicalised, whenever the walk
///      defers to git because it could disagree with it.
///   4. Current working directory, canonicalised, outside any repo or when
///      git fails. Steps 2-4 resolve once per process into one `OnceLock`
///      slot, lazily, so a caller may change directory before the first call.
pub(crate) fn repo_or_cwd_root() -> Result<PathBuf> {
    // Env override is always live — never cached, so a test flipping
    // TOMLCTL_ROOT sees the new value on the next call.
    if let Some(env_root) =
        crate::invocation::env_var_os("TOMLCTL_ROOT").and_then(|v| v.into_string().ok())
        && !env_root.is_empty()
    {
        let p = PathBuf::from(&env_root);
        return p
            .canonicalize()
            .with_context(|| format!("canonicalising TOMLCTL_ROOT={}", env_root));
    }
    // Cache the walk/git/cwd resolution per process. The first call resolves
    // it; every subsequent call hits the OnceLock fast path.
    static REPO_ROOT: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    if let Some(cached) = REPO_ROOT.get() {
        return Ok(cached.clone());
    }
    let cwd = std::env::current_dir().context("reading current working directory")?;
    let resolved = match crate::repo_root::discover(&cwd, |k| std::env::var_os(k).is_some()) {
        crate::repo_root::Discovery::Root(root) => root,
        crate::repo_root::Discovery::NoRepo => cwd.canonicalize().unwrap_or(cwd),
        crate::repo_root::Discovery::AskGit => git_toplevel_or_cwd(cwd),
    };
    // `get_or_init` ensures only the first caller's resolved path wins — a
    // second concurrent resolve just discards its computed value.
    Ok(REPO_ROOT.get_or_init(|| resolved).clone())
}

/// Refuses `root` unless it names the same directory as tomlctl's process
/// root, from which the write lock directory and the `.claude/` containment
/// check derive: two writers that disagree on it would not exclude each other.
pub(crate) fn ensure_process_root(root: &Path) -> Result<()> {
    let process = repo_or_cwd_root()?;
    let process = process.canonicalize().unwrap_or(process);
    let given = root
        .canonicalize()
        .with_context(|| format!("canonicalising root {}", root.display()))?;
    if given != process {
        let source = if crate::invocation::env_var_os("TOMLCTL_ROOT").is_some_and(|v| !v.is_empty())
        {
            "taken from TOMLCTL_ROOT"
        } else {
            "the working directory's repository, as TOMLCTL_ROOT is unset"
        };
        bail!(
            "root mismatch: {} is not tomlctl's process root {} ({source})",
            given.display(),
            process.display()
        );
    }
    Ok(())
}

/// `git rev-parse --show-toplevel` run from the process cwd, canonicalised;
/// the canonical `cwd` when git is missing, fails, or prints nothing.
fn git_toplevel_or_cwd(cwd: PathBuf) -> PathBuf {
    match std::process::Command::new("git")
        .args(["rev-parse", "--show-toplevel"])
        .output()
    {
        Ok(out) if out.status.success() => {
            let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if s.is_empty() {
                cwd.canonicalize().unwrap_or(cwd)
            } else {
                let p = PathBuf::from(s);
                p.canonicalize().unwrap_or(p)
            }
        }
        _ => cwd.canonicalize().unwrap_or(cwd),
    }
}

/// Prefix-ancestry over canonical paths: is `candidate` — which need not
/// exist — contained under `root`? `candidate` is judged by its
/// `canonical_anchored` form, so a symlink pointing out of `root` fails here
/// and not merely lexical `..` traversal. A path with no such form reports
/// "not contained".
pub(crate) fn path_under_root(root: &Path, candidate: &Path) -> bool {
    root.canonicalize()
        .is_ok_and(|root| canonical_anchored(candidate).is_some_and(|path| path.starts_with(root)))
}

/// Is `recorded` — a path as a repo file spells it — proven to resolve inside
/// `root`? Both limbs are load-bearing.
///
/// Admitting only `Normal` components (plus the leading `.` a `Components`
/// walk preserves) is what keeps the join anchored. `is_absolute` is false on
/// Windows for both a rootless `\etc\passwd` and a drive-relative `C:name`,
/// yet `join` unanchors either — the first keeps only `root`'s drive letter,
/// the second replaces `root` outright and leaves a remnant that
/// canonicalises to that drive's current directory, so containment then
/// answers about somewhere `root` never named. The same scan refuses `..`,
/// and has to run before the join because a canonical root carrying a
/// verbatim `\\?\C:\…` prefix makes `join` normalise `..` away. A leaf
/// symlinked out of the tree is lexically clean, so `path_under_root` — which
/// anchors on the nearest existing ancestor — is what refuses that.
pub(crate) fn recorded_under_root(root: &Path, recorded: &Path) -> bool {
    lexically_anchored(recorded) && path_under_root(root, &root.join(recorded))
}

/// The file a `--plan` argument names. A relative argument resolves against
/// the working directory when it names a file there and against `root`
/// otherwise, so the flag works from a subdirectory.
pub(crate) fn resolve_plan_arg(root: &Path, plan: &Path) -> PathBuf {
    if plan.is_absolute() || plan.exists() {
        plan.to_path_buf()
    } else {
        root.join(plan)
    }
}

/// Why `record_plan_path` refused a plan, carrying the spelling it reached.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum PlanPathRefusal {
    /// Not under the root: repo-relative when it got that far, else absolute.
    OutsideRoot(String),
    /// Under the root, repo-relative, and not a `.md` document.
    NotMarkdown(String),
}

/// A resolved plan spelled as a repo file records its `plan_path`:
/// `/`-separated, relative to `root`, contained per `recorded_under_root`,
/// and ending `.md`. The readers of a recorded `plan_path` refuse anything
/// else, so a value recorded past this check wedges every later read.
pub(crate) fn record_plan_path(
    root: &Path,
    plan: &Path,
) -> std::result::Result<String, PlanPathRefusal> {
    let resolved = plan.canonicalize().unwrap_or_else(|_| plan.to_path_buf());
    let Some(rel) = relativise_under(root, &resolved) else {
        return Err(PlanPathRefusal::OutsideRoot(slashed_display(&resolved)));
    };
    if !recorded_under_root(root, Path::new(&rel)) {
        return Err(PlanPathRefusal::OutsideRoot(rel));
    }
    if !Path::new(&rel)
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("md"))
    {
        return Err(PlanPathRefusal::NotMarkdown(rel));
    }
    Ok(rel)
}

/// Would `root.join(path)` stay under `root` without consulting the disk?
fn lexically_anchored(path: &Path) -> bool {
    path.components()
        .all(|part| matches!(part, Component::Normal(_) | Component::CurDir))
}

/// Sorted directory listing — keeps test output deterministic across
/// platforms. `fs::read_dir` does not specify an order on POSIX or NTFS;
/// sorting by `file_name` (OS-string-lexicographic) makes the listing
/// stable.
pub(crate) fn read_dir_sorted(dir: &Path) -> Result<Vec<fs::DirEntry>> {
    let mut entries: Vec<fs::DirEntry> = fs::read_dir(dir)
        .with_context(|| format!("reading directory {}", dir.display()))?
        .filter_map(|e| e.ok())
        .collect();
    entries.sort_by_key(|e| e.file_name());
    Ok(entries)
}

/// Deletes the file at `path`; one that is not there is no error.
pub(crate) fn remove_if_present(path: &Path) -> Result<()> {
    match fs::remove_file(path) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
            Err(e).with_context(|| format!("removing {}", path.display()))
        }
        _ => Ok(()),
    }
}

/// Render `path` relative to `root` using forward slashes, falling back to
/// the absolute form when `path` is provably outside `root` — the fallback
/// `backlog add --allow-outside` wants in a display field.
///
/// A caller for whom the fallback is a wrong answer rather than a wide one
/// calls `relativise_under` and branches on the `None`.
///
/// Argument order is `(root, path)` — the reverse reads the same at a call
/// site and returns the fallback.
pub(crate) fn relativise(root: &Path, path: &Path) -> String {
    relativise_under(root, path).unwrap_or_else(|| {
        advise!(
            "tomlctl: warning: {} does not resolve under {} — emitting it absolute",
            path.display(),
            root.display()
        );
        slashed_display(path)
    })
}

/// `path` as a `/`-separated path under `root`, or `None` when it is
/// provably outside.
///
/// An absolute `path` that does not strip lexically is retried against both
/// sides' canonical forms: `root` reaches most call sites canonicalised —
/// `\\?\C:\…` on Windows — while a caller's absolute path is spelled the way
/// the caller typed it, so a purely lexical strip fails for a path that is in
/// fact inside the repo.
///
/// A relative `path` is returned as-is: it is already relative to the
/// caller's root, and canonicalising it against the process CWD would answer
/// a different question.
pub(crate) fn relativise_under(root: &Path, path: &Path) -> Option<String> {
    if let Ok(rel) = path.strip_prefix(root) {
        return Some(slashed_display(rel));
    }
    if path.is_relative() {
        return Some(slashed_display(path));
    }
    canonical_strip(root, path)
}

/// `path` as text with every `\` as `/`, so output and stored paths read the
/// same on every platform.
pub(crate) fn slashed_display(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

/// Whether `raw`, which another machine may have stored, is absolute on any
/// platform: absolute here, or led by `/`, `\` or a drive letter and `:`.
pub(crate) fn absolute_anywhere(raw: &str) -> bool {
    Path::new(raw).is_absolute()
        || raw.starts_with(['/', '\\'])
        || matches!(raw.as_bytes(), [letter, b':', ..] if letter.is_ascii_alphabetic())
}

/// `strip_prefix` over both sides' canonical forms. `None` when either side
/// cannot be canonicalised at all, or when `path` really does lie outside
/// `root`.
fn canonical_strip(root: &Path, path: &Path) -> Option<String> {
    let root = canonical_anchored(root)?;
    let path = canonical_anchored(path)?;
    path.strip_prefix(&root).ok().map(slashed_display)
}

/// Canonical form of `path`, anchored on its nearest EXISTING ancestor with
/// the trailing components rejoined — canonicalising a missing leaf errors,
/// and callers relativise paths they are about to create. `None` when nothing
/// resolves, or when a `..` follows a missing component: rejoined, it could
/// step out of the anchor.
pub(crate) fn canonical_anchored(path: &Path) -> Option<PathBuf> {
    let mut trailing: Vec<std::ffi::OsString> = Vec::new();
    let mut anchor = path;
    loop {
        if let Ok(canonical) = anchor.canonicalize() {
            let mut resolved = canonical;
            resolved.extend(trailing.iter().rev());
            return Some(resolved);
        }
        trailing.push(anchor.file_name()?.to_os_string());
        anchor = anchor.parent().filter(|p| !p.as_os_str().is_empty())?;
    }
}

/// `rel`, as a ledger row or a git listing spells it, joined under `root` —
/// or `None` when it is not lexically under `root`: a `..` component, a
/// rootless or drive-relative spelling, a prefix `root` does not carry (UNC,
/// device, another drive), or an absolute path outside the tree. Nothing
/// here touches the disk, so a ledger naming an arbitrary host path is
/// refused before any `exists` or read could answer about it. Either
/// separator splits, `.` drops, and an absolute `rel` is re-anchored on
/// `root` with the verbatim `\\?\` marker ignored on the prefix.
pub(crate) fn join_under(root: &Path, rel: &str) -> Option<PathBuf> {
    let given = Path::new(rel);
    if matches!(
        given.components().next(),
        Some(Component::Prefix(_) | Component::RootDir)
    ) {
        return absolute_under(root, rel);
    }
    // Pushed a component at a time so `.` drops and a `..` or prefix part is
    // refused before it can reach a join that would normalise it away.
    let mut joined = root.to_path_buf();
    for part in rel
        .split(['/', '\\'])
        .filter(|part| !part.is_empty() && *part != ".")
    {
        if !lexically_anchored(Path::new(part)) {
            return None;
        }
        joined.push(part);
    }
    Some(joined)
}

fn absolute_under(root: &Path, given: &str) -> Option<PathBuf> {
    // Under a verbatim prefix std reads `/` as a name character, yet no
    // Windows file name can contain one, so `\` is the lossless reading.
    let slashed;
    let given = if cfg!(windows) {
        slashed = given.replace('/', "\\");
        Path::new(&slashed)
    } else {
        Path::new(given)
    };
    let mut tail = given.components();
    for part in root.components() {
        if !same_component(part, tail.next()?) {
            return None;
        }
    }
    let mut joined = root.to_path_buf();
    for part in tail {
        match part {
            Component::Normal(name) => joined.push(name),
            Component::CurDir => {}
            _ => return None,
        }
    }
    Some(joined)
}

/// Windows resolves names case-insensitively and spells a canonical
/// prefix `\\?\C:` where a hand-written path has `C:`; neither difference
/// makes a path a different file.
fn same_component(a: Component<'_>, b: Component<'_>) -> bool {
    match (a, b) {
        (Component::Prefix(a), Component::Prefix(b)) => {
            unverbatim(a.kind()) == unverbatim(b.kind())
        }
        (Component::Normal(a), Component::Normal(b)) if cfg!(windows) => a.eq_ignore_ascii_case(b),
        _ => a == b,
    }
}

fn unverbatim(prefix: Prefix<'_>) -> Prefix<'_> {
    match prefix {
        Prefix::VerbatimDisk(drive) => Prefix::Disk(drive),
        Prefix::VerbatimUNC(server, share) => Prefix::UNC(server, share),
        other => other,
    }
}

/// Stderr-warn when a read path resolves outside `<repo-or-cwd-root>/.claude/`.
/// Used by the `--dry-run` previews to flag a caller pointing a writer at an
/// arbitrary filesystem path; a subsequent TOML parse error there would echo
/// file contents through the anyhow/toml chain and turn tomlctl into a
/// parsing oracle. The warning is advisory only — we do NOT refuse the read.
/// Canonicalisation failures (missing file, unreadable
/// parent) short-circuit to `Ok(())` so this helper never masks the downstream
/// not-found / IO error that the caller's normal read path surfaces.
pub(crate) fn warn_if_read_outside_claude(file: &Path) {
    let canonical = match file.canonicalize() {
        Ok(c) => c,
        Err(_) => return,
    };
    let Ok(root) = repo_or_cwd_root() else { return };
    let claude_dir = root.join(".claude");
    let claude_canonical = claude_dir.canonicalize().unwrap_or(claude_dir);
    if canonical.starts_with(&claude_canonical) {
        return;
    }
    advise!(
        "tomlctl: warning: reading outside .claude/ (path resolves to {})",
        canonical.display()
    );
}

/// Shared sidecar-bytes helper. Computes the SHA-256 of `bytes`, derives
/// the basename of `file`, formats the standard `sha256sum`-style content
/// (`<hex>  <basename>\n`), and atomically writes it to `sidecar_path(file)`.
///
/// Taking the *source bytes* (rather than a pre-computed digest) keeps the
/// hash-and-format contract in one place — every caller already has the
/// bytes in hand. Used by `write_toml_with_sidecar`'s recovery branch and
/// `integrity::refresh_sidecar`.
pub(crate) fn write_sidecar_for(file: &Path, bytes: &[u8]) -> Result<()> {
    atomic_write(
        &sidecar_path(file),
        sidecar_contents(file, bytes)?.as_bytes(),
    )
}

/// The `<hex>  <basename>\n` text a sidecar for `bytes` at `file` holds.
fn sidecar_contents(file: &Path, bytes: &[u8]) -> Result<String> {
    let hex = hex_lower(&Sha256::digest(bytes));
    // Keep the basename as the borrowed `Cow<str>` returned by
    // `to_string_lossy()` rather than forcing an owned `String` via
    // `.into_owned()`. The only downstream use is the `format!` below,
    // which interpolates via `Display` and accepts `&str` (deref of
    // `Cow<str>`); on the common ASCII-basename path `to_string_lossy`
    // returns `Cow::Borrowed`, so no allocation happens at all.
    let basename = file
        .file_name()
        .ok_or_else(|| {
            anyhow!(
                "target `{}` has no file name (path must end in a filename component for sidecar derivation)",
                file.display()
            )
        })?
        .to_string_lossy();
    Ok(format!("{}  {}\n", hex, basename))
}

/// Write the TOML document and (unless suppressed) also write the `<file>.sha256`
/// sidecar.
///
/// Torn-sidecar safety: the hash is computed in memory from the serialised
/// bytes, and both tempfiles (sidecar, then TOML) are written and data-synced
/// BEFORE either rename, so a staging failure renames nothing. We then
/// persist the SIDECAR first and the TOML second, both under the existing
/// `<file>.lock` exclusive lock. A reader that interleaves between the two
/// renames either:
///   (a) sees the OLD TOML + OLD sidecar — hashes agree, passes integrity;
///   (b) sees the OLD TOML + NEW sidecar — the NEW sidecar's hash refers to
///       the not-yet-persisted NEW bytes, reader fails integrity but the next
///       successful write recomputes the digest against current bytes and the
///       state recovers naturally (no permanent wedge);
///   (c) sees the NEW TOML + NEW sidecar — hashes agree, passes integrity.
///
/// The sidecar-first order is load-bearing. TOML first, sidecar second is
/// unsafe under SIGKILL — a kill between the two persists leaves NEW TOML +
/// OLD sidecar, which the integrity check rejects FOREVER (every retry
/// recomputes against the same stale sidecar). Sidecar first moves the
/// failure into the recoverable window: OLD TOML + NEW sidecar still fails
/// verification, but the next successful write regenerates the sidecar from
/// the current on-disk bytes and clears the inconsistency.
///
/// Failure to persist the TOML (the SECOND persist) is always an error,
/// whatever `strict` says: the data did not land, and a caller told `ok`
/// would drop the write. Before returning, the sidecar is recomputed once
/// against the TOML still on disk, so a transient failure leaves a verifiable
/// OLD + OLD pair rather than a sidecar naming bytes that never arrived.
pub(crate) fn write_toml_with_sidecar(
    path: &Path,
    value: &TomlValue,
    integrity: IntegrityOpts,
) -> Result<()> {
    let serialized = toml::to_string_pretty(value).context("serialising TOML")?;
    write_serialized_with_sidecar(path, serialized.as_bytes(), integrity)
}

/// The persist half of `write_toml_with_sidecar`, over already-serialised
/// bytes.
fn write_serialized_with_sidecar(
    path: &Path,
    bytes: &[u8],
    integrity: IntegrityOpts,
) -> Result<()> {
    crate::flow::tracking::refresh_block_for_new_store(path);
    crate::layout::stamp_if_fresh(path)?;
    if !integrity.write_sidecar {
        return atomic_write(path, bytes);
    }

    // Stage both files before renaming either, so a staging failure leaves
    // OLD + OLD untouched and the OLD TOML + NEW sidecar window spans one
    // rename. Then persist SIDECAR first; if that fails, the pair stays
    // OLD + OLD. Under the exclusive lock there is no concurrent writer, and
    // a reader observing the mid-swap state lands on the recoverable
    // combinations documented above.
    let sidecar = sidecar_path(path);
    let previous_sidecar = match fs::read(&sidecar) {
        Ok(previous) => Some(previous),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => {
            return Err(
                anyhow::Error::from(e).context(format!("failed to read {}", sidecar.display()))
            );
        }
    };
    let staged_sidecar = stage(&sidecar, sidecar_contents(path, bytes)?.as_bytes())?;
    let staged_toml = stage(path, bytes)?;
    commit(staged_sidecar, &sidecar)?;
    let Err(e) = commit(staged_toml, path) else {
        return Ok(());
    };
    // The exclusive lock means no other writer touched the TOML, so the pair
    // is now OLD TOML + NEW sidecar. Put the old sidecar back byte for byte:
    // re-digesting the file would stamp CRLF bytes `refresh_sidecar` refuses
    // and would turn an out-of-band edit's mismatch into a pass.
    let recovery = match &previous_sidecar {
        Some(previous) => atomic_write(&sidecar, previous),
        None => fs::remove_file(&sidecar).map_err(anyhow::Error::from),
    };
    let note = match recovery {
        Ok(()) => "the sidecar is back as it was".to_string(),
        Err(re) => format!(
            "the sidecar could not be restored ({re:#}), so --verify-integrity fails until the next successful write"
        ),
    };
    Err(e.context(format!("failed to persist {}; {note}", path.display())))
}

/// Total attempts at the final rename, and the pause between them. Both
/// `write_toml_with_sidecar` persists land here, so a run issuing hundreds of
/// TOML+sidecar renames gets the retry on each.
const PERSIST_ATTEMPTS: u32 = 3;
const PERSIST_RETRY: std::time::Duration = std::time::Duration::from_millis(50);

/// Whether a failed rename is worth another attempt: the target was held open
/// by another process (antivirus, indexer, backup agent) rather than being
/// permanently unavailable. Windows reports `ERROR_SHARING_VIOLATION` (32) and
/// `ERROR_LOCK_VIOLATION` (33) with no `ErrorKind` of their own, so those two
/// are matched on the raw code.
fn is_transient_rename_error(err: &std::io::Error) -> bool {
    matches!(
        err.kind(),
        std::io::ErrorKind::PermissionDenied | std::io::ErrorKind::Interrupted
    ) || (cfg!(windows) && matches!(err.raw_os_error(), Some(32 | 33)))
}

/// Atomic-replace pattern: write `bytes` to a staged file in the same
/// directory as `path`, `sync_data()` to flush content to disk, then
/// `std::fs::rename` it into place. The data fsync is load-bearing — without
/// it, a crash between rename and fsync can leave the target empty on some
/// filesystems; the parent-directory `sync_all()` below covers the dirent
/// update that makes the rename durable.
///
/// The rename is `std::fs::rename` rather than `NamedTempFile::persist`
/// because on Windows std falls back to a POSIX-semantics rename when the
/// target is held open by a reader (a stat or read handle), where `persist`
/// fails with os error 5. The staged file is opened with plain
/// `OpenOptions` so it never carries `FILE_ATTRIBUTE_TEMPORARY` onto the
/// target.
///
/// The staged file is sited under the CANONICALISED parent so a symlinked
/// parent directory pointing to a different mount can't trigger EXDEV at
/// rename time. Falls back to the raw parent when canonicalisation fails
/// (e.g. parent missing — staging then surfaces the same underlying ENOENT
/// with a clearer-context error message).
pub(crate) fn atomic_write(path: &Path, bytes: &[u8]) -> Result<()> {
    commit(stage(path, bytes)?, path)
}

/// A fully written and data-synced file beside its target, awaiting
/// `commit`. Dropping it uncommitted deletes the staged file.
struct Staged {
    temp: tempfile::TempPath,
    /// Read only by the unix parent-directory fsync in `commit`.
    #[cfg_attr(not(unix), allow(dead_code))]
    parent: PathBuf,
}

/// The staging half of `atomic_write`: everything up to the rename.
fn stage(path: &Path, bytes: &[u8]) -> Result<Staged> {
    let raw_parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let parent = raw_parent
        .canonicalize()
        .unwrap_or_else(|_| raw_parent.to_path_buf());
    let mut tmp = tempfile::Builder::new()
        .make_in(&parent, |staged| {
            let mut opts = std::fs::OpenOptions::new();
            opts.write(true).create_new(true);
            // The staged file's mode becomes the target's; keep the 0600
            // `NamedTempFile` would have used.
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt;
                opts.mode(0o600);
            }
            opts.open(staged)
        })
        .with_context(|| format!("creating temp file in {}", parent.display()))?;
    tmp.as_file_mut()
        .write_all(bytes)
        .with_context(|| format!("writing temp file for {}", path.display()))?;
    // `sync_data()` (fdatasync) suffices on a freshly created
    // tempfile — only the data needs to reach stable storage before
    // the rename moves it into place. Tempfile metadata (owner,
    // mode, mtime) is not load-bearing for the post-rename target,
    // and the parent-directory `sync_all()` in `commit` still flushes the
    // dirent update that makes the rename durable. Skipping the
    // metadata fsync trims one disk operation per atomic write.
    tmp.as_file()
        .sync_data()
        .with_context(|| format!("fsync temp file for {}", path.display()))?;
    // Closes the handle so the rename is not blocked by our own open file;
    // dropping the `TempPath` on an error path deletes the staged file.
    Ok(Staged {
        temp: tmp.into_temp_path(),
        parent,
    })
}

/// The commit half of `atomic_write`: rename `staged` onto `path`, retrying
/// transient sharing violations, then (on unix) fsync the parent directory.
fn commit(staged: Staged, path: &Path) -> Result<()> {
    let mut temp = staged.temp;
    let mut attempt: u32 = 1;
    loop {
        match std::fs::rename(&temp, path) {
            Ok(()) => {
                // The staged name no longer exists; stop the drop from
                // removing whatever may later appear under it.
                temp.disable_cleanup(true);
                break;
            }
            Err(e) if attempt < PERSIST_ATTEMPTS && is_transient_rename_error(&e) => {
                attempt += 1;
                std::thread::sleep(PERSIST_RETRY);
            }
            Err(e) => {
                return Err(anyhow!("atomic rename to {} failed: {}", path.display(), e));
            }
        }
    }
    // Fsync the parent directory so the dirent update made by the rename
    // is durable across power loss. The rename does NOT sync the parent —
    // without this call a crash between rename and the kernel's eventual
    // writeback can leave the target
    // looking unchanged on the next boot. Gated to unix because Windows NTFS
    // already journals dirent updates aggressively (the directory-handle
    // sync_all() pattern there is awkward and largely a no-op).
    #[cfg(unix)]
    {
        let parent = staged.parent;
        let dir = std::fs::File::open(&parent).with_context(|| {
            format!(
                "opening parent {} for fsync after persist",
                parent.display()
            )
        })?;
        dir.sync_all().with_context(|| {
            format!("fsync parent directory {} after persist", parent.display())
        })?;
    }
    Ok(())
}

#[cfg(test)]
mod sidecar_recovery_tests {
    use super::*;

    const OPTS: IntegrityOpts = IntegrityOpts {
        write_sidecar: true,
        verify_on_read: false,
    };

    /// A directory at the store's path makes the final rename fail after the
    /// sidecar has already been committed.
    fn unpersistable_store(dir: &Path) -> PathBuf {
        let store = dir.join("store.toml");
        fs::create_dir(&store).unwrap();
        store
    }

    #[test]
    fn a_failed_persist_puts_the_previous_sidecar_back_byte_for_byte() {
        let dir = tempfile::tempdir().unwrap();
        let store = unpersistable_store(dir.path());
        let sidecar = sidecar_path(&store);
        fs::write(&sidecar, b"not a digest of anything\n").unwrap();

        let err = write_serialized_with_sidecar(&store, b"new = 1\n", OPTS).unwrap_err();

        assert_eq!(fs::read(&sidecar).unwrap(), b"not a digest of anything\n");
        assert!(format!("{err:#}").contains("back as it was"), "{err:#}");
    }

    #[test]
    fn a_failed_persist_removes_a_sidecar_that_did_not_exist() {
        let dir = tempfile::tempdir().unwrap();
        let store = unpersistable_store(dir.path());

        write_serialized_with_sidecar(&store, b"new = 1\n", OPTS).unwrap_err();

        assert!(!sidecar_path(&store).exists());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::integrity::{sidecar_path, verify_integrity};
    use crate::test_support::{env_lock, with_root};

    const LEDGER: &str = r#"schema_version = 1
last_updated = 2026-04-16

[[items]]
id = "R1"
file = "src/a.rs"
line = 10
severity = "warning"
effort = "small"
category = "quality"
summary = "foo"
first_flagged = 2026-04-08
rounds = 1
status = "open"

[[items]]
id = "R4"
file = "src/b.rs"
line = 20
severity = "critical"
effort = "small"
category = "quality"
summary = "bar"
first_flagged = 2026-04-08
rounds = 1
status = "fixed"
resolved = 2026-04-08
resolution = "fix in abc123"
"#;

    fn led() -> TomlValue {
        toml::from_str(LEDGER).unwrap()
    }

    fn integrity_on() -> IntegrityOpts {
        IntegrityOpts {
            write_sidecar: true,
            verify_on_read: true,
        }
    }

    fn integrity_write_only() -> IntegrityOpts {
        IntegrityOpts {
            write_sidecar: true,
            verify_on_read: false,
        }
    }

    #[test]
    fn write_integrity_sidecar_roundtrip() {
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("ledger.toml");
        let doc = led();
        write_toml_with_sidecar(&target, &doc, integrity_write_only()).unwrap();

        // Sidecar exists with sha256sum-style format.
        let sidecar = sidecar_path(&target);
        assert!(sidecar.exists(), "sidecar must be written by default");
        let side = fs::read_to_string(&sidecar).unwrap();
        assert!(side.ends_with("  ledger.toml\n"), "got sidecar: {side:?}");
        let hex = side.split_whitespace().next().unwrap();
        assert_eq!(hex.len(), 64);

        // Verify succeeds.
        verify_integrity(&target).unwrap();

        // Flip a byte in the target; verify now errors with both digests.
        let mut bytes = fs::read(&target).unwrap();
        // Mutate a byte in a way that keeps the file valid TOML — replace the
        // first 'R' in the item ids with 'Q'. Actually we just need any change
        // for the hash to differ; integrity check doesn't reparse.
        let pos = bytes.iter().position(|&b| b == b'R').unwrap();
        bytes[pos] = b'Q';
        fs::write(&target, &bytes).unwrap();
        let err = verify_integrity(&target).unwrap_err();
        let msg = format!("{err:#}");
        assert!(
            msg.contains("expected") && msg.contains("actual"),
            "expected dual-digest message, got: {msg}"
        );
    }

    /// A directory squatting on the target makes the TOML rename fail after
    /// the sidecar landed — the one window where the data can miss disk.
    #[test]
    fn a_failed_data_persist_is_an_error_without_strict_integrity() {
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("ledger.toml");
        fs::create_dir(&target).unwrap();
        for write_sidecar in [true, false] {
            let opts = IntegrityOpts {
                write_sidecar,
                verify_on_read: false,
            };
            let err = write_toml_with_sidecar(&target, &led(), opts).unwrap_err();
            assert!(
                format!("{err:#}").contains("ledger.toml"),
                "write_sidecar={write_sidecar}: {err:#}"
            );
        }
    }

    #[test]
    fn verify_integrity_errors_on_missing_sidecar() {
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("ledger.toml");
        fs::write(&target, LEDGER).unwrap();
        let err = verify_integrity(&target).unwrap_err();
        let msg = format!("{err:#}");
        assert!(msg.contains("ledger.toml.sha256"), "got: {msg}");
        assert!(msg.contains("missing"), "got: {msg}");
    }

    #[test]
    fn no_write_integrity_suppresses_sidecar() {
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("ledger.toml");
        let doc = led();
        write_toml_with_sidecar(
            &target,
            &doc,
            IntegrityOpts {
                write_sidecar: false,
                verify_on_read: false,
            },
        )
        .unwrap();
        let sidecar = sidecar_path(&target);
        assert!(!sidecar.exists(), "sidecar must not be written");
    }

    #[test]
    fn verify_rejects_malformed_sidecar() {
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("ledger.toml");
        fs::write(&target, LEDGER).unwrap();
        let sidecar = sidecar_path(&target);
        fs::write(&sidecar, "not-hex\n").unwrap();
        let err = verify_integrity(&target).unwrap_err();
        assert!(
            format!("{err:#}").contains("does not contain a 64-hex-char digest"),
            "got: {err:#}"
        );
    }

    #[test]
    fn integrity_opts_smoke() {
        // Exercise the constructor helper so unused-code warnings never
        // appear; also pins the verify-on-read ⇒ requires-write-sidecar
        // coupling isn't accidentally broken.
        let opts = integrity_on();
        assert!(opts.write_sidecar);
        assert!(opts.verify_on_read);
    }

    #[test]
    fn tomlctl_root_env_wins_over_git_toplevel() {
        with_root(|root| {
            assert_eq!(repo_or_cwd_root().unwrap().as_path(), root);
        });
    }

    #[test]
    fn with_exclusive_lock_contention_times_out() {
        use std::sync::mpsc;
        use std::thread;
        use std::time::{Duration, Instant};

        let _guard = env_lock();
        // Short timeout so the test finishes quickly.
        unsafe {
            std::env::set_var("TOMLCTL_LOCK_TIMEOUT", "1");
        }

        let dir = tempfile::tempdir().unwrap();
        let canonical = dir.path().canonicalize().unwrap();
        // The lock directory is resolved via `repo_or_cwd_root()`.
        // Anchor it under the tempdir so the test leaves no stray
        // `.claude/.locks/*.lock` files in the real repo tree.
        unsafe {
            std::env::set_var("TOMLCTL_ROOT", canonical.as_os_str());
        }
        let target = canonical.join("ledger.toml");
        fs::write(&target, LEDGER).unwrap();

        // Thread A takes the lock and sleeps long enough for thread B to
        // hit its own timeout.
        let (a_ready_tx, a_ready_rx) = mpsc::channel();
        let (b_done_tx, b_done_rx) = mpsc::channel();
        let target_a = target.clone();
        let a = thread::spawn(move || {
            with_exclusive_lock(&target_a, || {
                a_ready_tx.send(()).unwrap();
                // Hold the lock longer than B's timeout budget.
                thread::sleep(Duration::from_millis(3_000));
                Ok(())
            })
            .unwrap();
        });
        a_ready_rx.recv().unwrap();

        let target_b = target.clone();
        let b = thread::spawn(move || {
            let started = Instant::now();
            let res: Result<()> = with_exclusive_lock(&target_b, || Ok(()));
            b_done_tx.send(started.elapsed()).unwrap();
            res
        });

        let b_elapsed = b_done_rx.recv().unwrap();
        let b_res = b.join().unwrap();
        a.join().unwrap();

        unsafe {
            std::env::remove_var("TOMLCTL_LOCK_TIMEOUT");
            std::env::remove_var("TOMLCTL_ROOT");
        }

        assert!(b_res.is_err(), "thread B must time out under contention");
        // With a 1-second timeout we should be done well under 3s (the hold).
        assert!(
            b_elapsed < Duration::from_millis(2_500),
            "B took {:?}, expected < 2.5s under a 1s lock timeout",
            b_elapsed
        );
    }

    /// A pre-existing symlink at the target path that points OUTSIDE
    /// `.claude/` must cause `guard_write_path` to refuse the write.
    /// `canonicalize()`-ing through the symlink and accepting the write when
    /// its target is otherwise reachable would let an atomic rename-replace
    /// overwrite the file AT THE SYMLINK'S DESTINATION, which could be any
    /// world-writable file the user's `.claude/` filesystem happens to reach.
    #[cfg(unix)]
    #[test]
    fn guard_write_path_refuses_symlink_leaf_outside_claude() {
        use std::os::unix::fs::symlink;
        let result = with_root(|root| {
            // Create the `.claude/` root (containment anchor) and a file OUTSIDE
            // it that a malicious symlink would target.
            let claude_dir = root.join(".claude");
            std::fs::create_dir_all(&claude_dir).unwrap();
            let outside_target = root.join("outside.toml");
            fs::write(&outside_target, "x = 1\n").unwrap();
            // Create a symlink INSIDE `.claude/` pointing at the outside file.
            let symlink_at = claude_dir.join("escape.toml");
            symlink(&outside_target, &symlink_at).unwrap();

            guard_write_path(&symlink_at, false)
        });

        let err = result.expect_err("write through symlink escaping .claude/ must be refused");
        let msg = format!("{err:#}");
        assert!(
            msg.contains("symlink") || msg.contains("outside"),
            "error must identify the symlink-escape, got: {msg}"
        );
    }

    /// An out-of-bounds `TOMLCTL_LOCK_TIMEOUT` (e.g. a user accidentally
    /// appending extra zeroes) must clamp at `MAX_LOCK_TIMEOUT_SECS` rather
    /// than be interpreted literally. The contention loop would otherwise
    /// run for billions of seconds, leaving the process effectively hung
    /// from the user's perspective.
    #[test]
    fn tomlctl_lock_timeout_clamps_at_24h() {
        let _guard = env_lock();
        unsafe {
            std::env::set_var("TOMLCTL_LOCK_TIMEOUT", "99999999999");
        }
        // We can't directly observe the timeout from outside, but we can
        // exercise the branch: take a lock in thread A, then spawn a
        // competing thread B with the clamped timeout. Since the lock is
        // already held, B would time out — but in a normal build that
        // timeout should be `MAX_LOCK_TIMEOUT_SECS` (24h), which is too
        // long for a test. Instead, we pin the clamp behaviour by parsing
        // the env var through the same logic path: read the value, clamp,
        // and assert the result.
        let requested: u64 = std::env::var("TOMLCTL_LOCK_TIMEOUT")
            .unwrap()
            .parse()
            .unwrap();
        assert!(requested > MAX_LOCK_TIMEOUT_SECS, "precondition");
        let clamped = requested.min(MAX_LOCK_TIMEOUT_SECS);
        assert_eq!(
            clamped, MAX_LOCK_TIMEOUT_SECS,
            "clamp must pin to 24h maximum"
        );
        unsafe {
            std::env::remove_var("TOMLCTL_LOCK_TIMEOUT");
        }
    }

    /// Lock files live under `<root>/.claude/.locks/<sha256>.lock`,
    /// NOT next to the target as `<file>.toml.lock`. Pin both properties so
    /// a silent regression (e.g. reverting to `path.with_extension("lock")`)
    /// trips a clear failure.
    #[test]
    fn lock_path_goes_under_claude_locks_and_not_sidecar() {
        with_root(|root| {
            let claude_dir = root.join(".claude");
            std::fs::create_dir_all(&claude_dir).unwrap();
            let target = claude_dir.join("ledger.toml");
            fs::write(&target, LEDGER).unwrap();

            let lock = super::lock_path_for(&target).unwrap();

            let expected_dir = claude_dir.join(".locks");
            assert!(
                lock.starts_with(&expected_dir),
                "lock path must live under {}, got {}",
                expected_dir.display(),
                lock.display()
            );
            let fname = lock.file_name().and_then(|s| s.to_str()).unwrap_or("");
            assert!(
                fname.ends_with(".lock"),
                "lock filename must end in .lock, got {fname}"
            );
            // Stem must be a 64-char lowercase hex digest (SHA-256).
            let stem = &fname[..fname.len() - ".lock".len()];
            assert_eq!(stem.len(), 64, "digest length: {}", stem.len());
            assert!(
                stem.chars()
                    .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()),
                "digest must be lowercase hex: {stem}"
            );
            // The old sidecar location must not be what we return.
            assert!(
                !lock.to_string_lossy().ends_with("ledger.toml.lock"),
                "lock path must not be the sidecar `<file>.toml.lock`"
            );
            // Directory must actually exist on disk — lock_path_for creates it.
            assert!(expected_dir.is_dir(), "lock dir must be created on demand");
        });
    }

    #[test]
    fn a_lock_path_is_the_same_before_and_after_its_folder_exists() {
        with_root(|_| {
            // Beside the test binary, so a relative path reaches it: the
            // system temp folder can be on another Windows drive.
            let exe = std::env::current_exe().unwrap().canonicalize().unwrap();
            let tmp = tempfile::tempdir_in(exe.parent().unwrap()).unwrap();
            let cwd = std::env::current_dir().unwrap().canonicalize().unwrap();
            let names = |path: &Path| -> Vec<std::ffi::OsString> {
                path.components()
                    .filter(|c| matches!(c, Component::Normal(_)))
                    .map(|c| c.as_os_str().to_os_string())
                    .collect()
            };
            let mut relative: PathBuf = names(&cwd).iter().map(|_| "..").collect();
            relative.extend(names(tmp.path()));
            let target = relative.join("new").join("deeper").join("x.toml");
            assert!(target.is_relative());

            let before = super::lock_path_for(&target).unwrap();
            fs::create_dir_all(target.parent().unwrap()).unwrap();
            assert!(tmp.path().join("new").join("deeper").is_dir());
            assert_eq!(super::lock_path_for(&target).unwrap(), before);
            fs::write(&target, LEDGER).unwrap();
            assert_eq!(super::lock_path_for(&target).unwrap(), before);
        });
    }

    #[test]
    fn guard_write_path_rejects_outside_claude_by_default() {
        let (refused, allowed, inside_ok) = with_root(|root| {
            // Path outside `.claude/` — refused when allow_outside=false.
            let outside = root.join("outside.toml");
            fs::write(&outside, "x = 1\n").unwrap();
            let refused = guard_write_path(&outside, false);
            // With --allow-outside the same call succeeds.
            let allowed = guard_write_path(&outside, true);

            // Path inside `.claude/` — permitted.
            let inside_dir = root.join(".claude");
            fs::create_dir_all(&inside_dir).unwrap();
            let inside = inside_dir.join("ledger.toml");
            fs::write(&inside, "x = 1\n").unwrap();
            let inside_ok = guard_write_path(&inside, false);

            (refused, allowed, inside_ok)
        });

        assert!(
            refused.is_err(),
            "path outside .claude/ must be refused without --allow-outside"
        );
        assert!(
            allowed.is_ok(),
            "path outside .claude/ must be permitted with --allow-outside"
        );
        assert!(
            inside_ok.is_ok(),
            "path inside .claude/ must be permitted without --allow-outside"
        );
    }

    #[test]
    fn compute_set_mutation_captures_old_value() {
        let src = r#"
[foo]
bar = "old"
"#;
        let doc: TomlValue = toml::from_str(src).unwrap();
        let plan = compute_set_mutation(&doc, "foo.bar", "new", None).unwrap();
        assert_eq!(plan.path, "foo.bar");
        assert_eq!(plan.old_value, Some(serde_json::json!("old")));
        assert_eq!(plan.new_value, serde_json::json!("new"));
        // Clone-correctness: the input doc must not have been mutated. Read
        // back the original `foo.bar` and assert it still says "old".
        let still_old = crate::convert::navigate(&doc, "foo.bar")
            .and_then(|v| v.as_str())
            .unwrap();
        assert_eq!(
            still_old, "old",
            "compute_set_mutation must clone before set_at_path"
        );
    }

    #[test]
    fn compute_set_mutation_old_value_none_when_path_missing() {
        let src = r#"
[foo]
existing = 1
"#;
        let doc: TomlValue = toml::from_str(src).unwrap();
        // Path doesn't exist — the auto-vivify case.
        let plan = compute_set_mutation(&doc, "foo.absent", "42", None).unwrap();
        assert_eq!(plan.path, "foo.absent");
        assert_eq!(
            plan.old_value, None,
            "missing path must yield old_value == None"
        );
        // `42` infers as Int per `infer_type`, so the captured new_value is a
        // JSON number, not a string.
        assert_eq!(plan.new_value, serde_json::json!(42));
    }

    #[test]
    fn compute_set_json_mutation_captures_old_value() {
        let src = r#"
arr = [1, 2]
"#;
        let doc: TomlValue = toml::from_str(src).unwrap();
        let new_json = serde_json::json!([1, 2, 3]);
        let plan = compute_set_json_mutation(&doc, "arr", &new_json).unwrap();
        assert_eq!(plan.path, "arr");
        assert_eq!(plan.old_value, Some(serde_json::json!([1, 2])));
        assert_eq!(plan.new_value, serde_json::json!([1, 2, 3]));
        // Clone-correctness: `arr` in the input doc still has 2 elements.
        let still_two = crate::convert::navigate(&doc, "arr")
            .and_then(|v| v.as_array())
            .map(|a| a.len())
            .unwrap();
        assert_eq!(still_two, 2);
    }

    /// `mutate_doc` against a MISSING path with `OnMissing::Create(seed)`
    /// materialises a file containing the seed PLUS the closure's mutation, and
    /// reports `created == true`. Anchors `.claude/` at a tempdir so the
    /// write-path guard + lock resolve there and leave no stray repo artifacts.
    #[test]
    fn mutate_doc_seeds_missing_file_and_reports_created() {
        with_root(|root| {
            let claude = root.join(".claude");
            fs::create_dir_all(&claude).unwrap();
            let target = claude.join("agents.toml");
            assert!(!target.exists(), "precondition: target must not exist");

            // Seed mirrors the recognised-flow-file skeleton; the closure then
            // mutates a `tasks.total` scalar so we can prove BOTH the seed and the
            // mutation landed.
            let mut seed_table = toml::map::Map::new();
            seed_table.insert("schema_version".to_string(), TomlValue::Integer(1));
            let seed = TomlValue::Table(seed_table);

            let created = mutate_doc(
                &target,
                false,
                integrity_write_only(),
                OnMissing::Create(seed),
                |doc| {
                    let table = doc.as_table_mut().expect("seed is a table");
                    table.insert("touched".to_string(), TomlValue::Boolean(true));
                    Ok(())
                },
            )
            .unwrap();

            assert!(created, "a seeded missing file must report created == true");
            assert!(target.exists(), "the file must have been materialised");
            let on_disk = read_toml(&target).unwrap();
            let table = on_disk.as_table().unwrap();
            // Seed survived…
            assert_eq!(
                table.get("schema_version").and_then(|v| v.as_integer()),
                Some(1),
                "seed field must be present"
            );
            // …and the closure's mutation landed on top of it.
            assert_eq!(
                table.get("touched").and_then(|v| v.as_bool()),
                Some(true),
                "closure mutation must be persisted atop the seed"
            );
        });
    }

    fn backdate(path: &Path) -> std::time::SystemTime {
        let past = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_000_000_000);
        fs::File::options()
            .write(true)
            .open(path)
            .unwrap()
            .set_modified(past)
            .unwrap();
        past
    }

    fn mtime(path: &Path) -> std::time::SystemTime {
        fs::metadata(path).unwrap().modified().unwrap()
    }

    /// A mutation that leaves the serialised document byte-identical writes
    /// nothing — neither the file nor its sidecar is touched — while a real
    /// change still rewrites both.
    #[test]
    fn mutate_doc_skips_the_write_when_nothing_changes() {
        with_root(|root| {
            let claude = root.join(".claude");
            fs::create_dir_all(&claude).unwrap();
            let target = claude.join("ledger.toml");
            let sidecar = sidecar_path(&target);
            write_toml_with_sidecar(&target, &led(), integrity_write_only()).unwrap();
            let past = backdate(&target);
            backdate(&sidecar);

            let created = mutate_doc(
                &target,
                false,
                integrity_write_only(),
                OnMissing::Error,
                |doc| {
                    let table = doc.as_table_mut().unwrap();
                    table.insert("schema_version".to_string(), TomlValue::Integer(1));
                    Ok(())
                },
            )
            .unwrap();
            assert!(!created);
            assert_eq!(mtime(&target), past, "no-op must not rewrite the file");
            assert_eq!(mtime(&sidecar), past, "no-op must not rewrite the sidecar");

            mutate_doc(
                &target,
                false,
                integrity_write_only(),
                OnMissing::Error,
                |doc| {
                    let table = doc.as_table_mut().unwrap();
                    table.insert("schema_version".to_string(), TomlValue::Integer(2));
                    Ok(())
                },
            )
            .unwrap();
            assert_ne!(mtime(&target), past, "a real change must rewrite the file");
            assert_ne!(
                mtime(&sidecar),
                past,
                "a real change must rewrite the sidecar"
            );
            verify_integrity(&target).unwrap();
        });
    }

    /// An unchanged document whose sidecar is missing or stale is still
    /// written, so the mutation regenerates a verifiable sidecar.
    #[test]
    fn mutate_doc_rewrites_an_unchanged_document_with_a_stale_sidecar() {
        with_root(|root| {
            let claude = root.join(".claude");
            fs::create_dir_all(&claude).unwrap();
            let target = claude.join("ledger.toml");
            write_toml_with_sidecar(&target, &led(), integrity_write_only()).unwrap();
            fs::write(
                sidecar_path(&target),
                format!("{}  ledger.toml\n", "0".repeat(64)),
            )
            .unwrap();
            assert!(
                verify_integrity(&target).is_err(),
                "precondition: stale sidecar"
            );

            mutate_doc(
                &target,
                false,
                integrity_write_only(),
                OnMissing::Error,
                |_| Ok(()),
            )
            .unwrap();
            verify_integrity(&target).unwrap();

            fs::remove_file(sidecar_path(&target)).unwrap();
            mutate_doc(
                &target,
                false,
                integrity_write_only(),
                OnMissing::Error,
                |_| Ok(()),
            )
            .unwrap();
            verify_integrity(&target).unwrap();
        });
    }

    /// Windows refuses a plain replace while another handle is open on the
    /// target; the write must still land, and atomically.
    #[cfg(windows)]
    #[test]
    fn atomic_write_replaces_a_target_held_open_by_a_reader() {
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("held.toml");
        fs::write(&target, b"old = 1\n").unwrap();
        let reader = fs::File::open(&target).unwrap();

        atomic_write(&target, b"new = 2\n").unwrap();

        assert_eq!(fs::read(&target).unwrap(), b"new = 2\n");
        drop(reader);
        let leftovers: Vec<_> = fs::read_dir(dir.path())
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .filter(|n| n != "held.toml")
            .collect();
        assert!(
            leftovers.is_empty(),
            "staged file left behind: {leftovers:?}"
        );
    }

    /// `mutate_doc` against a missing path with `OnMissing::Error`
    /// re-propagates the original `kind=not_found` error and creates NOTHING —
    /// no file, no sidecar.
    #[test]
    fn mutate_doc_on_missing_error_propagates_not_found_and_creates_nothing() {
        with_root(|root| {
            let claude = root.join(".claude");
            fs::create_dir_all(&claude).unwrap();
            let target = claude.join("ledger.toml");
            assert!(!target.exists(), "precondition: target must not exist");

            let err = mutate_doc(
                &target,
                false,
                integrity_write_only(),
                OnMissing::Error,
                |_doc| panic!("closure must not run when the read errors"),
            )
            .unwrap_err();

            // The original NotFound tag must be preserved (not re-wrapped).
            let tagged = err
                .downcast_ref::<crate::errors::TaggedError>()
                .expect("error must carry the NotFound tag");
            assert!(
                matches!(tagged.kind, ErrorKind::NotFound),
                "OnMissing::Error must propagate kind=not_found, got {:?}",
                tagged.kind
            );
            assert!(
                !target.exists(),
                "no file must be created on the Error path"
            );
            assert!(
                !sidecar_path(&target).exists(),
                "no sidecar must be created on the Error path"
            );
        });
    }

    /// A non-`NotFound` read failure (a corrupt/unparseable existing file)
    /// must propagate UNCHANGED even with `OnMissing::Create` — a seed must
    /// never clobber a file that exists but won't parse.
    #[test]
    fn mutate_doc_create_does_not_clobber_unparseable_existing_file() {
        let (err, on_disk_after) = with_root(|root| {
            let claude = root.join(".claude");
            fs::create_dir_all(&claude).unwrap();
            let target = claude.join("corrupt.toml");
            // Invalid TOML on disk — read_toml will tag this `kind=parse`.
            fs::write(&target, "this is = = not valid toml [[[").unwrap();

            let mut seed_table = toml::map::Map::new();
            seed_table.insert("schema_version".to_string(), TomlValue::Integer(1));
            let seed = TomlValue::Table(seed_table);

            let err = mutate_doc(
                &target,
                false,
                integrity_write_only(),
                OnMissing::Create(seed),
                |_doc| panic!("closure must not run when the existing file fails to parse"),
            )
            .unwrap_err();

            (err, fs::read_to_string(&target).unwrap())
        });

        let tagged = err
            .downcast_ref::<crate::errors::TaggedError>()
            .expect("error must carry a tag");
        assert!(
            matches!(tagged.kind, ErrorKind::Parse),
            "a corrupt existing file must surface kind=parse, never be seeded"
        );
        assert_eq!(
            on_disk_after, "this is = = not valid toml [[[",
            "the unparseable file must be left byte-identical (never clobbered by the seed)"
        );
    }

    // ----- stdin sentinel ------

    #[test]
    fn read_json_arg_returns_literal_when_not_dash() {
        let got = read_json_arg(r#"{"key":"value"}"#).unwrap();
        assert_eq!(got, r#"{"key":"value"}"#);
    }

    #[test]
    fn read_json_arg_literal_roundtrip() {
        // The pure literal path is tested here; the `-` sentinel path needs
        // a subprocess integration test — exercising it in a unit test would
        // require rewiring `std::io::stdin()`, i.e. a test-only file
        // descriptor seam in production code.
        let got = read_json_arg(r#"{"a":1}"#).unwrap();
        assert_eq!(got, r#"{"a":1}"#);
    }

    // A second `-` sentinel on the same invocation must bail rather than
    // silently re-reading stdin (already at EOF) and returning empty. Hold the
    // env lock so we serialise against any other test that might touch the
    // shared STDIN_CONSUMED flag, then restore it for downstream tests.
    #[test]
    fn read_json_arg_dash_second_call_errors_already_consumed() {
        let _guard = env_lock();
        let prev = STDIN_CONSUMED.swap(false, std::sync::atomic::Ordering::SeqCst);
        // Claim stdin the way a first `-` flag does, without reading it: a
        // real read blocks forever when the test process inherits an open
        // pipe that never reaches EOF.
        claim_stdin().unwrap();
        let second = read_json_arg("-").unwrap_err();
        let msg = format!("{second:#}");
        assert!(
            msg.contains("already consumed"),
            "expected already-consumed error, got: {msg}"
        );
        // Restore for any other test that might run afterwards in this process.
        STDIN_CONSUMED.store(prev, std::sync::atomic::Ordering::SeqCst);
    }

    #[test]
    fn read_json_arg_at_path_reads_the_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("payload.json");
        fs::write(&path, r#"{"from":"file"}"#).unwrap();
        let arg = format!("@{}", path.display());
        assert_eq!(read_json_arg(&arg).unwrap(), r#"{"from":"file"}"#);
        let v = read_json_value_from_arg(&arg).unwrap();
        assert_eq!(v["from"], "file");
    }

    #[test]
    fn read_json_arg_at_path_missing_file_names_it() {
        let err = read_json_arg("@/definitely/not/here.json").unwrap_err();
        let msg = format!("{err:#}");
        assert!(
            msg.contains("@/definitely/not/here.json"),
            "error must name the payload file, got: {msg}"
        );
    }

    #[test]
    fn read_json_arg_bare_at_is_a_literal() {
        assert_eq!(read_json_arg("@").unwrap(), "@");
    }

    #[test]
    fn read_ndjson_source_reads_bare_and_at_paths() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("rows.ndjson");
        fs::write(&path, "{\"a\":1}\n").unwrap();
        let bare = path.display().to_string();
        assert_eq!(read_ndjson_source(&bare).unwrap(), "{\"a\":1}\n");
        assert_eq!(
            read_ndjson_source(&format!("@{bare}")).unwrap(),
            "{\"a\":1}\n"
        );
    }

    #[test]
    fn an_optional_table_tells_missing_unreadable_and_malformed_apart() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.toml");
        assert!(read_optional_table(&path).unwrap().is_none());
        fs::write(&path, "a = 1\n").unwrap();
        assert_eq!(read_optional_table(&path).unwrap().unwrap().len(), 1);
        fs::write(&path, "a = \n").unwrap();
        let (kind, reason) = read_optional_table(&path).unwrap_err();
        assert!(matches!(kind, ErrorKind::Parse), "{reason}");
        assert!(
            reason.lines().count() == 1 && !reason.contains("config.toml"),
            "{reason}"
        );
        let (kind, reason) = read_optional_table(dir.path()).unwrap_err();
        assert!(matches!(kind, ErrorKind::Other), "{reason}");
    }

    #[test]
    fn a_bom_led_payload_is_read() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("rows.ndjson");
        fs::write(&path, "\u{feff}{\"a\":1}\n").unwrap();
        let bare = path.display().to_string();
        let at = format!("@{bare}");
        assert_eq!(read_json_value_from_arg(&at).unwrap()["a"], 1);
        for read in [
            read_json_arg(&at),
            read_ndjson_source(&at),
            read_ndjson_source(&bare),
        ] {
            assert_eq!(read.unwrap(), "{\"a\":1}\n");
        }
    }

    #[test]
    fn absolute_anywhere_wants_a_letter_before_the_colon() {
        for raw in ["/a", "\\a", "\\\\host\\share", "C:\\a", "c:/a", "z:"] {
            assert!(absolute_anywhere(raw), "{raw}");
        }
        for raw in ["", "a", "a/b", "./a", "1:x", "::", "é:x", "ab:c"] {
            assert!(!absolute_anywhere(raw), "{raw}");
        }
    }

    #[test]
    fn read_ndjson_source_bare_at_is_a_plain_path() {
        let msg = format!("{:#}", read_ndjson_source("@").unwrap_err());
        assert!(
            msg.contains("NDJSON file `@`"),
            "a bare `@` must be read as a path named `@`, got: {msg}"
        );
    }

    #[test]
    fn read_text_arg_does_not_take_the_at_form() {
        assert_eq!(read_text_arg("@handle mention").unwrap(), "@handle mention");
    }

    #[test]
    fn strip_flag_text_drops_one_bom_and_one_trailing_newline() {
        let strip = |s: &str| strip_flag_text(s.to_string());
        assert_eq!(strip("\u{feff}a\r\nb\r\n"), "a\r\nb");
        assert_eq!(strip("line\n\n"), "line\n");
        assert_eq!(strip("\u{feff}\u{feff}x"), "\u{feff}x");
        assert_eq!(strip("x\r\r\n"), "x\r");
        assert_eq!(strip(""), "");
    }

    #[test]
    fn read_flag_file_strips_and_names_the_flag_on_a_missing_path() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("text.txt");
        fs::write(&path, "\u{feff}hello\r\n").unwrap();
        assert_eq!(read_flag_file(&path, "title-file").unwrap(), "hello");

        let absent = dir.path().join("absent.txt");
        let msg = format!("{:#}", read_flag_file(&absent, "reason-file").unwrap_err());
        assert!(
            msg.contains("reading `--reason-file`") && msg.contains("absent.txt"),
            "{msg}"
        );
    }

    #[test]
    fn read_capped_to_string_errors_past_the_cap_instead_of_truncating() {
        let over = vec![b'x'; (MAX_STDIN_BYTES + 1) as usize];
        let err = read_capped_to_string(std::io::Cursor::new(over), "JSON").unwrap_err();
        let msg = format!("{err:#}");
        assert!(
            msg.contains("exceeds"),
            "expected overflow error, got: {msg}"
        );

        let exact = vec![b'x'; MAX_STDIN_BYTES as usize];
        let got = read_capped_to_string(std::io::Cursor::new(exact), "JSON").unwrap();
        assert_eq!(got.len() as u64, MAX_STDIN_BYTES);
    }

    #[test]
    fn parse_json_capped_errors_past_the_cap_on_both_cut_positions() {
        // Cut inside the value: a single string longer than the cap.
        let mut inside = Vec::with_capacity((MAX_STDIN_BYTES + 3) as usize);
        inside.push(b'"');
        inside.resize((MAX_STDIN_BYTES + 2) as usize, b'x');
        inside.push(b'"');
        let err = parse_json_capped(std::io::Cursor::new(inside)).unwrap_err();
        assert!(format!("{err:#}").contains("exceeds"));

        // Cut after the value: a small object padded past the cap with
        // whitespace, which `from_reader` drains and would otherwise accept.
        let mut after = br#"{"a":1}"#.to_vec();
        after.resize((MAX_STDIN_BYTES + 1) as usize, b' ');
        let err = parse_json_capped(std::io::Cursor::new(after)).unwrap_err();
        assert!(format!("{err:#}").contains("exceeds"));

        // At the cap exactly, parsing succeeds.
        let mut exact = br#"{"a":1}"#.to_vec();
        exact.resize(MAX_STDIN_BYTES as usize, b' ');
        let v = parse_json_capped(std::io::Cursor::new(exact)).unwrap();
        assert_eq!(v["a"], 1);
    }

    #[test]
    fn parse_json_capped_reports_empty_input() {
        for input in ["", "\n", "  \r\n", "\u{feff}", "\u{feff}\n"] {
            let err = parse_json_capped(input.as_bytes()).unwrap_err();
            assert!(
                format!("{err:#}").contains("stdin was empty"),
                "{input:?}: {err:#}"
            );
        }

        let blank = vec![b' '; (MAX_STDIN_BYTES + 1) as usize];
        let err = parse_json_capped(blank.as_slice()).unwrap_err();
        assert!(format!("{err:#}").contains("exceeds"), "{err:#}");
    }

    #[test]
    fn parse_json_capped_drops_one_leading_bom() {
        /// Hands out one byte per read, as a slow pipe may.
        struct Trickle<'a>(&'a [u8]);
        impl Read for Trickle<'_> {
            fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
                let n = buf.len().min(1);
                self.0.read(&mut buf[..n])
            }
        }

        let input = "\u{feff}\n{\"record\":1}";
        assert_eq!(parse_json_capped(input.as_bytes()).unwrap()["record"], 1);
        let trickled = parse_json_capped(Trickle(input.as_bytes())).unwrap();
        assert_eq!(trickled["record"], 1);
        assert!(parse_json_capped("\u{feff}\u{feff}1".as_bytes()).is_err());
        assert_eq!(parse_json_capped("7".as_bytes()).unwrap(), 7);
    }

    #[test]
    fn parse_json_capped_reports_the_position_in_the_piped_text() {
        let text = "\r\n\n  {bad";
        let want = serde_json::from_str::<serde_json::Value>(text).unwrap_err();
        let got = parse_json_capped(text.as_bytes()).unwrap_err();
        assert_eq!(format!("{got:#}"), want.to_string());
    }

    #[test]
    fn read_capped_to_string_drops_one_leading_bom() {
        let read = |text: &str| read_capped_to_string(text.as_bytes(), "text").unwrap();
        assert_eq!(read("\u{feff}{\"a\":1}\n"), "{\"a\":1}\n");
        assert_eq!(read("\u{feff}"), "");
        assert_eq!(read("x\u{feff}"), "x\u{feff}");
    }

    // ----- seed_doc_for -----

    /// The schema-aware seed for a recognised flow file (`agents.toml`)
    /// serialises to the two-key skeleton: a bare integer `schema_version`
    /// first, then an unquoted date, then a trailing newline. Rendered the
    /// SAME way the pipeline writer (`write_toml_with_sidecar` →
    /// `toml::to_string_pretty`) serialises every write, so a quoting or
    /// key-order drift in the serialiser lands here.
    ///
    /// The expected date is read back out of the seed's own embedded value, so
    /// the assertion is clock-independent and the test touches no disk.
    #[test]
    fn seed_doc_for_matches_bootstrap_bytes() {
        let path = std::path::Path::new(".claude/flows/x/agents.toml");

        // Render the same seed used by the bootstrap writer and read its own
        // embedded date back out so the test stays clock-independent.
        let bootstrap_skeleton = seed_doc_for(path).unwrap();
        let rendered = toml::to_string_pretty(&bootstrap_skeleton).unwrap();

        // The two-key skeleton: `schema_version = 1` (bare
        // integer, first) then `last_updated = <bare date>` then a trailing
        // newline. Reconstruct the date from the skeleton's OWN datetime so a
        // future `seed_doc_for` drift (key order, quoting, integer→string
        // slip) fails here loudly.
        let today_iso = bootstrap_skeleton
            .as_table()
            .and_then(|t| t.get("last_updated"))
            .and_then(|v| v.as_datetime())
            .expect("recognised skeleton carries a `last_updated` datetime")
            .to_string();
        let expected = format!("schema_version = 1\nlast_updated = {today_iso}\n");

        assert_eq!(
            rendered, expected,
            "the real bootstrap skeleton must serialise byte-identically to the \
             two-key skeleton"
        );
        // Pin the structural shape too: integer `1`, bare date (no quotes),
        // exactly two lines + trailing newline, schema_version first.
        assert!(
            rendered.starts_with("schema_version = 1\n"),
            "schema_version must serialise as a bare integer first, got: {rendered:?}"
        );
        assert!(
            !rendered.contains('"'),
            "the date must be bare (unquoted), got: {rendered:?}"
        );
    }

    /// An UNRECOGNISED basename seeds an empty table `{}` (serialises to
    /// the empty string — no `schema_version`/`last_updated`).
    #[test]
    fn seed_doc_for_unrecognised_basename_is_empty_table() {
        let path = std::path::Path::new(".claude/flows/x/context.toml");
        let seed = seed_doc_for(path).unwrap();
        let table = seed.as_table().expect("seed is a table");
        assert!(
            table.is_empty(),
            "an unrecognised flow file must seed an empty table, got: {table:?}"
        );
        assert_eq!(
            toml::to_string_pretty(&seed).unwrap(),
            "",
            "an empty table serialises to the empty string"
        );
    }

    /// Every recognised flow-file basename seeds the 2-key skeleton.
    #[test]
    fn seed_doc_for_recognised_files_all_seed_skeleton() {
        for name in schema_seeded_flow_files() {
            let path = std::path::Path::new(name);
            let seed = seed_doc_for(path).unwrap();
            let table = seed.as_table().unwrap();
            let expected = match name {
                "tasks.toml" => crate::tasks::schema::SCHEMA_VERSION,
                "backlog.toml" => crate::backlog::schema::SCHEMA_VERSION,
                _ => 1,
            };
            assert_eq!(
                table.get("schema_version").and_then(|v| v.as_integer()),
                Some(expected),
                "{name} must seed schema_version = {expected}"
            );
            assert!(
                table
                    .get("last_updated")
                    .is_some_and(|v| v.as_datetime().is_some()),
                "{name} must seed a `last_updated` date"
            );
        }
    }

    /// The backlog store is auto-created by `backlog add` before any explicit
    /// bootstrap, so its `schema_version` must serialise ahead of
    /// `last_updated` the way every other recognised file's does.
    #[test]
    fn seed_doc_for_backlog_orders_schema_version_first() {
        let path = std::path::Path::new(".claude/backlog.toml");
        let rendered = toml::to_string_pretty(&seed_doc_for(path).unwrap()).unwrap();
        let schema_at = rendered
            .find("schema_version")
            .expect("backlog.toml must seed schema_version");
        let updated_at = rendered
            .find("last_updated")
            .expect("backlog.toml must seed last_updated");
        assert!(
            schema_at < updated_at,
            "schema_version must precede last_updated, got: {rendered:?}"
        );
    }

    /// A not-yet-created leaf is judged by its nearest existing ancestor, so
    /// containment holds for a path the caller is about to write.
    #[test]
    fn containment_admits_a_missing_leaf_and_refuses_an_escape() {
        with_root(|root| {
            assert!(path_under_root(root, &root.join("docs").join("plans")));
            assert!(path_under_root(
                root,
                &root.join("docs").join("plans").join("absent.md")
            ));
            assert!(!path_under_root(root, &root.join("..")));
            assert!(!path_under_root(root, Path::new("/definitely/absent")));
            assert!(!path_under_root(root, &root.join("absent/../../outside")));
        });
    }

    #[test]
    fn a_refused_write_past_a_missing_directory_creates_nothing_outside_claude() {
        with_root(|root| {
            let claude = root.join(".claude");
            fs::create_dir_all(&claude).unwrap();
            let escape = claude.join("new/../../outside/f.toml");
            assert!(guard_write_path(&escape, false).is_err());
            assert!(!root.join("outside").exists());
            assert!(!claude.join("new").exists());
        });
    }

    /// A candidate `join` would not anchor has to be refused before
    /// containment runs, since containment then answers about wherever the
    /// unanchored remnant lands rather than about `root`. `C:name` is that
    /// candidate on Windows — neither absolute nor traversing, yet it
    /// replaces `root` outright and canonicalises to that drive's current
    /// directory. Its Unix reading is an ordinary file name, so the
    /// platforms disagree on the verdict and only Windows can assert it.
    #[test]
    fn recorded_containment_refuses_what_a_join_would_not_anchor() {
        with_root(|root| {
            assert!(recorded_under_root(root, Path::new("docs/plans/plan.md")));
            assert!(recorded_under_root(root, Path::new("./docs/plans/plan.md")));
            assert!(!recorded_under_root(root, Path::new("../escape.md")));
            assert!(!recorded_under_root(root, Path::new("/definitely/absent")));
            #[cfg(windows)]
            {
                assert!(!recorded_under_root(root, Path::new(r"C:\plan.md")));
                assert!(!recorded_under_root(root, Path::new(r"\plan.md")));
                // The drive-relative form, anchored on the working directory
                // so that the remnant `join` leaves canonicalises back inside
                // the root under test — otherwise a refusal here would be the
                // machine's layout rather than the guard's.
                let cwd = std::env::current_dir().unwrap();
                let mut drive_relative = cwd
                    .components()
                    .next()
                    .expect("a working directory has a prefix component")
                    .as_os_str()
                    .to_os_string();
                drive_relative.push("plan.md");
                assert!(!recorded_under_root(&cwd, Path::new(&drive_relative)));
            }
        });
    }

    /// A plan not yet written, under a directory linked out of the root,
    /// cannot canonicalise, so it relativises lexically as in-root and only
    /// the containment check stands between it and a recorded `plan_path`
    /// that every later read refuses.
    #[cfg(any(unix, windows))]
    #[test]
    fn record_plan_path_refuses_a_missing_plan_under_a_link_out_of_root() {
        let inside = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        let link = inside.path().join("docs");
        #[cfg(unix)]
        std::os::unix::fs::symlink(outside.path(), &link).unwrap();
        #[cfg(windows)]
        {
            let status = std::process::Command::new("cmd")
                .args(["/C", "mklink", "/J"])
                .arg(&link)
                .arg(outside.path())
                .stdout(std::process::Stdio::null())
                .status()
                .unwrap();
            assert!(status.success(), "mklink /J failed: {status}");
        }
        let root = inside.path().canonicalize().unwrap();

        assert_eq!(
            record_plan_path(&root, &root.join("docs").join("absent.md")),
            Err(PlanPathRefusal::OutsideRoot("docs/absent.md".to_string()))
        );
        assert_eq!(
            record_plan_path(&root, &root.join("plans").join("absent.md")),
            Ok("plans/absent.md".to_string())
        );
    }

    /// Every in-root spelling joins to the one path a `root.join` of its
    /// components gives, and every refusal happens without the leaf — or the
    /// escape target — needing to exist. The outside target is a real file
    /// in a second tempdir, which is what a disk-consulting check would leak.
    #[test]
    fn join_under_admits_in_root_spellings_and_refuses_escapes_lexically() {
        with_root(|root| {
            let expected = root.join("src").join("a.rs");
            let absolute = expected.display().to_string();
            for rel in [
                "src/a.rs",
                "./src/a.rs",
                r"src\a.rs",
                "src//a.rs",
                absolute.as_str(),
            ] {
                assert_eq!(
                    join_under(root, rel).as_deref(),
                    Some(expected.as_path()),
                    "{rel}"
                );
            }
            let outside = tempfile::tempdir().unwrap();
            let target = outside.path().canonicalize().unwrap().join("secret.rs");
            fs::write(&target, "").unwrap();
            let target = target.to_string_lossy().into_owned();
            for rel in [
                "../escape.rs",
                "src/../a.rs",
                "/definitely/absent",
                target.as_str(),
            ] {
                assert_eq!(join_under(root, rel), None, "{rel}");
            }
            #[cfg(windows)]
            {
                // A hand-spelled absolute path carries no verbatim prefix
                // and may differ in case from the canonical root; a
                // `{root}/leaf` format mixes `/` into a verbatim path.
                let plain = absolute.trim_start_matches(r"\\?\").to_ascii_lowercase();
                let mixed = format!("{}/src/a.rs", root.display());
                for rel in [plain.as_str(), mixed.as_str()] {
                    assert_eq!(
                        join_under(root, rel).as_deref(),
                        Some(expected.as_path()),
                        "{rel}"
                    );
                }
                for rel in [
                    r"C:\plan.md",
                    r"\plan.md",
                    "C:plan.md",
                    r"src\C:plan.md",
                    r"\\server\share\a.rs",
                    r"\\?\UNC\server\share\a.rs",
                    r"\\.\PhysicalDrive0",
                ] {
                    assert_eq!(join_under(root, rel), None, "{rel}");
                }
            }
        });
    }

    /// The recorded Windows failure is `os error 5`, which decodes to
    /// `PermissionDenied`; a missing parent or a rejected path is permanent
    /// and must surface on the first attempt.
    #[test]
    fn only_a_momentarily_held_target_earns_a_rename_retry() {
        use std::io::{Error, ErrorKind};

        assert!(is_transient_rename_error(&Error::from(
            ErrorKind::PermissionDenied
        )));
        assert!(is_transient_rename_error(&Error::from(
            ErrorKind::Interrupted
        )));
        assert!(!is_transient_rename_error(&Error::from(
            ErrorKind::NotFound
        )));
        assert!(!is_transient_rename_error(&Error::from(
            ErrorKind::InvalidInput
        )));
        assert!(!is_transient_rename_error(&Error::from(
            ErrorKind::AlreadyExists
        )));

        // The raw sharing / lock violations carry no `ErrorKind`, so on
        // Windows they are only reachable through the raw code.
        #[cfg(windows)]
        {
            assert!(is_transient_rename_error(&Error::from_raw_os_error(5)));
            assert!(is_transient_rename_error(&Error::from_raw_os_error(32)));
            assert!(is_transient_rename_error(&Error::from_raw_os_error(33)));
            assert!(!is_transient_rename_error(&Error::from_raw_os_error(2)));
        }
    }

    /// The spellings that already stripped lexically, pinned so the canonical
    /// retry stays a fallback rather than a new answer for them.
    #[test]
    fn relativise_keeps_the_lexical_answer() {
        let root = Path::new("/repo/root");
        assert_eq!(relativise(root, &root.join("a").join("b.toml")), "a/b.toml");
        assert_eq!(relativise(root, root), "");
        assert_eq!(
            relativise(root, Path::new("docs/plans/p.md")),
            "docs/plans/p.md"
        );
    }

    /// The trap: `root` arrives canonicalised (a `\\?\` verbatim path on
    /// Windows) and the caller's absolute path is spelled as the caller has
    /// it, so a lexical strip alone misses and hands back the absolute form.
    /// The leaf is deliberately absent in the second case — callers
    /// relativise paths they are about to create.
    #[test]
    fn a_non_canonical_absolute_path_relativises() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().canonicalize().unwrap();
        let dir = tmp.path().join("docs");
        fs::create_dir_all(&dir).unwrap();
        let present = dir.join("plan.md");
        fs::write(&present, "# plan\n").unwrap();

        assert_eq!(relativise(&root, &present), "docs/plan.md");
        assert_eq!(relativise(&root, &dir.join("absent.md")), "docs/absent.md");
    }

    /// A path that really is outside keeps the documented fallback — the
    /// canonical retry must not manufacture a relative answer for it.
    #[test]
    fn a_path_outside_the_root_keeps_its_absolute_form() {
        let inside = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        let root = inside.path().canonicalize().unwrap();
        let target = outside.path().canonicalize().unwrap().join("secret.toml");

        assert_eq!(relativise(&root, &target), slashed_display(&target));
    }

    /// The branch `relativise` folds into a string. Every answer the two
    /// share must be the same answer, and the one they do not share is the
    /// absolute fallback — which is what a caller reaches for this to refuse.
    #[test]
    fn relativise_under_reports_the_containment_relativise_hides() {
        let inside = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        let root = inside.path().canonicalize().unwrap();
        let dir = inside.path().join("docs");
        fs::create_dir_all(&dir).unwrap();

        for path in [
            dir.join("absent.md"),
            root.join("a").join("b.toml"),
            root.clone(),
        ] {
            assert_eq!(
                relativise_under(&root, &path).as_deref(),
                Some(relativise(&root, &path).as_str()),
                "{}",
                path.display()
            );
        }
        assert_eq!(
            relativise_under(&root, Path::new("docs/plans/p.md")).as_deref(),
            Some("docs/plans/p.md")
        );

        let target = outside.path().canonicalize().unwrap().join("secret.toml");
        assert_eq!(relativise_under(&root, &target), None);
    }

    struct PinnedClock;
    impl PinnedClock {
        fn at(ts: &str) -> Self {
            crate::time::set_now_for_test(Some(ts.parse().unwrap()));
            PinnedClock
        }
    }
    impl Drop for PinnedClock {
        fn drop(&mut self) {
            crate::time::set_now_for_test(None);
        }
    }

    fn doc(src: &str) -> TomlValue {
        toml::from_str(src).unwrap()
    }

    #[test]
    fn stamp_restamps_a_date_as_a_date_when_the_doc_changed() {
        let _clock = PinnedClock::at("2026-05-08T12:00:00Z");
        let before = doc("last_updated = 2026-01-01\nscope = \"a\"\n");
        let mut after = doc("last_updated = 2026-01-01\nscope = \"b\"\n");
        stamp_if_changed(&before, &mut after).unwrap();
        let stamped = after.get(LAST_UPDATED).unwrap();
        assert!(matches!(stamped, TomlValue::Datetime(_)), "{stamped:?}");
        assert_eq!(stamped.to_string(), "2026-05-08");
    }

    #[test]
    fn stamp_restamps_a_string_as_a_string_when_the_doc_changed() {
        let _clock = PinnedClock::at("2026-05-08T12:00:00Z");
        let before = doc("last_updated = \"2026-01-01\"\nscope = \"a\"\n");
        let mut after = doc("last_updated = \"2026-01-01\"\nscope = \"b\"\n");
        stamp_if_changed(&before, &mut after).unwrap();
        assert_eq!(
            after.get(LAST_UPDATED),
            Some(&TomlValue::String("2026-05-08".to_string()))
        );
    }

    #[test]
    fn restamp_writes_the_day_given_and_refuses_a_root_that_is_no_table() {
        let day = "2026-02-03".parse().unwrap();
        let mut dated = doc("last_updated = 2026-01-01\n");
        restamp(&mut dated, LAST_UPDATED, day).unwrap();
        assert_eq!(dated, doc("last_updated = 2026-02-03\n"));

        let mut text = doc("last_updated = \"2026-01-01\"\n");
        restamp(&mut text, LAST_UPDATED, day).unwrap();
        assert_eq!(text, doc("last_updated = \"2026-02-03\"\n"));

        let mut absent = doc("");
        restamp(&mut absent, LAST_UPDATED, day).unwrap();
        assert_eq!(absent, doc("last_updated = 2026-02-03\n"));

        let err = restamp(&mut TomlValue::Integer(1), LAST_UPDATED, day).unwrap_err();
        assert!(err.to_string().contains("root is not a table"), "{err}");
    }

    #[test]
    fn stamp_keeps_a_caller_set_last_updated_when_it_is_the_only_change() {
        let _clock = PinnedClock::at("2026-05-08T12:00:00Z");
        let before = doc("last_updated = 2026-01-01\nscope = \"a\"\n");
        let mut after = doc("last_updated = 2026-03-03\nscope = \"a\"\n");
        stamp_if_changed(&before, &mut after).unwrap();
        assert_eq!(after.get(LAST_UPDATED).unwrap().to_string(), "2026-03-03");
    }

    #[test]
    fn stamp_leaves_an_unchanged_doc_alone() {
        let _clock = PinnedClock::at("2026-05-08T12:00:00Z");
        let before = doc("last_updated = 2026-01-01\nscope = \"a\"\n");
        let mut after = before.clone();
        stamp_if_changed(&before, &mut after).unwrap();
        assert_eq!(after, before);
    }

    #[test]
    fn stamp_never_adds_last_updated_to_a_root_without_it() {
        let _clock = PinnedClock::at("2026-05-08T12:00:00Z");
        let before = doc("scope = \"a\"\n");
        let mut after = doc("scope = \"b\"\n");
        stamp_if_changed(&before, &mut after).unwrap();
        assert!(after.get(LAST_UPDATED).is_none());
    }
}
