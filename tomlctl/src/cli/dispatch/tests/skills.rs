//! Shared-block parity and skill-gating tests for the dispatch layer.

use crate::blocks::{self, blocks_verify, scan_block_names_warn};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::process::Command;

// ----- blocks verify ---------------------------------------------------

#[test]
fn blocks_verify_detects_drift() {
    let dir = tempfile::tempdir().unwrap();
    let a = dir.path().join("a.md");
    let b = dir.path().join("b.md");
    let good = "\
<!-- SHARED-BLOCK:flow-context START -->
line one
line two
<!-- SHARED-BLOCK:flow-context END -->
";
    fs::write(&a, good).unwrap();
    fs::write(&b, good).unwrap();
    let report = blocks_verify(&[a.clone(), b.clone()], &["flow-context".to_string()]).unwrap();
    assert!(report.ok, "equal content must be ok");

    let drifted = "\
<!-- SHARED-BLOCK:flow-context START -->
line one
DIFFERENT
<!-- SHARED-BLOCK:flow-context END -->
";
    fs::write(&b, drifted).unwrap();
    let report = blocks_verify(&[a, b], &["flow-context".to_string()]).unwrap();
    assert!(!report.ok);
    // drift entries carry per-file hash detail
    let blocks = report
        .report
        .get("blocks")
        .and_then(|v| v.as_array())
        .unwrap();
    assert_eq!(blocks.len(), 1);
    let drift_arr = blocks[0].get("drift").and_then(|v| v.as_array()).unwrap();
    assert_eq!(drift_arr.len(), 2);
    let h0 = drift_arr[0].get("hash").and_then(|v| v.as_str()).unwrap();
    let h1 = drift_arr[1].get("hash").and_then(|v| v.as_str()).unwrap();
    assert_ne!(h0, h1, "drift implies distinct hashes");
}

#[test]
fn blocks_verify_missing_marker_reports_per_file() {
    let dir = tempfile::tempdir().unwrap();
    let a = dir.path().join("a.md");
    let b = dir.path().join("b.md");
    let good = "\
<!-- SHARED-BLOCK:x START -->
body
<!-- SHARED-BLOCK:x END -->
";
    fs::write(&a, good).unwrap();
    fs::write(&b, "nothing here\n").unwrap();
    let report = blocks_verify(&[a, b], &["x".to_string()]).unwrap();
    assert!(!report.ok);
    let blocks = report
        .report
        .get("blocks")
        .and_then(|v| v.as_array())
        .unwrap();
    let missing = blocks[0].get("missing").and_then(|v| v.as_array()).unwrap();
    assert_eq!(missing.len(), 1);
}

#[test]
fn scan_block_names_warn_emits_for_typo_but_keeps_canonical() {
    // A line that looks like a SHARED-BLOCK marker but is malformed
    // (missing hyphen, wrong case, trailing whitespace) must NOT be
    // picked up as a block name, AND must NOT break verification — it's
    // only advisory. We can't easily capture stderr from within a unit
    // test without invasive plumbing; assert on the behavioural
    // guarantees instead: canonical names are still discovered and the
    // typo isn't silently treated as a block.
    let contents = "\
<!-- SHAREDBLOCK:typo START -->
should-be-ignored
<!-- SHAREDBLOCK:typo END -->
<!-- SHARED-BLOCK:real START -->
body
<!-- SHARED-BLOCK:real END -->
";
    let names = scan_block_names_warn(contents, Some("synthetic-fixture"));
    assert_eq!(names, vec!["real".to_string()]);
    // A full verify over two files, each with a typo line, still passes
    // for the canonical block.
    let dir = tempfile::tempdir().unwrap();
    let a = dir.path().join("a.md");
    let b = dir.path().join("b.md");
    fs::write(&a, contents).unwrap();
    fs::write(&b, contents).unwrap();
    let report = blocks_verify(&[a, b], &["real".to_string()]).unwrap();
    assert!(
        report.ok,
        "typo lines must not break verification: {:?}",
        report.report
    );
}

/// Every `[[block]]` in `scripts/shared-blocks.toml` as (name, absolute carrier
/// paths), in manifest order. `None` when the manifest is absent.
fn shared_block_manifest(repo_root: &Path) -> Option<Vec<(String, Vec<PathBuf>)>> {
    let manifest_path = repo_root.join("scripts").join("shared-blocks.toml");
    let text = fs::read_to_string(&manifest_path).ok()?;
    let manifest: toml::Table = toml::from_str(&text).expect("parse shared-blocks.toml");
    Some(
        manifest
            .get("block")
            .and_then(|v| v.as_array())
            .into_iter()
            .flatten()
            .filter_map(|b| b.as_table())
            .filter_map(|t| {
                let name = t.get("name").and_then(|v| v.as_str())?.to_string();
                let files = t
                    .get("files")
                    .and_then(|v| v.as_array())
                    .map(|a| {
                        a.iter()
                            .filter_map(|v| v.as_str())
                            .map(|f| repo_root.join(f))
                            .collect()
                    })
                    .unwrap_or_default();
                Some((name, files))
            })
            .collect(),
    )
}

/// Run `scripts/verify-shared-blocks.sh` — the canonical gate — over `cwd`,
/// returning whether it reported parity. `Err` carries why it could not run —
/// a skip that cannot say why is indistinguishable from a cross-check that
/// never happened.
///
/// Shelling out rather than re-deriving the shell's extraction rules in Rust.
/// A third implementation of those rules is a third thing that can drift, and
/// the one it drifted from was the mirror it existed to cross-check.
fn run_shell_gate(repo_root: &Path, cwd: &Path, manifest: Option<&str>) -> Result<bool, String> {
    let script_path = repo_root.join("scripts").join("verify-shared-blocks.sh");
    if !script_path.exists() {
        return Err(format!("{} not found", script_path.display()));
    }
    // MSYS bash reads a backslash as an escape, so hand it the slash form.
    let script = script_path.to_string_lossy().replace('\\', "/");
    let git_exec_path = crate::test_support::git_command(cwd)
        .arg("--exec-path")
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string());
    let candidates = bash_candidates(
        std::env::var_os("SHELL_GATE_BASH").map(PathBuf::from),
        git_exec_path.as_deref(),
    );
    let mut attempts = Vec::new();
    for exe in candidates {
        let mut cmd = Command::new(&exe);
        cmd.arg(&script).current_dir(cwd);
        if let Some(m) = manifest {
            cmd.env("MANIFEST", m);
        }
        let exe = exe.display();
        match cmd.output() {
            // Exit 2 is the script's own "could not run" (no gawk, no hasher,
            // unreadable manifest) — never a verdict about the tree.
            Ok(out) => match out.status.code() {
                Some(0) => return Ok(true),
                Some(1) => return Ok(false),
                other => attempts.push(format!(
                    "{exe} exited {other:?}: {}",
                    String::from_utf8_lossy(&out.stderr).trim()
                )),
            },
            Err(e) => attempts.push(format!("{exe}: {e}")),
        }
    }
    Err(attempts.join("; "))
}

/// The bash executables `run_shell_gate` tries, in order: the `SHELL_GATE_BASH`
/// override, `bash` from PATH (not on Windows), the Git for Windows bash found
/// from `git --exec-path`, then that install's default location.
fn bash_candidates(override_bash: Option<PathBuf>, git_exec_path: Option<&str>) -> Vec<PathBuf> {
    let mut candidates: Vec<PathBuf> = override_bash
        .filter(|p| !p.as_os_str().is_empty())
        .into_iter()
        .collect();
    // Windows resolves a bare `bash` to System32's WSL launcher ahead of PATH,
    // and WSL bash cannot open the `C:/` script path.
    if !cfg!(windows) {
        candidates.push(PathBuf::from("bash"));
    }
    // Git for Windows reports `<root>/mingw64/libexec/git-core`; bash is
    // `<root>/bin/bash.exe`.
    if let Some(root) = git_exec_path
        .map(Path::new)
        .and_then(Path::parent)
        .and_then(Path::parent)
        .and_then(Path::parent)
    {
        candidates.push(root.join("bin").join("bash.exe"));
    }
    let default_install = PathBuf::from(r"C:\Program Files\Git\bin\bash.exe");
    if !candidates.contains(&default_install) {
        candidates.push(default_install);
    }
    candidates
}

