//! Integrity-sidecar helpers — the `<file>.sha256` read and write surface.
//!
//! Scope:
//!   - `IntegrityOpts` bundle (the read/write integrity flags)
//!   - `sidecar_path` + `sidecar_name` — canonical `<file>.sha256` path
//!   - `hex_lower` — lowercase hex encoding of a byte slice
//!   - `sha256_hex_of_file` — hash a file's current on-disk bytes
//!   - `verify_integrity` + `maybe_verify_integrity` — the read-side check
//!   - `refresh_sidecar` — regenerate a sidecar against current on-disk bytes
//!     without touching the TOML file itself
//!   - `refuse_crlf_stamp` + `crlf_mismatch_clause` — the line-endings refusal
//!     and diagnosis; digests themselves stay over raw bytes
//!
//! Deliberately stays free of `Cli`-coupling: `IntegrityOpts` has public
//! fields (no `from_cli` constructor here), so the root module constructs
//! instances wherever the CLI is parsed.

use anyhow::{Context, Result};
use sha2::{Digest, Sha256};
use std::fs;
use std::fs::File;
use std::io::BufReader;
use std::path::{Path, PathBuf};

use crate::errors::{ErrorKind, tagged_err};

/// Pair of integrity-sidecar-related global flags, bundled to shorten call
/// signatures for read/write paths.
#[derive(Clone, Copy)]
pub(crate) struct IntegrityOpts {
    pub(crate) write_sidecar: bool,
    pub(crate) verify_on_read: bool,
}

/// What a store's file name takes on to name its sidecar.
pub(crate) const SIDECAR_SUFFIX: &str = ".sha256";

/// Return the canonical sidecar path for `file`: `<file>.sha256`.
pub(crate) fn sidecar_path(file: &Path) -> PathBuf {
    let mut s = file.as_os_str().to_os_string();
    s.push(SIDECAR_SUFFIX);
    PathBuf::from(s)
}

/// `sidecar_path` for a file name or repo-relative path held as text.
pub fn sidecar_name(file: &str) -> String {
    format!("{file}{SIDECAR_SUFFIX}")
}

/// Lowercase hex encoding of a byte slice. Replaces the `{:x}` formatter for
/// digest outputs, which stopped implementing `LowerHex` in sha2 0.11.
///
/// Uses a byte-wise lookup table rather than `write!("{:02x}")` in a loop —
/// the formatter path dominated hot paths that hash payloads repeatedly
/// (e.g. `blocks.rs`, `io.rs`). Output is byte-for-byte identical.
pub(crate) fn hex_lower(bytes: &[u8]) -> String {
    const LUT: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(LUT[(b >> 4) as usize] as char);
        out.push(LUT[(b & 0x0f) as usize] as char);
    }
    out
}

/// Compute the SHA-256 hex digest of a file's current bytes.
///
/// Streams the file through a 64 KiB-buffered reader and feeds chunks into
/// the `Sha256` hasher via incremental `update` — sha2 0.11 dropped the
/// `io::Write` blanket impl on `Sha256`, so we drive the read loop manually
/// rather than via `io::copy`. Peak memory stays bounded by the read
/// buffer rather than the file size.
pub(crate) fn sha256_hex_of_file(file: &Path) -> Result<String> {
    use std::io::Read;
    let f = File::open(file).with_context(|| format!("opening {} for hashing", file.display()))?;
    let mut r = BufReader::with_capacity(64 * 1024, f);
    let mut h = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = r
            .read(&mut buf)
            .with_context(|| format!("reading {} for hashing", file.display()))?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    Ok(hex_lower(&h.finalize()))
}

/// SHA-256 hex of `bytes` with CRLF folded to LF. Lone CRs are content and stay.
/// Never a sidecar digest: those cover raw bytes.
pub(crate) fn sha256_hex_crlf_folded(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    let mut rest = bytes;
    while let Some(at) = rest.windows(2).position(|pair| pair == b"\r\n") {
        hasher.update(&rest[..at]);
        hasher.update(b"\n");
        rest = &rest[at + 2..];
    }
    hasher.update(rest);
    hex_lower(&hasher.finalize())
}

