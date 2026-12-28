//! Black-box tests for `tomlctl agents audit`: transcripts are written as
//! fixture JSON lines into a tempdir, which the verb reads as a launch's
//! transcript directory.

use crate::common;

use std::fs;
use std::path::Path;

use common::{cli, stdout_json};
use serde_json::{Value, json};

/// One transcript line holding a Bash `tool_use` call, nested the way an agent
/// transcript records it.
fn bash_line(command: &str) -> String {
    bash_call("assistant", "t1", command)
}

/// [`bash_line`] with the line's `type` and the call's `id` given.
fn bash_call(kind: &str, id: &str, command: &str) -> String {
    json!({
        "type": kind,
        "message": {
            "role": "assistant",
            "content": [
                {"type": "text", "text": "running"},
                {"type": "tool_use", "id": id, "name": "Bash",
                 "input": {"command": command, "description": "d"}}
            ]
        }
    })
    .to_string()
}

/// The commands of `audit`'s rows, in order.
fn commands(rows: &Value) -> Vec<String> {
    rows.as_array()
        .unwrap()
        .iter()
        .map(|row| row["command"].as_str().unwrap().to_owned())
        .collect()
}

fn write_transcript(dir: &Path, name: &str, lines: &[String]) {
    fs::write(dir.join(name), lines.join("\n") + "\n").unwrap();
}

fn audit(dir: &Path, patterns: &[&str]) -> Value {
    let mut cmd = cli(dir);
    cmd.args(["agents", "audit", "--transcripts"]).arg(dir);
    for pattern in patterns {
        cmd.args(["--pattern", pattern]);
    }
    let assert = cmd.assert().success();
    stdout_json(&assert)
}

#[test]
fn audit_reports_gate_owned_commands() {
    let tmp = tempfile::tempdir().unwrap();
    let read_line = json!({
        "type": "assistant",
        "message": {"content": [{"type": "tool_use", "name": "Read",
                                 "input": {"file_path": "cargo test"}}]}
    })
    .to_string();
    write_transcript(
        tmp.path(),
        "agent-a1.jsonl",
        &[
            "not json at all".to_owned(),
            bash_line("cargo test --manifest-path tomlctl/Cargo.toml"),
            read_line,
        ],
    );
    write_transcript(
        tmp.path(),
        "agent-b2.jsonl",
        &[bash_line(
            "cargo nextest run --manifest-path tomlctl/Cargo.toml",
        )],
    );
    // Neither a non-agent file nor a nested directory is read.
    write_transcript(tmp.path(), "session.jsonl", &[bash_line("cargo build")]);
    fs::create_dir(tmp.path().join("nested")).unwrap();
    write_transcript(
        &tmp.path().join("nested"),
        "agent-c3.jsonl",
        &[bash_line("cargo build")],
    );

    assert_eq!(
        audit(tmp.path(), &[]),
        json!([
            {"agent": "agent-a1", "command": "cargo test --manifest-path tomlctl/Cargo.toml"},
            {"agent": "agent-b2", "command": "cargo nextest run --manifest-path tomlctl/Cargo.toml"},
        ])
    );
}

#[test]
fn audit_reports_a_bun_suite_and_cuts_long_commands() {
    let tmp = tempfile::tempdir().unwrap();
    // A word after `bun test` would narrow the run, so the long tail follows
    // an operator.
    let long = format!("bun test && echo {}", "x".repeat(300));
    write_transcript(
        tmp.path(),
        "agent-a1.jsonl",
        &[
            bash_line("grep -rn 'fn main' ."),
            bash_line("bun test"),
            bash_line(&long),
        ],
    );

    let rows = audit(tmp.path(), &[]);
    let rows = rows.as_array().unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0]["command"], "bun test");
    let cut = rows[1]["command"].as_str().unwrap();
    assert!(cut.ends_with("..."), "cut row carries the end marker");
    assert_eq!(
        cut.chars().count(),
        200 + 3,
        "COMMAND_CAP chars plus marker"
    );
}

#[test]
fn audit_reports_a_command_holding_a_gate_command() {
    let tmp = tempfile::tempdir().unwrap();
    write_transcript(
        tmp.path(),
        "agent-a1.jsonl",
        &[
            bash_line("cd web &&  make   check 2>&1 | tail"),
            bash_line("make lint"),
        ],
    );

    let mut cmd = cli(tmp.path());
    cmd.args(["agents", "audit", "--transcripts"])
        .arg(tmp.path())
        .args(["--gate", "make check", "--gate", "  "]);
    assert_eq!(
        stdout_json(&cmd.assert().success()),
        json!([{"agent": "agent-a1", "command": "cd web &&  make   check 2>&1 | tail"}])
    );
}