#[test]
fn bash_candidates_put_the_override_first_and_derive_git_bash() {
    let bare: &[PathBuf] = if cfg!(windows) {
        &[]
    } else {
        &[PathBuf::from("bash")]
    };
    let default_install = PathBuf::from(r"C:\Program Files\Git\bin\bash.exe");

    let mut expected = vec![PathBuf::from("E:/custom/bash.exe")];
    expected.extend_from_slice(bare);
    expected.push(Path::new("D:/Tools/Git").join("bin").join("bash.exe"));
    expected.push(default_install.clone());
    assert_eq!(
        bash_candidates(
            Some(PathBuf::from("E:/custom/bash.exe")),
            Some("D:/Tools/Git/mingw64/libexec/git-core"),
        ),
        expected
    );

    let mut expected = bare.to_vec();
    expected.push(default_install);
    assert_eq!(
        bash_candidates(Some(PathBuf::new()), None),
        expected,
        "an empty override is no override"
    );
}

/// Whether `blocks_verify` reports parity for every block the manifest names.
fn mirror_verdict(manifest: &[(String, Vec<PathBuf>)]) -> bool {
    manifest.iter().all(|(name, carriers)| {
        blocks_verify(carriers, std::slice::from_ref(name))
            .map(|r| r.ok)
            .unwrap_or(false)
    })
}

/// The two gates must reach the same verdict on the same tree. Iterating the
/// manifest rather than naming blocks means a block added later is covered from
/// the moment it is listed.
#[test]
fn blocks_verify_agrees_with_shell_gate() {
    let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let repo_root = crate_dir.parent().expect("repo root").to_path_buf();
    let Some(manifest) = shared_block_manifest(&repo_root) else {
        eprintln!("blocks_verify_agrees_with_shell_gate: manifest not found, skipping");
        return;
    };
    if !manifest.iter().flat_map(|(_, f)| f).all(|p| p.exists()) {
        eprintln!("blocks_verify_agrees_with_shell_gate: carrier files not found, skipping");
        return;
    }
    // The shell verifier exits 2 when the manifest yields no (block, file)
    // pairs; an empty manifest here would otherwise be an unconditional pass.
    assert!(
        !manifest.is_empty(),
        "scripts/shared-blocks.toml declares no `[[block]]` entries — \
         this gate would check nothing"
    );
    let thin: Vec<&str> = manifest
        .iter()
        .filter(|(_, c)| c.len() < 2)
        .map(|(n, _)| n.as_str())
        .collect();
    assert!(
        thin.is_empty(),
        "block(s) listed with fewer than two carriers, so parity means nothing \
         for them: {thin:?}"
    );

    let mirror = mirror_verdict(&manifest);
    let shell = match run_shell_gate(&repo_root, &repo_root, None) {
        Ok(v) => v,
        Err(why) => {
            eprintln!(
                "blocks_verify_agrees_with_shell_gate: shell gate not runnable \
                 ({why}), asserting the mirror alone"
            );
            assert!(mirror, "blocks_verify reports drift on the working tree");
            return;
        }
    };
    assert_eq!(
        mirror, shell,
        "the two gates disagree about this tree: `tomlctl blocks verify` says \
         ok={mirror}, `bash scripts/verify-shared-blocks.sh` says ok={shell} — \
         the shell verifier is canonical (see the tomlctl::blocks module header)"
    );
}

/// The divergence both gates are held to: a carrier whose marker line survives
/// with a CR, and a carrier whose span is empty. Each is a failure on the shell
/// side, so each must be a failure here.
#[test]
fn both_gates_reject_a_cr_marker_and_an_empty_span() {
    let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let repo_root = crate_dir.parent().expect("repo root").to_path_buf();
    let dir = tempfile::tempdir().unwrap();

    // A `\r\r\n` marker line, not `\r\n`: the gawk the hook requires reads in
    // text mode and strips one CR, so only the second survives into the record
    // its extractor compares.
    let lf = "<!-- SHARED-BLOCK:foo START -->\nline one\n<!-- SHARED-BLOCK:foo END -->\n";
    let cases: [(&str, &str); 2] = [
        (
            "cr-marker",
            "<!-- SHARED-BLOCK:foo START -->\r\r\nline one\n<!-- SHARED-BLOCK:foo END -->\n",
        ),
        (
            "empty-span",
            "<!-- SHARED-BLOCK:foo START -->\n<!-- SHARED-BLOCK:foo END -->\n",
        ),
    ];

    for (label, defective) in cases {
        // Matching carriers for the empty-span case, so the only thing that can
        // fail it is the emptiness itself.
        let a = if label == "empty-span" { defective } else { lf };
        assert_both_gates_reject(&repo_root, &dir.path().join(label), label, a, defective);
    }
}

/// Two well-formed carriers whose spans differ, and a carrier holding only an
/// END marker. The shell gate decides both by comparing extracted text, so each
/// must be a failure on both sides.
#[test]
fn both_gates_reject_drift_and_a_missing_start() {
    let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let repo_root = crate_dir.parent().expect("repo root").to_path_buf();
    let dir = tempfile::tempdir().unwrap();

    let lf = "<!-- SHARED-BLOCK:foo START -->\nline one\n<!-- SHARED-BLOCK:foo END -->\n";
    let cases: [(&str, &str); 2] = [
        (
            "drift",
            "<!-- SHARED-BLOCK:foo START -->\nline two\n<!-- SHARED-BLOCK:foo END -->\n",
        ),
        ("missing-start", "line one\n<!-- SHARED-BLOCK:foo END -->\n"),
    ];

    for (label, defective) in cases {
        assert_both_gates_reject(&repo_root, &dir.path().join(label), label, lf, defective);
    }
}

/// Writes carriers `a.md` and `b.md` and a one-block manifest naming them into
/// `case_dir`, then asserts that `blocks_verify` and the shell gate each reject
/// the pair. The shell half is skipped, with a reason, when it cannot run.
fn assert_both_gates_reject(repo_root: &Path, case_dir: &Path, label: &str, a: &str, b: &str) {
    fs::create_dir_all(case_dir).unwrap();
    let a_path = case_dir.join("a.md");
    let b_path = case_dir.join("b.md");
    fs::write(&a_path, a).unwrap();
    fs::write(&b_path, b).unwrap();
    fs::write(
        case_dir.join("manifest.toml"),
        "[[block]]\nname = \"foo\"\nfiles = [\n  \"a.md\",\n  \"b.md\",\n]\n",
    )
    .unwrap();

    let report = blocks_verify(&[a_path, b_path], &["foo".to_string()]).unwrap();
    assert!(
        !report.ok,
        "{label}: the mirror must reject what the shell gate rejects: {:?}",
        report.report
    );

    // The shell verifier resolves its paths from the git top level, so the
    // fixture needs to be one.
    let inited = crate::test_support::git_command(case_dir)
        .args(["init", "-q", "."])
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    if !inited {
        eprintln!("{label}: git init failed, skipping the shell half");
        return;
    }
    match run_shell_gate(repo_root, case_dir, Some("manifest.toml")) {
        Ok(shell_ok) => assert!(
            !shell_ok,
            "{label}: shell gate accepted a fixture the mirror rejects"
        ),
        Err(why) => eprintln!("{label}: shell gate not runnable ({why}), shell half skipped"),
    }
}