/// The per-repo fix for a store whose working copy holds CRLF.
const CRLF_REMEDY: &str = "pin `.claude/**/*.toml` and `.claude/**/*.sha256` to `text eol=lf` in \
                           this repo's .gitattributes, remove the file and its .sha256 sidecar, \
                           then `git checkout` both, without refreshing first";

fn holds_crlf(bytes: &[u8]) -> bool {
    bytes.windows(2).any(|pair| pair == b"\r\n")
}

/// Refuse to stamp a digest over a `.toml` holding CRLF: it would fail on every
/// LF checkout of the same commit. Other file types sit outside the `.toml` pins,
/// so they pass.
pub(crate) fn refuse_crlf_stamp(file: &Path, bytes: &[u8]) -> Result<()> {
    let is_toml = file
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("toml"));
    if !is_toml || !holds_crlf(bytes) {
        return Ok(());
    }
    Err(tagged_err(
        ErrorKind::Integrity,
        Some(file.to_owned()),
        format!(
            "refusing to stamp a sidecar for {}: it holds CRLF line endings, and the digest would fail on every LF checkout; {CRLF_REMEDY}",
            file.display()
        ),
    ))
}

/// The clause a digest-mismatch message appends when `file` holds CRLF and its
/// CRLF-folded bytes hash to the sidecar's `expected`, empty otherwise. Starts
/// with its own separator and spans no line break.
pub(crate) fn crlf_mismatch_clause(file: &Path, expected: &str) -> String {
    let Ok(bytes) = fs::read(file) else {
        return String::new();
    };
    if holds_crlf(&bytes) && expected.eq_ignore_ascii_case(&sha256_hex_crlf_folded(&bytes)) {
        format!(
            "; the file matches that digest once its CRLF line endings fold to LF, so only the line endings differ: {CRLF_REMEDY}"
        )
    } else {
        String::new()
    }
}

/// If `--verify-integrity` was set, verify the target against its sidecar.
/// Errors if the sidecar is missing or the digest disagrees.
pub(crate) fn maybe_verify_integrity(file: &Path, integrity: IntegrityOpts) -> Result<()> {
    if !integrity.verify_on_read {
        return Ok(());
    }
    verify_integrity(file)
}

/// Regenerate the `<file>.sha256` sidecar against `file`'s current on-disk
/// bytes, for a writer that put the file down outside tomlctl's TOML write
/// pipeline. Does NOT modify the file itself — the caller is trusting that
/// the current on-disk bytes are authoritative.
///
/// Refresh is a pure content-digest primitive — it hashes raw bytes and
/// never parses TOML, so a malformed file silently gets a valid sidecar.
///
/// A `.toml` holding CRLF is refused and its sidecar left as it is
/// (`refuse_crlf_stamp`).
///
/// The caller MUST wrap the call in `with_exclusive_lock(file, ...)` so
/// a concurrent writer observes a consistent (TOML, sidecar) pair.
pub(crate) fn refresh_sidecar(file: &Path) -> Result<()> {
    // Read the file's current bytes into memory, then let the shared
    // `io::write_sidecar_for` helper compute the digest and atomic-write
    // the sidecar. `refresh_sidecar` targets small TOML files (KiB, not
    // GiB) — peak memory bounded by file size is acceptable and keeps the
    // hash-and-format contract co-located with the rest of the sidecar
    // plumbing in `io.rs`.
    //
    // NotFound tagging: match directly on the `io::Error` BEFORE any
    // `with_context` wrap so the tag is attached to the innermost error
    // layer (mirrors `read_toml`'s NotFound pattern). Other I/O errors
    // fall through the untagged `with_context` branch.
    let bytes = match fs::read(file) {
        Ok(b) => b,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Err(tagged_err(
                ErrorKind::NotFound,
                Some(file.to_owned()),
                format!("refreshing sidecar: {} does not exist", file.display()),
            ));
        }
        Err(e) => {
            return Err(anyhow::Error::new(e))
                .with_context(|| format!("reading {} for sidecar refresh", file.display()));
        }
    };
    refuse_crlf_stamp(file, &bytes)?;
    crate::io::write_sidecar_for(file, &bytes)
}