#[test]
fn audit_reports_a_kill_by_name_and_passes_a_kill_by_pid() {
    let tmp = tempfile::tempdir().unwrap();
    write_transcript(
        tmp.path(),
        "agent-a1.jsonl",
        &[
            bash_line("taskkill /T /PID 123"),
            bash_line("taskkill //F //IM workerd.exe"),
        ],
    );

    assert_eq!(
        audit(tmp.path(), &[]),
        json!([{"agent": "agent-a1", "command": "taskkill //F //IM workerd.exe"}])
    );
}

#[test]
fn audit_is_quiet_on_narrow_checks() {
    let tmp = tempfile::tempdir().unwrap();
    write_transcript(
        tmp.path(),
        "agent-a1.jsonl",
        &[
            bash_line("cargo clippy --manifest-path tomlctl/Cargo.toml"),
            bash_line("rg -n 'enum AgentsOp' tomlctl/src"),
        ],
    );

    assert_eq!(audit(tmp.path(), &[]), json!([]));
}

#[test]
fn audit_takes_custom_patterns() {
    let tmp = tempfile::tempdir().unwrap();
    write_transcript(
        tmp.path(),
        "agent-a1.jsonl",
        &[
            bash_line("cargo clippy --manifest-path tomlctl/Cargo.toml"),
            bash_line("cargo test"),
        ],
    );

    assert_eq!(
        audit(tmp.path(), &[r"cargo\s+clippy"]),
        json!([{"agent": "agent-a1", "command": "cargo clippy --manifest-path tomlctl/Cargo.toml"}])
    );
}

#[test]
fn a_file_heredoc_body_is_left_out_unless_a_pattern_is_given() {
    let tmp = tempfile::tempdir().unwrap();
    let file_only = "cat > n.md <<'EOF'\nrun cargo build first\nEOF\nwc -l n.md";
    let file_then_build = "cat > n.md <<'EOF'\ncargo test\nEOF\ncargo build";
    let shell = "bash <<'EOF'\ncargo build\nEOF";
    let behind_sudo = "if true; then sudo -u ci bash <<'EOF'\ncargo build\nEOF\nfi";
    write_transcript(
        tmp.path(),
        "agent-a1.jsonl",
        &[
            bash_call("assistant", "t1", file_only),
            bash_call("assistant", "t2", file_then_build),
            bash_call("assistant", "t3", shell),
            bash_call("assistant", "t4", behind_sudo),
        ],
    );

    assert_eq!(
        commands(&audit(tmp.path(), &[])),
        ["cat > n.md <<'EOF'\ncargo build", shell, behind_sudo]
    );
    assert_eq!(
        commands(&audit(tmp.path(), &[r"cargo\s+build"])),
        [file_only, file_then_build, shell, behind_sudo]
    );
}

#[test]
fn narrow_runs_on_every_stack_are_allowed_and_whole_runs_are_flagged() {
    let tmp = tempfile::tempdir().unwrap();
    let narrowed = [
        "cd web && npx vitest run src/cart.test.ts 2>&1 | tail -20",
        "pnpm exec vitest run -t 'adds an item'",
        "python -m pytest tests/test_cart.py::test_adds -q",
        "uv run pytest -k 'cart and not slow'",
        "dotnet test --filter FullyQualifiedName~Cart.Tests",
        "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^a::/)'",
        "cargo test --manifest-path tomlctl/Cargo.toml --lib -- plan::target",
        "tomlctl plan task-check --slug s --task 3",
    ];
    let whole = [
        "npx vitest run",
        "pnpm exec vitest run --shard 1/2",
        "python -m pytest tests",
        "uv run pytest -k 'not slow'",
        "uv run pytest -k 'a or not b'",
        "dotnet test",
        "dotnet test --filter-not-class Cart.Slow",
        "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-fail-fast",
        "cargo test --manifest-path tomlctl/Cargo.toml --lib",
    ];
    let lines: Vec<String> = narrowed
        .iter()
        .chain(&whole)
        .enumerate()
        .map(|(i, command)| bash_call("assistant", &format!("t{i}"), command))
        .collect();
    write_transcript(tmp.path(), "agent-a1.jsonl", &lines);

    assert_eq!(commands(&audit(tmp.path(), &[])), whole);
}

#[test]
fn time_prefix_narrow_runs_and_single_project_builds_pass_and_whole_builds_are_flagged() {
    let tmp = tempfile::tempdir().unwrap();
    let allowed = [
        "time bunx vitest --run src/cart.test.ts",
        "timeout 300 bunx vitest --run src/cart.test.ts",
        "CI=1 time nice -n 5 pytest tests/test_cart.py",
        "dotnet build src/Cart/Cart.csproj -c Release",
        "time dotnet build src/Feeds/Feeds.fsproj 2>&1 | tail -5",
    ];
    let flagged = [
        "time bunx vitest --run",
        "dotnet build",
        "dotnet build Cart.sln",
        "timeout 600 dotnet build Cart.slnx",
    ];
    let lines: Vec<String> = allowed
        .iter()
        .chain(&flagged)
        .enumerate()
        .map(|(i, command)| bash_call("assistant", &format!("t{i}"), command))
        .collect();
    write_transcript(tmp.path(), "agent-a1.jsonl", &lines);

    assert_eq!(commands(&audit(tmp.path(), &[])), flagged);
}