#[test]
fn blocks_verify_reproduces_shell_hashes() {
    // Pin the shell verifier's hash for `forbidden-working-tree-ops`, one of
    // the blocks `scripts/shared-blocks.toml` enumerates, so this Rust mirror
    // is held to the same bytes `scripts/verify-shared-blocks.sh` computes. A
    // drift then surfaces as a named-hash mismatch rather than a confusing
    // "missing" report.
    let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let repo_root = crate_dir.parent().expect("repo root").to_path_buf();

    // Derive each block's carrier file list from the single source of
    // truth — `scripts/shared-blocks.toml` — rather than duplicating the
    // lists here. The manifest's `files` entries are repo-relative; join
    // each onto `repo_root` to recover the absolute paths the verifier
    // (and the graceful-skip guard) expect.
    let Some(manifest) = shared_block_manifest(&repo_root) else {
        eprintln!("blocks_verify_reproduces_shell_hashes: manifest not found, skipping");
        return;
    };
    let carriers_for = |name: &str| -> Vec<PathBuf> {
        manifest
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, files)| files.clone())
            .unwrap_or_default()
    };

    let forbidden_pair = carriers_for("forbidden-working-tree-ops");

    // Only run when every file is present. The test crate is consumable
    // in isolation; degrade gracefully if someone packages it without
    // the command tree.
    if !forbidden_pair.iter().all(|p| p.exists()) {
        eprintln!("blocks_verify_reproduces_shell_hashes: command files not found, skipping");
        return;
    }

    // On hash-drift the bare `assertion_failed` message is hard to
    // act on — the caller sees "block X hash drift" and has to reverse-
    // engineer both the actual hash and which file(s) moved. Emit a
    // structured multi-line message instead:
    //   - expected (the pinned constant that's now stale)
    //   - actual   (the in-parity hash currently produced by the blocks
    //              under test; absent when parity itself is broken)
    //   - per-file hashes (for parity: the single hash each file maps
    //              to; for drift: every (file, hash) pair so the
    //              operator can spot the outlier file without re-running)
    //   - remediation (the literal pinned-hash constant update to make)
    let expect_hash = |report: &blocks::BlocksReport, name: &str, expected: &str| {
        let blocks_arr = report
            .report
            .get("blocks")
            .and_then(|v| v.as_array())
            .expect("blocks array");
        let block = blocks_arr
            .iter()
            .find(|b| b.get("name").and_then(|v| v.as_str()) == Some(name))
            .unwrap_or_else(|| panic!("block `{name}` missing from report: {:?}", report.report));

        // The "happy" shape (`blocks_verify` reports parity): a single
        // `hash` field + a `files` array. Compare the pinned constant
        // against it; on mismatch, print every contributing file so the
        // operator can copy the new hash into the source.
        if let Some(hash) = block.get("hash").and_then(|v| v.as_str()) {
            if hash != expected {
                let files: Vec<String> = block
                    .get("files")
                    .and_then(|v| v.as_array())
                    .map(|arr| {
                        arr.iter()
                            .filter_map(|v| v.as_str().map(String::from))
                            .collect()
                    })
                    .unwrap_or_default();
                let mut msg = String::new();
                msg.push_str(&format!("block `{name}` pinned-hash drift\n"));
                msg.push_str(&format!("  expected: {expected}\n"));
                msg.push_str(&format!("  actual:   {hash}\n"));
                msg.push_str("  per-file (all match each other):\n");
                for f in &files {
                    msg.push_str(&format!("    {f}: {hash}\n"));
                }
                msg.push_str(&format!(
                    "  fix: update the pinned hash for `{name}` to {hash}"
                ));
                panic!("{msg}");
            }
            return;
        }

        // The "sad" shape: `blocks_verify` already detected drift across
        // files — there is no single `hash`, only a `drift` array of
        // per-file hashes. Emit all of them so the operator can see
        // both WHICH file moved and whether the pinned constant is
        // stale as well.
        let drift_arr = block
            .get("drift")
            .and_then(|v| v.as_array())
            .unwrap_or_else(|| {
                panic!("block `{name}` has neither `hash` nor `drift`: {:?}", block)
            });
        let mut msg = String::new();
        msg.push_str(&format!(
            "block `{name}` parity broken across files (pre-pinned-hash check)\n"
        ));
        msg.push_str(&format!("  expected (pinned): {expected}\n"));
        msg.push_str("  per-file hashes (should be identical, but differ):\n");
        for entry in drift_arr {
            let f = entry
                .get("file")
                .and_then(|v| v.as_str())
                .unwrap_or("<unknown>");
            let h = entry
                .get("hash")
                .and_then(|v| v.as_str())
                .unwrap_or("<no-hash>");
            msg.push_str(&format!("    {f}: {h}\n"));
        }
        msg.push_str(
            "  fix: restore block parity across the listed files first, \
             then re-run this test to see whether the pinned constant \
             also needs updating",
        );
        panic!("{msg}");
    };

    // --- 2-file forbidden-working-tree-ops block (spans the two implement
    //     agent files) ---
    let report =
        blocks_verify(&forbidden_pair, &["forbidden-working-tree-ops".to_string()]).unwrap();
    assert!(
        report.ok,
        "forbidden-working-tree-ops block must be parity: {:?}",
        report.report
    );
    expect_hash(
        &report,
        "forbidden-working-tree-ops",
        "d801124c64a4cb13658bc4c122dac75d969c7857b356c52738663fc6c5e884f5",
    );
}

/// The date-key names enumerated in the prose of the tomlctl skill's `write`
/// reference: the run of backtick-quoted names between the two em-dashes that
/// follow the `` `DATE_KEYS` set `` anchor.
///
/// The search is clamped to the paragraph carrying the anchor, so a re-wrapped
/// sentence still parses while a missing dash cannot reach forward and collect
/// unrelated backticked prose. A rewrite that drops the anchor, either dash, or
/// the backticks yields an empty set — which the caller must reject rather than
/// read as agreement.
fn enumerated_date_keys(text: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let Some(anchor) = text.find("`DATE_KEYS` set") else {
        return out;
    };
    let tail = &text[anchor..];
    let paragraph_end = tail
        .find("\n\n")
        .into_iter()
        .chain(tail.find("\n\r\n"))
        .min()
        .unwrap_or(tail.len());
    let rest = &tail[..paragraph_end];
    let Some(open) = rest.find('—') else {
        return out;
    };
    let after = &rest[open + '—'.len_utf8()..];
    let Some(close) = after.find('—') else {
        return out;
    };

    let segments: Vec<&str> = after[..close].split('`').collect();
    let mut i = 1;
    while i + 1 < segments.len() {
        out.insert(segments[i].to_string());
        i += 2;
    }
    out
}

/// `DATE_KEYS` is enumerated verbatim in the tomlctl skill's `write` reference,
/// with nothing but a doc comment asking the next editor to widen both. That
/// instruction has already been missed once. The crate gates the slice against
/// its `is_date_key` jump table the same way.
#[test]
fn write_reference_enumerates_every_date_key() {
    let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let repo_root = crate_dir.parent().expect("repo root").to_path_buf();
    let reference = repo_root
        .join("claude")
        .join("skills")
        .join("tomlctl")
        .join("references")
        .join("write.md");
    let Ok(text) = fs::read_to_string(&reference) else {
        eprintln!("write_reference_enumerates_every_date_key: write.md not found, skipping");
        return;
    };
    let rel = repo_relative(&reference, &repo_root);

    let documented = enumerated_date_keys(&text);
    assert!(
        !documented.is_empty(),
        "write_reference_enumerates_every_date_key: parsed zero names out of \
         {rel} — the enumeration must stay a run of backtick-quoted names \
         between the two em-dashes following the `DATE_KEYS` set anchor, or \
         this gate compares an empty set against itself"
    );

    let declared: BTreeSet<String> = crate::convert::DATE_KEYS
        .iter()
        .map(|k| (*k).to_string())
        .collect();
    if documented != declared {
        let mut msg = format!(
            "write_reference_enumerates_every_date_key: {rel} and `DATE_KEYS` in \
             tomlctl/src/convert.rs disagree:\n"
        );
        let undocumented: Vec<&String> = declared.difference(&documented).collect();
        let stale: Vec<&String> = documented.difference(&declared).collect();
        if !undocumented.is_empty() {
            msg.push_str(&format!(
                "  in DATE_KEYS, absent from the reference: {undocumented:?}\n"
            ));
        }
        if !stale.is_empty() {
            msg.push_str(&format!(
                "  in the reference, absent from DATE_KEYS: {stale:?}\n"
            ));
        }
        msg.push_str("  fix: widen the constant and the reference in lockstep");
        panic!("{msg}");
    }
}

