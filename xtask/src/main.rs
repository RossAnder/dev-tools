//! Workspace tasks for dev-tools, run as `cargo xtask <task>` from the repo root.
//!
//! `install [tomlctl] [glimpse]` builds each named binary and puts it in cargo's
//! bin directory without needing the running copies stopped first. Windows refuses
//! to overwrite a running executable but lets it be renamed, and a renamed one keeps
//! running from its new name. So the installed binary is renamed aside to
//! `<name>.old-<stamp>`, the new build is moved into place, and old copies no
//! process still holds are deleted. A long `tomlctl gate run-list` that runs this
//! install as one of its own commands finishes on the build it started with, and
//! every later call starts the new one.
//!
//! Each crate builds from its own directory, so its `.cargo/config.toml` rustflags
//! apply as they do for `cargo install --path <crate>`, into its own target
//! directory under `target/install/`, away from the shared `target/`. Cargo's install
//! metadata is not updated, so `cargo install --list` shows what cargo last wrote.
//!
//! `migrate <folder>` brings the flow-using repositories under a folder to the
//! layout tomlctl reads; see the `migrate` module.
//!
//! `migrate-transcripts <folder>` rewrites the absolute transcript paths those
//! repositories' `agents.toml` rows hold to the relative form; see the
//! `migrate_transcripts` module.

mod migrate;
mod migrate_transcripts;

use std::env;
use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::time::{SystemTime, UNIX_EPOCH};

const CRATES: [&str; 2] = ["tomlctl", "glimpse"];

const USAGE: &str = "usage: cargo xtask install [tomlctl] [glimpse]\n\
    builds each named binary (both when none is named) and installs it into cargo's bin \
    directory, moving a running copy aside instead of failing on it";

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.split_first() {
        Some((task, names)) if task == "install" => match install(names) {
            Ok(()) => ExitCode::SUCCESS,
            Err(message) => {
                eprintln!("xtask install: {message}");
                ExitCode::FAILURE
            }
        },
        Some((task, rest)) if task == "migrate" => match migrate::run(rest) {
            Ok(()) => ExitCode::SUCCESS,
            Err(message) => {
                eprintln!("xtask migrate: {message}");
                ExitCode::FAILURE
            }
        },
        Some((task, rest)) if task == "migrate-transcripts" => {
            match migrate_transcripts::run(rest) {
                Ok(()) => ExitCode::SUCCESS,
                Err(message) => {
                    eprintln!("xtask migrate-transcripts: {message}");
                    ExitCode::FAILURE
                }
            }
        }
        _ => {
            eprintln!(
                "{USAGE}\n{}\n{}",
                migrate::USAGE,
                migrate_transcripts::USAGE
            );
            ExitCode::from(2)
        }
    }
}

fn install(names: &[String]) -> Result<(), String> {
    let crates = pick(names)?;
    let root = workspace_root()?;
    let bin_dir = bin_dir()?;
    fs::create_dir_all(&bin_dir)
        .map_err(|e| format!("cannot create {}: {e}", bin_dir.display()))?;
    for name in crates {
        let built = build(&root, name)?;
        place(&built, &bin_dir, name)?;
    }
    Ok(())
}

/// The crates `names` picks, once each in the order named; every crate when
/// none is named.
fn pick(names: &[String]) -> Result<Vec<&'static str>, String> {
    if names.is_empty() {
        return Ok(CRATES.to_vec());
    }
    let mut picked = Vec::new();
    for name in names {
        let Some(known) = CRATES.iter().find(|known| **known == name.as_str()) else {
            return Err(format!(
                "unknown crate `{name}`; expected one of {CRATES:?}"
            ));
        };
        if !picked.contains(known) {
            picked.push(*known);
        }
    }
    Ok(picked)
}

/// The repository root: the parent of this crate's directory.
fn workspace_root() -> Result<PathBuf, String> {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .map(Path::to_path_buf)
        .ok_or_else(|| "xtask's manifest directory has no parent".to_string())
}