#[test]
fn git_index_breach_commands_are_reported() {
    let tmp = tempfile::tempdir().unwrap();
    let lines = [
        bash_call("assistant", "t1", "git status --porcelain -- src"),
        bash_call("assistant", "t2", "git rm src/old.ts"),
        bash_call("assistant", "t3", "git diff -- src/a.ts"),
        bash_call("assistant", "t4", "git add src/a.ts && git mv a.ts b.ts"),
        bash_call("assistant", "t5", "git restore --staged src/a.ts"),
    ];
    write_transcript(tmp.path(), "agent-a1.jsonl", &lines);

    assert_eq!(
        commands(&audit(tmp.path(), &[])),
        [
            "git rm src/old.ts",
            "git add src/a.ts && git mv a.ts b.ts",
            "git restore --staged src/a.ts",
        ]
    );
}

#[test]
fn a_cheap_tier_gate_command_is_a_worker_check() {
    let tmp = tempfile::tempdir().unwrap();
    let lines = [
        bash_call("assistant", "t1", "bun run check 2>&1 | tail -20"),
        bash_call("assistant", "t2", "bun run e2e"),
    ];
    write_transcript(tmp.path(), "agent-a1.jsonl", &lines);
    let gate_audit = || {
        let mut cmd = cli(tmp.path());
        cmd.args(["agents", "audit", "--transcripts"])
            .arg(tmp.path())
            .args(["--gate", "bun run check", "--gate", "bun run e2e"]);
        commands(&stdout_json(&cmd.assert().success()))
    };
    assert_eq!(
        gate_audit(),
        ["bun run check 2>&1 | tail -20", "bun run e2e"],
        "with no gates config neither gate is tiered"
    );

    fs::create_dir_all(tmp.path().join(".claude")).unwrap();
    fs::write(
        tmp.path().join(".claude/gates.toml"),
        "[[gate]]\nmatch = '^bun run check'\ntier = \"cheap\"\n\n\
         [[gate]]\nmatch = '^bun run e2e'\ntier = \"suite\"\n",
    )
    .unwrap();
    assert_eq!(gate_audit(), ["bun run e2e"]);
}

#[test]
fn a_gates_config_that_cannot_be_read_is_refused_by_name() {
    let tmp = tempfile::tempdir().unwrap();
    write_transcript(tmp.path(), "agent-a1.jsonl", &[bash_line("cargo build")]);
    fs::create_dir_all(tmp.path().join(".claude")).unwrap();
    fs::write(tmp.path().join(".claude/gates.toml"), b"\xff\xfeg\0").unwrap();
    let assert = cli(tmp.path())
        .args(["agents", "audit", "--transcripts"])
        .arg(tmp.path())
        .assert()
        .failure();
    let stderr = String::from_utf8_lossy(&assert.get_output().stderr).to_string();
    assert!(stderr.contains(".claude/gates.toml: "), "{stderr}");
}

#[test]
fn narrow_a_command_copied_into_later_transcript_lines_is_reported_once() {
    let tmp = tempfile::tempdir().unwrap();
    write_transcript(
        tmp.path(),
        "agent-a1.jsonl",
        &[
            bash_call("assistant", "t1", "cargo build"),
            bash_call("api-request-blob", "t1", "cargo build"),
            bash_call("assistant", "t2", "npx vitest run"),
            bash_call("api-request-blob", "t1", "cargo build"),
            bash_call("api-request-blob", "t2", "npx vitest run"),
            bash_call("assistant", "t3", "cargo build"),
        ],
    );

    assert_eq!(
        commands(&audit(tmp.path(), &[])),
        ["cargo build", "npx vitest run", "cargo build"],
        "each call once; a second call of the same command is its own row"
    );
}

#[test]
fn narrow_run_of_a_wrapped_command_a_gate_entry_declares_is_allowed() {
    let tmp = tempfile::tempdir().unwrap();
    let lines = [
        bash_call("assistant", "t1", "npm test -- src/cart.test.ts"),
        bash_call("assistant", "t2", "npm test"),
        bash_call("assistant", "t3", "npm test -- --reporter verbose"),
    ];
    write_transcript(tmp.path(), "agent-a1.jsonl", &lines);
    let every = [
        "npm test -- src/cart.test.ts",
        "npm test",
        "npm test -- --reporter verbose",
    ];
    assert_eq!(
        commands(&audit(tmp.path(), &[])),
        every,
        "with no gates config the wrapped command is unknown"
    );

    fs::create_dir_all(tmp.path().join(".claude")).unwrap();
    fs::write(
        tmp.path().join(".claude/gates.toml"),
        "[[gate]]\nmatch = '^npm test'\nrunner = \"vitest\"\n",
    )
    .unwrap();
    assert_eq!(
        commands(&audit(tmp.path(), &[])),
        ["npm test", "npm test -- --reporter verbose"]
    );
}