/// The extractor behind `write_reference_enumerates_every_date_key`, over
/// synthetic prose so the live reference cannot make it look right by accident.
/// Every rejected shape returns the empty set, which is exactly the input the
/// caller's non-empty assertion exists to catch.
#[test]
fn enumerated_date_keys_needs_the_documented_shape() {
    let sentence = "Date-shaped strings (`YYYY-MM-DD`) in the `DATE_KEYS` set — \
                    `created`, `updated`, `last_seen` — are promoted. The \
                    `DATE_KEYS` constant in `tomlctl/src/convert.rs` owns the set.";
    let keys = enumerated_date_keys(sentence);
    assert_eq!(
        keys,
        ["created", "last_seen", "updated"]
            .iter()
            .map(|s| s.to_string())
            .collect::<BTreeSet<_>>(),
        "names outside the em-dash span must not leak in"
    );

    for empty in [
        // No anchor: the sentence was rewritten around the constant.
        "the promoted keys are `created`, `updated`",
        // Anchor, but the enumeration lost its dashes.
        "keys in the `DATE_KEYS` set: `created`, `updated` are promoted",
        // Only an opening dash — an unterminated span names nothing.
        "the `DATE_KEYS` set — `created`, `updated` are promoted",
        // Dashes, but the names lost their backticks.
        "the `DATE_KEYS` set — created, updated — are promoted",
    ] {
        assert!(
            enumerated_date_keys(empty).is_empty(),
            "must parse to nothing rather than a partial set: {empty}"
        );
    }
}

/// Backtick-quoted spans of `text`, in order.
fn quoted(text: &str) -> Vec<&str> {
    text.split('`').skip(1).step_by(2).collect()
}

/// `text` without its `open`…`close` spans. The skill's spans do not nest.
fn without_spans(text: &str, open: char, close: char) -> String {
    let mut out = String::with_capacity(text.len());
    let mut depth = 0usize;
    for ch in text.chars() {
        if ch == open {
            depth += 1;
        } else if ch == close {
            depth = depth.saturating_sub(1);
        } else if depth == 0 {
            out.push(ch);
        }
    }
    out
}

fn field_name(quoted: &str) -> String {
    quoted.trim_end_matches("[]").to_string()
}

type Documented = BTreeMap<String, (BTreeSet<String>, BTreeMap<String, BTreeSet<String>>)>;

/// Per type, the required fields and enum sets of the skill's type table.
/// A cell's required fields are the names before its first `;`, with
/// parentheticals and `∈ {…}` sets dropped; `each ∈ {…}` applies the set
/// to every name ahead of it.
fn documented_types(skill: &str) -> Documented {
    let mut out = Documented::new();
    let Some(anchor) = skill.find("### Type vocabulary") else {
        return out;
    };
    let rows = skill[anchor..]
        .lines()
        .map(str::trim)
        .skip_while(|line| !line.starts_with('|'))
        .take_while(|line| line.starts_with('|'))
        .filter(|line| line.starts_with("| `"));
    for row in rows {
        let Some((ty_cell, cell)) = row.trim_matches('|').split_once('|') else {
            continue;
        };
        let Some(ty) = quoted(ty_cell).first().map(|t| t.to_string()) else {
            continue;
        };
        let cell = without_spans(cell, '(', ')');
        let head = cell.split(';').next().unwrap_or_default();
        let required = quoted(&without_spans(head, '{', '}'))
            .into_iter()
            .map(field_name)
            .collect();

        let mut enums = BTreeMap::new();
        let mut rest = cell.as_str();
        let mut consumed = 0;
        while let Some(at) = rest.find("∈ {") {
            let prefix = cell[consumed..consumed + at].trim_end();
            let after = &rest[at + "∈ {".len()..];
            let Some(end) = after.find('}') else { break };
            let values: BTreeSet<String> = quoted(&after[..end])
                .into_iter()
                .map(str::to_string)
                .collect();
            let fields: Vec<String> = match prefix.strip_suffix("each") {
                Some(names) => {
                    let clause = names.rfind([';', '}']).map_or(names, |i| &names[i + 1..]);
                    quoted(clause).into_iter().map(field_name).collect()
                }
                None => quoted(prefix)
                    .last()
                    .copied()
                    .map(field_name)
                    .into_iter()
                    .collect(),
            };
            for field in fields {
                enums.insert(field, values.clone());
            }
            let advance = at + "∈ {".len() + end + 1;
            consumed += advance;
            rest = &rest[advance..];
        }
        out.insert(ty, (required, enums));
    }
    out
}

/// `(field, cap, unit)` per name in the skill's field-length-caps bullets,
/// `unit` being `bytes` or `elements`.
fn documented_caps(skill: &str) -> Vec<(String, usize, &'static str)> {
    let mut out = Vec::new();
    let Some(anchor) = skill.find("#### Field length caps") else {
        return out;
    };
    let bullets = skill[anchor..]
        .lines()
        .map(str::trim)
        .skip_while(|line| !line.starts_with("- `"))
        .take_while(|line| line.starts_with("- `"));
    for bullet in bullets {
        let Some((names, bound)) = bullet.split_once('≤') else {
            continue;
        };
        let (digits, unit) = if let Some(open) = bound.find('(') {
            (&bound[open + 1..], "bytes")
        } else {
            (bound.trim_start(), "elements")
        };
        let digits: String = digits.chars().take_while(char::is_ascii_digit).collect();
        let Ok(cap) = digits.parse::<usize>() else {
            continue;
        };
        for name in quoted(names) {
            out.push((name.to_string(), cap, unit));
        }
    }
    out
}

/// `flow::record_schema` and the `flow-contract-execution-record-schema` skill
/// each state the entry contract; this keeps the type table and the length
/// caps of the two in step. Skips when the checkout carries no skill tree.
#[test]
fn skill_states_the_enforced_contract() {
    use crate::flow::{FAILED_IDS_CAP, RecordType, TEXT_CAPS, TYPES, type_enums, type_required};

    let skill_path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("repo root")
        .join("claude/skills/flow-contract-execution-record-schema/SKILL.md");
    let Ok(skill) = fs::read_to_string(&skill_path) else {
        eprintln!("skill_states_the_enforced_contract: skill not found, skipping");
        return;
    };

    let documented = documented_types(&skill);
    let documented_names: Vec<&str> = documented.keys().map(String::as_str).collect();
    let mut declared_names = TYPES.to_vec();
    declared_names.sort_unstable();
    assert_eq!(
        documented_names, declared_names,
        "the skill's type table and `RecordType` disagree on the vocabulary"
    );

    for ty in RecordType::ALL {
        let (required, enums) = &documented[ty.as_str()];
        let declared: BTreeSet<String> = type_required(ty).iter().map(|f| f.to_string()).collect();
        assert_eq!(
            required,
            &declared,
            "required fields of `{}` differ between the skill and `type_required`",
            ty.as_str()
        );
        let declared: BTreeMap<String, BTreeSet<String>> = type_enums(ty)
            .iter()
            .map(|(field, allowed)| {
                let values = allowed.iter().map(|v| v.to_string()).collect();
                (field.to_string(), values)
            })
            .collect();
        assert_eq!(
            enums,
            &declared,
            "enum sets of `{}` differ between the skill and `type_enums`",
            ty.as_str()
        );
    }

    let caps = documented_caps(&skill);
    let text_caps: BTreeMap<String, usize> = caps
        .iter()
        .filter(|(_, _, unit)| *unit == "bytes")
        .map(|(name, cap, _)| (name.clone(), *cap))
        .collect();
    let declared: BTreeMap<String, usize> = TEXT_CAPS
        .iter()
        .map(|(name, cap)| (name.to_string(), *cap))
        .collect();
    assert_eq!(
        text_caps, declared,
        "the skill's byte caps and `TEXT_CAPS` disagree"
    );
    let element_caps: Vec<(&str, usize)> = caps
        .iter()
        .filter(|(_, _, unit)| *unit == "elements")
        .map(|(name, cap, _)| (name.as_str(), *cap))
        .collect();
    assert_eq!(
        element_caps,
        vec![("failed_ids", FAILED_IDS_CAP)],
        "the skill's element caps and `FAILED_IDS_CAP` disagree"
    );
}

