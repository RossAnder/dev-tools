//! Shared-block parity tests for the dispatch layer.

use crate::blocks::{self, blocks_verify, scan_block_names_warn};
use std::fs;
use std::path::{Path, PathBuf};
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