/// Cargo's bin directory, resolved as `cargo install` resolves it:
/// `CARGO_INSTALL_ROOT`, then `install.root` from the cargo config files above the
/// repository root and under the cargo home, then `CARGO_HOME`, then `.cargo` under
/// the home directory.
fn bin_dir() -> Result<PathBuf, String> {
    let nonempty = |key: &str| env::var_os(key).filter(|value| !value.is_empty());
    if let Some(install_root) = nonempty("CARGO_INSTALL_ROOT") {
        return Ok(PathBuf::from(install_root).join("bin"));
    }
    let home = if cfg!(windows) {
        nonempty("USERPROFILE")
    } else {
        nonempty("HOME")
    };
    let cargo_home = nonempty("CARGO_HOME")
        .map(PathBuf::from)
        .or_else(|| home.map(|home| PathBuf::from(home).join(".cargo")));
    let mut config_dirs: Vec<PathBuf> = workspace_root()?
        .ancestors()
        .map(|dir| dir.join(".cargo"))
        .collect();
    config_dirs.extend(cargo_home.clone());
    for dir in &config_dirs {
        for file in ["config.toml", "config"] {
            let Ok(text) = fs::read_to_string(dir.join(file)) else {
                continue;
            };
            if let Some(root) = install_root_setting(&text) {
                let base = dir.parent().unwrap_or(dir);
                return Ok(base.join(root).join("bin"));
            }
        }
    }
    cargo_home
        .map(|dir| dir.join("bin"))
        .ok_or_else(|| "cannot find cargo's bin directory: set CARGO_HOME".to_string())
}

/// The `root` string in a cargo config's `[install]` table, when it sets one.
fn install_root_setting(config: &str) -> Option<String> {
    let mut in_install = false;
    for line in config.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            in_install = line.trim_end() == "[install]";
            continue;
        }
        if !in_install {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        if key.trim() != "root" {
            continue;
        }
        let value = value.split('#').next().unwrap_or("").trim();
        let unquoted = value
            .strip_prefix('"')
            .and_then(|v| v.strip_suffix('"'))
            .or_else(|| value.strip_prefix('\'').and_then(|v| v.strip_suffix('\'')));
        if let Some(root) = unquoted.filter(|root| !root.is_empty()) {
            return Some(root.to_string());
        }
    }
    None
}

/// Builds one crate's release binary and returns its path.
fn build(root: &Path, name: &str) -> Result<PathBuf, String> {
    let cargo = env::var_os("CARGO").unwrap_or_else(|| OsString::from("cargo"));
    let target_dir = root.join("target").join("install").join(name);
    println!("xtask install: building {name}");
    let status = Command::new(&cargo)
        .current_dir(root.join(name))
        .args([
            "build",
            "--release",
            "--locked",
            "--package",
            name,
            "--target-dir",
        ])
        .arg(&target_dir)
        .status()
        .map_err(|e| format!("cannot run cargo for {name}: {e}"))?;
    if !status.success() {
        return Err(format!(
            "building {name} failed ({status}); nothing was installed for it"
        ));
    }
    let built = target_dir
        .join("release")
        .join(format!("{name}{}", env::consts::EXE_SUFFIX));
    if built.is_file() {
        Ok(built)
    } else {
        Err(format!(
            "cargo reported success but {} is missing",
            built.display()
        ))
    }
}

/// Moves the installed binary aside, puts the new build in its place, and removes
/// the old copies nothing holds any more.
fn place(built: &Path, bin_dir: &Path, name: &str) -> Result<(), String> {
    let suffix = env::consts::EXE_SUFFIX;
    let stamp = stamp();
    let dest = bin_dir.join(format!("{name}{suffix}"));
    let staged = bin_dir.join(format!(".{name}.new-{stamp}{suffix}"));
    if let Err(e) = fs::copy(built, &staged) {
        let _ = fs::remove_file(&staged);
        return Err(format!(
            "cannot copy {name} into {}: {e}",
            bin_dir.display()
        ));
    }

    let aside = bin_dir.join(format!("{name}.old-{stamp}{suffix}"));
    let moved_aside = match fs::rename(&dest, &aside) {
        Ok(()) => true,
        Err(e) if e.kind() == io::ErrorKind::NotFound => false,
        Err(e) => {
            let _ = fs::remove_file(&staged);
            return Err(format!("cannot move the installed {name} aside: {e}"));
        }
    };
    if let Err(e) = fs::rename(&staged, &dest) {
        let outcome = if !moved_aside {
            "nothing was installed".to_string()
        } else if fs::rename(&aside, &dest).is_ok() {
            "the old one is back".to_string()
        } else {
            format!("the old copy is left at {}", aside.display())
        };
        let _ = fs::remove_file(&staged);
        return Err(format!(
            "cannot move the new {name} into place: {e}; {outcome}"
        ));
    }
    println!(
        "xtask install: installed {} ({})",
        dest.display(),
        version(&dest)
    );

    let in_use = remove_old_copies(bin_dir, name, suffix);
    if in_use > 0 {
        let copies = if in_use == 1 {
            format!("an older {name} is")
        } else {
            format!("{in_use} older copies of {name} are")
        };
        println!(
            "xtask install: {copies} still running and finish on the old build; a later install \
             removes the old files. Restart a long-lived {name} to pick up this one."
        );
    }
    Ok(())
}

/// A name part that differs between two installs, even two in the same second.
fn stamp() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs());
    format!("{secs}-{}", std::process::id())
}