/// Anthropic's skill-authoring guidance caps a SKILL.md body at 500 lines
/// and nothing upstream enforces it, so a body drifts past the ceiling with
/// no signal at all. Same graceful skip as `command_lint` for a checkout
/// without the harness tree.
#[test]
fn skill_bodies_under_line_ceiling() {
    const CEILING: usize = 500;

    let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let repo_root = crate_dir.parent().expect("repo root").to_path_buf();
    let skills_dir = repo_root.join("claude").join("skills");
    if !skills_dir.exists() {
        eprintln!("skill_bodies_under_line_ceiling: claude/skills/ not found, skipping");
        return;
    }

    let mut offenders: Vec<(String, usize)> = Vec::new();
    for entry in fs::read_dir(&skills_dir)
        .expect("read claude/skills")
        .flatten()
    {
        let body = entry.path().join("SKILL.md");
        let Ok(text) = fs::read_to_string(&body) else {
            continue;
        };
        let lines = text.lines().count();
        if lines > CEILING {
            let rel = body
                .strip_prefix(&repo_root)
                .unwrap_or(&body)
                .to_string_lossy()
                .replace('\\', "/");
            offenders.push((rel, lines));
        }
    }
    offenders.sort();

    if !offenders.is_empty() {
        let mut msg = format!(
            "skill_bodies_under_line_ceiling: {} skill body/bodies over the \
             {CEILING}-line ceiling. Move the overflow into \
             `references/*.md` and leave a navigational body:\n",
            offenders.len()
        );
        for (f, n) in &offenders {
            msg.push_str(&format!("  {f}: {n} lines ({} over)\n", n - CEILING));
        }
        panic!("{msg}");
    }
}

/// A reference file is where an over-long body gets moved to, so leaving it
/// ungated just relocates the drift. The ceiling is looser than a body's:
/// a reference is read on demand rather than loaded with the skill.
#[test]
fn skill_references_under_line_ceiling() {
    const CEILING: usize = 600;

    let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let repo_root = crate_dir.parent().expect("repo root").to_path_buf();
    let skills_dir = repo_root.join("claude").join("skills");
    if !skills_dir.exists() {
        eprintln!("skill_references_under_line_ceiling: claude/skills/ not found, skipping");
        return;
    }

    let mut offenders: Vec<(String, usize)> = Vec::new();
    for entry in fs::read_dir(&skills_dir)
        .expect("read claude/skills")
        .flatten()
    {
        let references = entry.path().join("references");
        let Ok(files) = fs::read_dir(&references) else {
            continue;
        };
        for file in files.flatten() {
            let path = file.path();
            if path.extension().and_then(|e| e.to_str()) != Some("md") {
                continue;
            }
            let Ok(text) = fs::read_to_string(&path) else {
                continue;
            };
            let lines = text.lines().count();
            if lines > CEILING {
                let rel = path
                    .strip_prefix(&repo_root)
                    .unwrap_or(&path)
                    .to_string_lossy()
                    .replace('\\', "/");
                offenders.push((rel, lines));
            }
        }
    }
    offenders.sort();

    if !offenders.is_empty() {
        let mut msg = format!(
            "skill_references_under_line_ceiling: {} reference file(s) over the \
             {CEILING}-line ceiling. Split the overflow into a further \
             `references/*.md` and link it from the body:\n",
            offenders.len()
        );
        for (f, n) in &offenders {
            msg.push_str(&format!("  {f}: {n} lines ({} over)\n", n - CEILING));
        }
        panic!("{msg}");
    }
}

/// The `description` value from a SKILL.md's YAML frontmatter, with surrounding
/// quotes stripped and indented continuation lines folded in with one space.
/// `None` when there is no frontmatter or no `description` key.
fn frontmatter_description(text: &str) -> Option<String> {
    let mut lines = text.lines().map(|l| l.trim_end_matches('\r'));
    if lines.next()? != "---" {
        return None;
    }
    let mut value: Option<String> = None;
    for line in lines {
        if line == "---" {
            break;
        }
        if let Some(v) = value.as_mut() {
            if line.starts_with([' ', '\t']) {
                v.push(' ');
                v.push_str(line.trim());
                continue;
            }
            break;
        }
        if let Some(rest) = line.strip_prefix("description:") {
            value = Some(rest.trim().to_string());
        }
    }
    let value = value?;
    let unquoted = if value.len() >= 2 && value.starts_with('"') && value.ends_with('"') {
        value[1..value.len() - 1].replace("\\\"", "\"")
    } else if value.len() >= 2 && value.starts_with('\'') && value.ends_with('\'') {
        value[1..value.len() - 1].replace("''", "'")
    } else {
        value
    };
    Some(unquoted)
}

/// The Agent Skills specification caps a skill's `description` at 1024
/// characters, and Claude Code truncates an over-long one in the skill
/// listing, so the trigger conditions at its tail stop reaching the model.
#[test]
fn skill_descriptions_under_spec_cap() {
    const CAP: usize = 1024;

    let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let repo_root = crate_dir.parent().expect("repo root").to_path_buf();
    let skills_dir = repo_root.join("claude").join("skills");
    if !skills_dir.exists() {
        eprintln!("skill_descriptions_under_spec_cap: claude/skills/ not found, skipping");
        return;
    }

    // Plugin skills load into the same listing, so they share the cap.
    let mut skill_dirs: Vec<PathBuf> = fs::read_dir(&skills_dir)
        .expect("read claude/skills")
        .flatten()
        .map(|e| e.path())
        .collect();
    if let Ok(plugins) = fs::read_dir(repo_root.join("claude").join("plugins")) {
        for plugin in plugins.flatten() {
            if let Ok(skills) = fs::read_dir(plugin.path().join("skills")) {
                skill_dirs.extend(skills.flatten().map(|e| e.path()));
            }
        }
    }

    let mut checked = 0usize;
    let mut offenders: Vec<(String, String)> = Vec::new();
    for dir in skill_dirs {
        let body = dir.join("SKILL.md");
        let Ok(text) = fs::read_to_string(&body) else {
            continue;
        };
        let rel = repo_relative(&body, &repo_root);
        match frontmatter_description(&text) {
            None => offenders.push((rel, "no frontmatter `description`".to_string())),
            Some(d) => {
                checked += 1;
                let n = d.chars().count();
                if n > CAP {
                    offenders.push((rel, format!("{n} chars ({} over)", n - CAP)));
                }
            }
        }
    }
    offenders.sort();

    assert!(
        checked > 0,
        "skill_descriptions_under_spec_cap: read no description under claude/skills/ — \
         the walk or the frontmatter extractor is broken, not the corpus"
    );
    if !offenders.is_empty() {
        let mut msg = format!(
            "skill_descriptions_under_spec_cap: {} skill(s) over the {CAP}-character \
             `description` cap. Keep what the skill is and when to use it; drop \
             enumerations the body already carries:\n",
            offenders.len()
        );
        for (f, why) in &offenders {
            msg.push_str(&format!("  {f}: {why}\n"));
        }
        panic!("{msg}");
    }
}

#[test]
fn frontmatter_description_reads_the_yaml_shapes_in_use() {
    assert_eq!(
        frontmatter_description("---\r\nname: x\r\ndescription: \"a \\\"b\\\" c\"\r\n---\r\n"),
        Some("a \"b\" c".to_string()),
        "double-quoted, CRLF"
    );
    assert_eq!(
        frontmatter_description("---\nname: x\ndescription: plain `a` — b\n---\nbody\n"),
        Some("plain `a` — b".to_string()),
        "plain scalar"
    );
    assert_eq!(
        frontmatter_description("---\ndescription: one\n  two\nname: x\n---\n"),
        Some("one two".to_string()),
        "continuation lines fold into the value"
    );
    assert_eq!(
        frontmatter_description("---\nname: x\n---\ndescription: in the body\n"),
        None,
        "a body line is not frontmatter"
    );
    assert_eq!(
        frontmatter_description("description: no fence\n"),
        None,
        "no frontmatter"
    );
}

/// Every markdown file the link check scans: each skill's body plus one level
/// of its `references/`, sorted.
fn skill_markdown_files(skills_dir: &Path) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = Vec::new();
    let Ok(entries) = fs::read_dir(skills_dir) else {
        return files;
    };
    for entry in entries.flatten() {
        let skill_dir = entry.path();
        if !skill_dir.is_dir() {
            continue;
        }
        let body = skill_dir.join("SKILL.md");
        if body.is_file() {
            files.push(body);
        }
        if let Ok(refs) = fs::read_dir(skill_dir.join("references")) {
            for r in refs.flatten() {
                let p = r.path();
                if p.is_file() && p.extension().and_then(|e| e.to_str()) == Some("md") {
                    files.push(p);
                }
            }
        }
    }
    files.sort();
    files
}