pub(crate) fn verify_integrity(file: &Path) -> Result<()> {
    let sidecar = sidecar_path(file);
    if !sidecar.exists() {
        // A missing sidecar is a sidecar-surface failure — tag it as
        // `Integrity` so `--error-format json` surfaces `kind=integrity`.
        // `tagged_err` puts TaggedError at the innermost layer, whose
        // `Display` emits this message verbatim.
        return Err(tagged_err(
            ErrorKind::Integrity,
            Some(file.to_owned()),
            format!(
                "integrity check failed: sidecar {} is missing (expected `<hex>  <basename>` format — rewrite the file without --no-write-integrity to regenerate)",
                sidecar.display()
            ),
        ));
    }
    let sidecar_text = fs::read_to_string(&sidecar)
        .with_context(|| format!("reading sidecar {}", sidecar.display()))?;
    let expected = sidecar_text.split_whitespace().next().ok_or_else(|| {
        tagged_err(
            ErrorKind::Integrity,
            Some(file.to_owned()),
            format!(
                "integrity sidecar {} is empty or malformed",
                sidecar.display()
            ),
        )
    })?;
    if expected.len() != 64 || !expected.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err(tagged_err(
            ErrorKind::Integrity,
            Some(file.to_owned()),
            format!(
                "integrity sidecar {} does not contain a 64-hex-char digest (got `{}`)",
                sidecar.display(),
                expected
            ),
        ));
    }
    let actual = sha256_hex_of_file(file)?;
    if !expected.eq_ignore_ascii_case(&actual) {
        // The canonical hash-mismatch case — tag `Integrity` so downstream
        // callers can distinguish "content diverged from the sidecar" from
        // generic I/O errors without regexing prose. Report only: mismatch
        // never rewrites the sidecar.
        return Err(tagged_err(
            ErrorKind::Integrity,
            Some(file.to_owned()),
            format!(
                "integrity check failed for {}: expected {}, actual {} (sidecar: {}){}",
                file.display(),
                expected,
                actual,
                sidecar.display(),
                crlf_mismatch_clause(file, expected)
            ),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn refused_kind(file: &str, bytes: &[u8]) -> Option<ErrorKind> {
        refuse_crlf_stamp(Path::new(file), bytes).err().map(|e| {
            e.downcast_ref::<crate::errors::TaggedError>()
                .expect("a tagged refusal")
                .kind
                .clone()
        })
    }

    #[test]
    fn a_toml_holding_crlf_is_refused_as_integrity() {
        assert!(matches!(
            refused_kind("store.toml", b"a = 1\r\nb = 2\r\n"),
            Some(ErrorKind::Integrity)
        ));
        assert!(matches!(
            refused_kind("STORE.TOML", b"a = 1\r\n"),
            Some(ErrorKind::Integrity)
        ));
    }

    #[test]
    fn a_non_toml_file_holding_crlf_passes() {
        assert!(refused_kind("notes.md", b"one\r\ntwo\r\n").is_none());
        assert!(refused_kind("no-extension", b"one\r\n").is_none());
    }

    #[test]
    fn a_lone_cr_is_not_crlf() {
        assert!(refused_kind("store.toml", b"a = 1\rb = 2\r").is_none());
        assert!(refused_kind("store.toml", b"a = 1\n\rb = 2\n").is_none());
    }

    #[test]
    fn an_lf_toml_passes() {
        assert!(refused_kind("store.toml", b"a = 1\nb = 2\n").is_none());
        assert!(refused_kind("store.toml", b"").is_none());
    }
}