/// The first line `<binary> --version` prints, or a note that it printed none.
fn version(binary: &Path) -> String {
    Command::new(binary)
        .arg("--version")
        .output()
        .ok()
        .filter(|output| output.status.success())
        .and_then(|output| {
            String::from_utf8_lossy(&output.stdout)
                .lines()
                .next()
                .map(|line| line.trim().to_string())
        })
        .filter(|line| !line.is_empty())
        .unwrap_or_else(|| "no --version output".to_string())
}

/// Deletes every `<name>.old-*` copy it can and returns how many are still held
/// by a running process.
fn remove_old_copies(bin_dir: &Path, name: &str, suffix: &str) -> usize {
    let prefix = format!("{name}.old-");
    let Ok(entries) = fs::read_dir(bin_dir) else {
        return 0;
    };
    let mut in_use = 0;
    for entry in entries.flatten() {
        let file_name = entry.file_name();
        let Some(file_name) = file_name.to_str() else {
            continue;
        };
        if file_name.starts_with(&prefix)
            && file_name.ends_with(suffix)
            && fs::remove_file(entry.path()).is_err()
        {
            in_use += 1;
        }
    }
    in_use
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(list: &[&str]) -> Vec<String> {
        list.iter().map(|name| (*name).to_string()).collect()
    }

    #[test]
    fn no_name_picks_every_crate() {
        assert_eq!(pick(&[]).unwrap(), CRATES);
    }

    #[test]
    fn named_crates_are_picked_once_in_the_order_named() {
        assert_eq!(
            pick(&names(&["glimpse", "tomlctl", "glimpse"])).unwrap(),
            ["glimpse", "tomlctl"]
        );
    }

    #[test]
    fn an_unknown_crate_is_refused() {
        let err = pick(&names(&["tomlctl", "lumina"])).unwrap_err();
        assert!(err.contains("unknown crate `lumina`"), "{err}");
    }

    #[test]
    fn old_copies_of_the_named_binary_alone_are_removed() {
        let dir = env::temp_dir().join(format!("xtask-old-copies-{}", stamp()));
        fs::create_dir_all(&dir).unwrap();
        let suffix = env::consts::EXE_SUFFIX;
        let file = |name: String| {
            fs::write(dir.join(&name), b"x").unwrap();
            dir.join(name)
        };
        let old = file(format!("tomlctl.old-1-2{suffix}"));
        let current = file(format!("tomlctl{suffix}"));
        let other = file(format!("glimpse.old-1-2{suffix}"));
        assert_eq!(remove_old_copies(&dir, "tomlctl", suffix), 0);
        assert!(!old.exists());
        assert!(current.exists());
        assert!(other.exists());
        fs::remove_dir_all(&dir).unwrap();
    }

    fn place_fixture(label: &str) -> (PathBuf, PathBuf) {
        let dir = env::temp_dir().join(format!("xtask-place-{label}-{}", stamp()));
        fs::create_dir_all(&dir).unwrap();
        let built = dir.join("built.bin");
        fs::write(&built, b"new").unwrap();
        let bin = dir.join("bin");
        fs::create_dir_all(&bin).unwrap();
        (built, bin)
    }

    fn leftovers(bin: &Path) -> Vec<String> {
        fs::read_dir(bin)
            .unwrap()
            .flatten()
            .filter_map(|entry| entry.file_name().into_string().ok())
            .filter(|name| name.contains(".new-") || name.contains(".old-"))
            .collect()
    }

    #[test]
    fn place_replaces_an_existing_binary() {
        let (built, bin) = place_fixture("replace");
        let dest = bin.join(format!("tomlctl{}", env::consts::EXE_SUFFIX));
        fs::write(&dest, b"old").unwrap();
        place(&built, &bin, "tomlctl").unwrap();
        assert_eq!(fs::read(&dest).unwrap(), b"new");
        assert!(leftovers(&bin).is_empty(), "{:?}", leftovers(&bin));
        fs::remove_dir_all(built.parent().unwrap()).unwrap();
    }

    #[test]
    fn place_installs_when_nothing_is_installed() {
        let (built, bin) = place_fixture("fresh");
        let dest = bin.join(format!("tomlctl{}", env::consts::EXE_SUFFIX));
        place(&built, &bin, "tomlctl").unwrap();
        assert_eq!(fs::read(&dest).unwrap(), b"new");
        fs::remove_dir_all(built.parent().unwrap()).unwrap();
    }

    #[test]
    fn install_root_is_read_from_the_install_table_only() {
        let config = "[build]\nroot = \"no\"\n[install]\nroot = \"D:/tools\" # c\n";
        assert_eq!(install_root_setting(config).as_deref(), Some("D:/tools"));
        assert_eq!(install_root_setting("[build]\nroot = \"x\"\n"), None);
    }
}