/// The inline-link targets in `text`, in source order, with any `"title"`
/// suffix dropped. Reference-style links (`[a][b]`) carry no target and an
/// escaped `\](` is not a link, so neither appears.
fn markdown_link_targets(text: &str) -> Vec<&str> {
    let bytes = text.as_bytes();
    let mut out: Vec<&str> = Vec::new();
    let mut cursor = 0usize;
    while let Some(rel) = text[cursor..].find("](") {
        let open = cursor + rel + 2;
        cursor = open;
        if open >= 3 && bytes[open - 3] == b'\\' {
            continue;
        }
        let Some(close) = text[open..].find(')') else {
            break;
        };
        let target = text[open..open + close].trim();
        cursor = open + close + 1;
        if let Some(target) = target.split_whitespace().next() {
            out.push(target);
        }
    }
    out
}

/// Collapse `.` and `..` without touching the filesystem, so a resolved path
/// is reportable as the location a reader would go and create.
fn lexical_normalise(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                if !out.pop() {
                    out.push("..");
                }
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

fn repo_relative(path: &Path, repo_root: &Path) -> String {
    path.strip_prefix(repo_root)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}

/// Link-existence outcome over one file set.
#[derive(Default)]
struct MarkdownLinkReport {
    /// Relative path targets resolved against their linking file's directory.
    /// Zero means the walk found nothing and the check proved nothing.
    checked: usize,
    /// (linking file, raw target, resolved path that is absent).
    broken: Vec<(String, String, String)>,
}

/// Resolve every relative path link in `files` against its own linking file's
/// directory. Absolute URLs and pure-anchor links name no path; a `#fragment`
/// on a path link is dropped, since anchor resolution needs GitHub's slug
/// algorithm and is out of scope.
fn check_markdown_links(files: &[PathBuf], repo_root: &Path) -> MarkdownLinkReport {
    let mut report = MarkdownLinkReport::default();

    for file in files {
        let Ok(text) = fs::read_to_string(file) else {
            continue;
        };
        let rel = repo_relative(file, repo_root);
        let dir = file.parent().unwrap_or(Path::new("."));

        for target in markdown_link_targets(&text) {
            if target.starts_with('#') || target.contains("://") || target.starts_with("mailto:") {
                continue;
            }
            let path_part = target.split('#').next().unwrap_or("");
            if path_part.is_empty() {
                continue;
            }
            report.checked += 1;
            let resolved = dir.join(path_part);
            if !resolved.exists() {
                report.broken.push((
                    rel.clone(),
                    target.to_string(),
                    repo_relative(&lexical_normalise(&resolved), repo_root),
                ));
            }
        }
    }

    report
}

/// A skill's cross-references are its navigation, and a body trimmed under the
/// line ceiling pushes ever more of itself behind them — so a link to a file
/// that was renamed or never split out strands the content silently. Same
/// graceful skip as `command_lint` for a checkout without the harness tree.
#[test]
fn skill_markdown_links_resolve() {
    let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let repo_root = crate_dir.parent().expect("repo root").to_path_buf();
    let skills_dir = repo_root.join("claude").join("skills");
    if !skills_dir.exists() {
        eprintln!("skill_markdown_links_resolve: claude/skills/ not found, skipping");
        return;
    }

    let files = skill_markdown_files(&skills_dir);
    let report = check_markdown_links(&files, &repo_root);

    // A walk rooted at the wrong directory, or an extractor that never fires,
    // yields an empty broken list and a green test that gated nothing.
    assert!(
        report.checked > 0,
        "skill_markdown_links_resolve: scanned {} file(s) and found zero relative \
         links to check — the walk or the link extractor is broken, not the corpus",
        files.len()
    );

    if !report.broken.is_empty() {
        let mut msg = format!(
            "skill_markdown_links_resolve: {} of {} relative link(s) point at a \
             path that does not exist:\n",
            report.broken.len(),
            report.checked
        );
        for (file, target, resolved) in &report.broken {
            msg.push_str(&format!(
                "  {file}\n    link:     {target}\n    resolved: {resolved}\n"
            ));
        }
        panic!("{msg}");
    }
}

/// The link checker over a temp tree, so the live corpus cannot make it pass
/// by accident: a missing sibling is named, traversal resolves against the
/// linking file rather than the root, and anchors/URLs are not paths.
#[test]
fn skill_markdown_links_flags_a_missing_target() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let skills = root.join("claude").join("skills");
    let skill = skills.join("x");
    fs::create_dir_all(skill.join("references")).unwrap();

    fs::write(skill.join("references").join("present.md"), "# present\n").unwrap();
    fs::write(
        skill.join("SKILL.md"),
        "See [present](references/present.md) and [gone](references/gone.md).\n\
         Not paths: [anchor](#a-section), [url](https://example.com/nope.md).\n\
         A fragment on a path checks the path only: [p](references/present.md#verbs).\n",
    )
    .unwrap();
    fs::write(
        skill.join("references").join("nested.md"),
        "Traversal is relative to this file: [body](../SKILL.md), [up](../../../nope.md).\n",
    )
    .unwrap();

    let files = skill_markdown_files(&skills);
    assert_eq!(
        files.len(),
        3,
        "scan set must reach body + references: {files:?}"
    );

    let report = check_markdown_links(&files, root);
    assert_eq!(
        report.checked, 5,
        "anchors and URLs must not be counted as paths: {:?}",
        report.broken
    );

    let broken: Vec<&str> = report.broken.iter().map(|(_, t, _)| t.as_str()).collect();
    assert_eq!(
        broken,
        ["references/gone.md", "../../../nope.md"],
        "every broken link must be reported, not just the first: {:?}",
        report.broken
    );
    assert_eq!(
        report.broken[0].2, "claude/skills/x/references/gone.md",
        "the report must name the resolved path: {:?}",
        report.broken
    );
    assert_eq!(
        report.broken[1].2, "claude/nope.md",
        "`../` must resolve against the linking file's directory: {:?}",
        report.broken
    );
}

/// Whether `text` invokes `skill`, as opposed to merely naming or describing it.
///
/// An invocation is a `Skill("x"…)`, `Skill(x…)` or `Skill({skill: "x"…})` call,
/// or a backtick-quoted name followed by the noun "skill" and governed by an
/// invoke/load/run/call verb — directly ("invoke the `x` skill"), through a
/// coordinated mention ("invoke the `a` skill and the `x` skill"), or by a
/// trailing "(invoke it" — whose clause carries no negation cue. "A thin carrier
/// over the `x` skill" does not count. A mention inherits the verb only directly
/// after "and [the]": a comma list, "and then", an inflected verb ("Invoking") or
/// a prefixed one ("rerun") fails closed, so a carrier gives each skill its own verb.
fn invokes_skill(text: &str, skill: &str) -> bool {
    const NEGATIONS: &[&str] = &[
        "do not",
        "don't",
        "never",
        "no longer",
        "must not",
        "cannot",
        "can't",
        "rather than",
        "instead of",
    ];
    // How far back a negation cue may sit and still govern the phrase.
    const CLAUSE_WINDOW: usize = 160;

    let is_negated = |start: usize| {
        let window_start = text[..start]
            .char_indices()
            .rev()
            .take(CLAUSE_WINDOW)
            .last()
            .map_or(0, |(i, _)| i);
        let preceding = text[window_start..start].to_ascii_lowercase();
        let clause = match preceding.rfind(['.', '!', '?', '\n']) {
            Some(i) => &preceding[i + 1..],
            None => &preceding[..],
        };
        NEGATIONS.iter().any(|n| clause.contains(n))
    };

    for call in [
        format!("Skill(\"{skill}\""),
        format!("Skill({skill}"),
        format!("Skill({{skill: \"{skill}\""),
    ] {
        let mut cursor = 0usize;
        while let Some(rel) = text[cursor..].find(&call) {
            let start = cursor + rel;
            cursor = start + call.len();
            if text[cursor..]
                .chars()
                .next()
                .is_some_and(|c| c.is_ascii_alphanumeric() || c == '-')
            {
                continue;
            }
            if !is_negated(start) {
                return true;
            }
        }
    }

    let quoted = format!("`{skill}`");
    let mut cursor = 0usize;
    while let Some(rel) = text[cursor..].find(&quoted) {
        let start = cursor + rel;
        cursor = start + quoted.len();
        let Some(after_noun) = skill_noun_end(text, cursor) else {
            continue;
        };
        if !governed_by_invocation_verb(text, start) && !trailing_invoke_it(&text[after_noun..]) {
            continue;
        }
        if is_negated(start) {
            continue;
        }
        return true;
    }
    false
}

/// The byte offset just past the noun "skill" when it follows the closing
/// backtick at `after_quote`; markdown emphasis and a wrapped line break may
/// sit between. Accepts "skill", "skill's", "skill**"; rejects "skillset".
fn skill_noun_end(text: &str, after_quote: usize) -> Option<usize> {
    let rest = &text[after_quote..];
    let tail = rest.trim_start_matches(|c: char| c.is_whitespace() || c == '*' || c == '_');
    let head = tail.get(..5)?;
    if !head.eq_ignore_ascii_case("skill")
        || tail[5..]
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphanumeric())
    {
        return None;
    }
    Some(after_quote + (rest.len() - tail.len()) + 5)
}

/// Whether the backtick quote opening at `quote_start` is the object of an
/// invocation verb: "<verb> [the] `x`", or "… `y` skill[,] and [the] `x`"
/// where the `y` mention is itself so governed.
fn governed_by_invocation_verb(text: &str, quote_start: usize) -> bool {
    const VERBS: &[&str] = &["invoke", "load", "run", "call"];
    let trim = |s: &str| -> usize {
        s.trim_end_matches(|c: char| c.is_whitespace() || c == '*' || c == '_')
            .len()
    };
    let ends_with_word = |s: &str, word: &str| -> bool {
        let lower = s.to_ascii_lowercase();
        lower.ends_with(word)
            && !lower[..lower.len() - word.len()]
                .chars()
                .next_back()
                .is_some_and(|c| c.is_ascii_alphanumeric())
    };

    let mut end = trim(&text[..quote_start]);
    if ends_with_word(&text[..end], "the") {
        end = trim(&text[..end - 3]);
    }
    let before = &text[..end];
    if VERBS.iter().any(|v| ends_with_word(before, v)) {
        return true;
    }
    if !ends_with_word(before, "and") {
        return false;
    }
    let before_and = text[..end - 3].trim_end_matches(|c: char| c.is_whitespace() || c == ',');
    let before_noun = &before_and[..trim(before_and)];
    if !ends_with_word(before_noun, "skill") {
        return false;
    }
    let quoted_end = trim(&before_noun[..before_noun.len() - 5]);
    if !before_noun[..quoted_end].ends_with('`') {
        return false;
    }
    match before_noun[..quoted_end - 1].rfind('`') {
        Some(open) => governed_by_invocation_verb(text, open),
        None => false,
    }
}

/// Whether the text after the noun opens a parenthetical "(invoke it".
fn trailing_invoke_it(after_noun: &str) -> bool {
    let rest = after_noun.trim_start();
    rest.get(..10)
        .is_some_and(|h| h.eq_ignore_ascii_case("(invoke it"))
        && !rest[10..]
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphanumeric())
}

/// Progressive-disclosure invocation guard. A skeletonised carrier must
/// still INVOKE each `flow-contract-*` skill it delegates to — `command_lint`
/// only catches CLI-flag drift, so without this test a carrier could silently
/// drop an "Invoke the `flow-contract-X` skill" line and no check would fail. For
/// each migrated carrier we assert the file text carries an invocation phrase
/// (see `invokes_skill`) for every expected skill. Same repo-root resolution +
/// graceful-skip-on-absent-files pattern as `command_lint`.
#[test]
fn carrier_invokes_required_skills() {
    let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let repo_root = crate_dir.parent().expect("repo root").to_path_buf();
    let commands_dir = repo_root.join("claude").join("commands");
    if !commands_dir.exists() {
        eprintln!("carrier_invokes_required_skills: claude/commands/ not found, skipping");
        return;
    }

    // Expected carrier → required flow-contract skills mapping. A miss means
    // a skeletonised carrier dropped its delegation to a skill it must still
    // invoke. The test self-skips when `claude/commands/` is absent (a
    // packaged or partial checkout), so it guards this repo's own tree
    // rather than every checkout.
    let expected: &[(&str, &[&str])] = &[
        (
            "implement.md",
            &[
                "tomlctl",
                "flow-contract-flow-context",
                "flow-contract-execution-record-schema",
                "flow-contract-task-store",
                "backlog-capture",
            ],
        ),
        (
            "review.md",
            &[
                "tomlctl",
                "flow-contract-flow-context",
                "flow-contract-ledger-schema",
                "flow-contract-ledger-disposition-sweep",
                "flow-contract-vet-research",
                "backlog-capture",
                "flow-contract-user-inputs",
            ],
        ),
        (
            "plan-new.md",
            &[
                "tomlctl",
                "flow-contract-flow-context",
                "flow-contract-plansdirectory-prompt",
                "flow-contract-plan-output-format",
                "flow-contract-execution-record-schema",
                "flow-contract-task-store",
                "flow-contract-vet-research",
                "backlog-capture",
            ],
        ),
        (
            "review-plan.md",
            &[
                "tomlctl",
                "flow-contract-flow-context",
                "flow-contract-plansdirectory-prompt",
                "flow-contract-plan-output-format",
                "flow-contract-task-store",
                "flow-contract-vet-research",
                "flow-contract-user-inputs",
            ],
        ),
        (
            "tdd.md",
            &[
                "tomlctl",
                "flow-contract-flow-context",
                "flow-contract-execution-record-schema",
                "backlog-capture",
            ],
        ),
        (
            "optimise.md",
            &[
                "tomlctl",
                "flow-contract-flow-context",
                "flow-contract-ledger-schema",
                "flow-contract-ledger-disposition-sweep",
                "flow-contract-vet-research",
                "backlog-capture",
                "flow-contract-user-inputs",
            ],
        ),
        (
            "optimise-apply.md",
            &[
                "tomlctl",
                "flow-contract-flow-context",
                "flow-contract-ledger-schema",
                "flow-contract-apply-pipeline",
                "flow-contract-apply-dependency-sort",
                "flow-contract-apply-vet-implement-lite",
                "flow-contract-apply-rollback-protocol",
                "flow-contract-apply-constraints",
                "flow-contract-user-inputs",
            ],
        ),
        (
            "review-apply.md",
            &[
                "tomlctl",
                "flow-contract-flow-context",
                "flow-contract-ledger-schema",
                "flow-contract-apply-pipeline",
                "flow-contract-apply-dependency-sort",
                "flow-contract-apply-vet-implement-lite",
                "flow-contract-apply-rollback-protocol",
                "flow-contract-apply-constraints",
                "flow-contract-user-inputs",
            ],
        ),
        (
            "plan-update.md",
            &[
                "tomlctl",
                "flow-contract-flow-context",
                "flow-contract-plansdirectory-prompt",
                "flow-contract-execution-record-schema",
                "flow-contract-task-store",
                "flow-contract-plan-restructure",
                "flow-contract-reconciler",
                "flow-contract-vet-research",
                "backlog-capture",
            ],
        ),
        (
            "test-bootstrap.md",
            &[
                "flow-contract-showcase-bundle",
                "flow-contract-vet-research",
            ],
        ),
        (
            "backlog.md",
            &["tomlctl", "backlog-capture", "flow-contract-user-inputs"],
        ),
        (
            "review-v2.md",
            &[
                "tomlctl",
                "v2-dialogue",
                "flow-contract-flow-context",
                "review-v2-engine",
                "backlog-capture",
            ],
        ),
        (
            "optimise-v2.md",
            &[
                "tomlctl",
                "v2-dialogue",
                "flow-contract-flow-context",
                "review-v2-engine",
                "backlog-capture",
            ],
        ),
        (
            "review-plan-v2.md",
            &[
                "tomlctl",
                "v2-dialogue",
                "flow-contract-flow-context",
                "flow-contract-plansdirectory-prompt",
                "flow-contract-task-store",
                "flow-contract-plan-output-format",
                "review-v2-engine",
                "backlog-capture",
            ],
        ),
        (
            "plan-v2.md",
            &[
                "tomlctl",
                "v2-dialogue",
                "plan-v2-engine",
                "commit-conventions",
            ],
        ),
        (
            "implement-v2.md",
            &[
                "tomlctl",
                "v2-dialogue",
                "implement-v2-engine",
                "commit-conventions",
                "backlog-capture",
            ],
        ),
        (
            "apply-v2.md",
            &[
                "tomlctl",
                "v2-dialogue",
                "apply-v2-engine",
                "commit-conventions",
                "backlog-capture",
            ],
        ),
    ];

    let mut missing: Vec<String> = Vec::new();
    for (carrier, skills) in expected {
        let path = commands_dir.join(carrier);
        let text = match fs::read_to_string(&path) {
            Ok(t) => t,
            Err(_) => {
                // A carrier we expect but cannot read is itself a miss.
                missing.push(format!("{carrier}: file not readable"));
                continue;
            }
        };
        for skill in *skills {
            if !invokes_skill(&text, skill) {
                missing.push(format!("{carrier}: missing invocation of `{skill}`"));
            }
        }
    }

    // Asserting the invocation TEXT is only half the contract: a carrier can
    // faithfully name a skill that no longer exists, and nothing else catches
    // that — `command_lint` gates its scan on `skill.exists()`, so a deleted
    // skill silently drops out of linting rather than failing.
    let mut required: Vec<&str> = expected
        .iter()
        .flat_map(|(_, skills)| skills.iter().copied())
        .collect();
    required.sort_unstable();
    required.dedup();
    let skills_dir = repo_root.join("claude").join("skills");
    for skill in required {
        if !skills_dir.join(skill).join("SKILL.md").is_file() {
            missing.push(format!(
                "claude/skills/{skill}/SKILL.md: required by a carrier but absent"
            ));
        }
    }

    if !missing.is_empty() {
        let mut msg = String::from(
            "carrier_invokes_required_skills: skeletonised carrier(s) dropped a \
             required flow-contract skill invocation:\n",
        );
        for m in &missing {
            msg.push_str(&format!("  {m}\n"));
        }
        panic!("{msg}");
    }
}

/// The predicate behind `carrier_invokes_required_skills`. A bare-substring
/// check passes every one of the rejected fixtures below, which is what made
/// the guard satisfiable by prose.
#[test]
fn invokes_skill_requires_an_invocation_phrase() {
    let accepted = [
        "Invoke the `flow-contract-vet-research` skill to load the vet pass.",
        "5. **Vet pass** — invoke the `flow-contract-vet-research` skill for the run.",
        "run the `backlog-capture` skill's check-then-add gate before minting",
        "honour the contract — **invoke the `flow-contract-plan-restructure` skill** to load it",
        "The pipeline belongs to the engine. **Invoke the `review-v2-engine` skill** and run it.",
        "Invoke the\n`flow-contract-showcase-bundle` skill.",
        "load the `research-methods` skill first",
        "call the `plan-update` skill with literal arg `status`",
        "run the candidate survey from the `flow-contract-showcase-bundle` skill (invoke it now)",
    ];
    for text in accepted {
        assert!(
            invokes_skill(text, text.split('`').nth(1).unwrap()),
            "should count as an invocation: {text}"
        );
    }

    // The second of two coordinated objects inherits the verb.
    for text in [
        "Invoke the `tomlctl` skill and the `flow-contract-flow-context` skill as stage 0 says.",
        "invoke the `tomlctl` skill, and the `flow-contract-flow-context` skill",
    ] {
        assert!(
            invokes_skill(text, "flow-contract-flow-context"),
            "a coordinated object should count: {text}"
        );
    }
    assert!(
        invokes_skill(
            "invoke the `a-one` skill and the `b-two` skill and the `c-three` skill",
            "c-three"
        ),
        "the verb should carry down a chain of coordinated objects"
    );
    assert!(invokes_skill(
        "call `Skill(\"plan-update\", \"status\")` now",
        "plan-update"
    ));
    assert!(invokes_skill("call Skill(plan-update) now", "plan-update"));
    assert!(invokes_skill(
        "First, `Skill({skill: \"research-methods\"})`.",
        "research-methods"
    ));
    assert!(!invokes_skill(
        "Never call `Skill(\"plan-update\")` here.",
        "plan-update"
    ));
    assert!(
        !invokes_skill("`Skill(\"plan-update-extra\")`", "plan-update"),
        "a longer skill name must not satisfy the call form"
    );

    // Descriptive mentions only: the shape of a carrier whose Run-section
    // handoff was deleted.
    let descriptive_only = "\
# /implement-v2 — run an approved v2 plan

> Thin carrier. The `implement-v2-engine` skill owns every step from pre-flight.

This command is a thin carrier over the `implement-v2-engine` skill.
";
    assert!(
        !invokes_skill(descriptive_only, "implement-v2-engine"),
        "a carrier that only describes the skill must fail the guard"
    );

    // A carrier whose only mention is a warning against the skill.
    let negative_only = "\
# /demo

Do NOT invoke the `flow-contract-vet-research` skill here; this carrier is
single-step and dispatches no research agent.
";
    assert!(
        !invokes_skill(negative_only, "flow-contract-vet-research"),
        "a negative sentence must not satisfy the invocation guard"
    );

    let rejected = [
        // Bare name, no noun — a cross-reference, not a delegation.
        (
            "per the `flow-contract-ledger-schema` contract",
            "flow-contract-ledger-schema",
        ),
        // Unquoted prose mention.
        (
            "the flow-contract-vet-research skill is documented elsewhere",
            "flow-contract-vet-research",
        ),
        // A frontmatter/path occurrence with no phrase at all.
        ("claude/skills/backlog-capture/SKILL.md", "backlog-capture"),
        // Word-boundary: the noun must be "skill".
        (
            "the `flow-contract-flow-context` skillset overview",
            "flow-contract-flow-context",
        ),
        // Quoted and followed by the noun, but no invocation verb governs it.
        (
            "see the\n`flow-contract-showcase-bundle` skill.",
            "flow-contract-showcase-bundle",
        ),
        (
            "emits the file per the `flow-contract-showcase-bundle` skill's Part 2",
            "flow-contract-showcase-bundle",
        ),
        (
            "The `tomlctl` skill loaded at Step 0 carries the idioms.",
            "tomlctl",
        ),
        // A verb governs a different object; "and the" coordinates with a
        // mention no verb governs.
        (
            "run the gate from the `a-skill` skill and the `backlog-capture` skill",
            "backlog-capture",
        ),
        // "Invoke" earlier in the sentence, but not governing this mention.
        (
            "Invoke it once; the `backlog-capture` skill owns the gate.",
            "backlog-capture",
        ),
        // The trailing form needs the word "it", not a prefix of a longer one.
        (
            "use the `backlog-capture` skill (invoke its gate)",
            "backlog-capture",
        ),
        // The unquoted call form, suffixed or negated.
        ("Skill(plan-update-extra)", "plan-update"),
        ("Never call Skill(plan-update) here.", "plan-update"),
        // Negation reaches a coordinated mention and the trailing form.
        (
            "Do not invoke the `tomlctl` skill and the `flow-contract-flow-context` skill",
            "flow-contract-flow-context",
        ),
        (
            "Never use the `backlog-capture` skill (invoke it later)",
            "backlog-capture",
        ),
        // A mention inherits the verb only directly after "and [the]".
        (
            "invoke the `a-one` skill, the `b-two` skill and the `c-three` skill",
            "b-two",
        ),
        (
            "invoke the `a-one` skill and then the `b-two` skill",
            "b-two",
        ),
        // Only the bare verb governs, not an inflected or prefixed form.
        ("Invoking the `backlog-capture` skill", "backlog-capture"),
        ("rerun the `backlog-capture` skill", "backlog-capture"),
    ];
    for (text, skill) in rejected {
        assert!(
            !invokes_skill(text, skill),
            "should not count as an invocation: {text}"
        );
    }
}
