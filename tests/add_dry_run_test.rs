//! Integration tests for `--dry-run` on `agents add`, `tools add` and
//! `tests add`: a dry run sends no request and writes no file.

use std::path::Path;
use std::process::Output;

use serde_json::json;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const KEY: &str = "sk_0123456789abcdef0123456789abcdef01234567";

fn cli(dir: &Path, server: &str, args: &[&str]) -> Output {
    let mut cmd = std::process::Command::new(env!("CARGO_BIN_EXE_elevenlabs"));
    cmd.args(["--base-url", server])
        .args(args)
        .current_dir(dir)
        .env("HOME", dir)
        .env("TMPDIR", dir)
        .env_remove("XDG_CONFIG_HOME")
        .env_remove("APPDATA")
        .env("NO_COLOR", "1")
        .env("FERN_CLI_CREDENTIAL_STORE", "file")
        .env("ELEVENLABS_API_KEY", KEY)
        .env("ELEVENLABS_TELEMETRY", "0");
    for var in ["ELEVENLABS_BASE_URL", "ELEVENLABS_VIA", "ELEVENLABS_OUTPUT"] {
        cmd.env_remove(var);
    }
    cmd.output().expect("failed to spawn the elevenlabs binary")
}

fn ok(out: Output, what: &str) -> String {
    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
    assert!(
        out.status.success(),
        "{what} failed: {stdout}\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
    stdout
}

fn read(dir: &Path, file: &str) -> String {
    std::fs::read_to_string(dir.join(file)).unwrap()
}

fn is_empty_dir(dir: &Path) -> bool {
    std::fs::read_dir(dir).unwrap().next().is_none()
}

/// Run `args` with and without `--dry-run` against a project whose `file`
/// holds `contents`: both must fail the same way, before any request.
async fn dry_run_fails_like_a_real_run(file: &str, contents: &str, args: &[&str]) {
    let server = MockServer::start().await;
    let dir = tempfile::tempdir().unwrap();
    let dir = dir.path();
    std::fs::write(dir.join(file), contents).unwrap();

    let real = cli(dir, &server.uri(), args);
    let dry = cli(dir, &server.uri(), &[args, &["--dry-run"]].concat());

    let stderr = String::from_utf8_lossy(&dry.stderr).to_string();
    let stdout = String::from_utf8_lossy(&dry.stdout).to_string();
    assert!(!dry.status.success(), "dry run succeeded: {stdout}");
    assert!(
        format!("{stdout}{stderr}").contains("Invalid JSON in configuration file"),
        "{stdout}\n{stderr}"
    );
    assert_eq!(dry.status.code(), real.status.code());
    assert_eq!(dry.stdout, real.stdout);
    assert_eq!(dry.stderr, real.stderr);
    assert!(server.received_requests().await.unwrap().is_empty());
    assert_eq!(read(dir, file), contents);
}

#[tokio::test]
async fn agents_add_dry_run_sends_nothing_and_writes_nothing() {
    let server = MockServer::start().await;
    let dir = tempfile::tempdir().unwrap();
    let dir = dir.path();
    ok(cli(dir, &server.uri(), &["agents", "init"]), "init");
    let registry = read(dir, "agents.json");

    let stdout = ok(
        cli(
            dir,
            &server.uri(),
            &[
                "agents",
                "add",
                "Dry Run Test",
                "--template",
                "customer-service",
                "--dry-run",
            ],
        ),
        "agents add --dry-run",
    );

    assert!(
        stdout.contains("[DRY RUN] Would create agent: Dry Run Test"),
        "{stdout}"
    );
    assert!(server.received_requests().await.unwrap().is_empty());
    assert_eq!(read(dir, "agents.json"), registry);
    assert!(is_empty_dir(&dir.join("agent_configs")));
}

#[tokio::test]
async fn tools_add_dry_run_sends_nothing_and_writes_nothing() {
    let server = MockServer::start().await;
    let dir = tempfile::tempdir().unwrap();
    let dir = dir.path();

    let stdout = ok(
        cli(
            dir,
            &server.uri(),
            &["tools", "add", "lookup_order", "--dry-run"],
        ),
        "tools add --dry-run",
    );

    assert!(
        stdout.contains("[DRY RUN] Would create webhook tool: lookup_order"),
        "{stdout}"
    );
    assert!(server.received_requests().await.unwrap().is_empty());
    assert!(!dir.join("tools.json").exists());
    assert!(!dir.join("tool_configs").exists());
}

#[tokio::test]
async fn tests_add_dry_run_sends_nothing_and_writes_nothing() {
    let server = MockServer::start().await;
    let dir = tempfile::tempdir().unwrap();
    let dir = dir.path();

    let stdout = ok(
        cli(
            dir,
            &server.uri(),
            &["tests", "add", "greeting", "--dry-run"],
        ),
        "tests add --dry-run",
    );

    assert!(
        stdout.contains("[DRY RUN] Would create test: greeting"),
        "{stdout}"
    );
    assert!(server.received_requests().await.unwrap().is_empty());
    assert!(!dir.join("tests.json").exists());
    assert!(!dir.join("test_configs").exists());
}

#[tokio::test]
async fn tools_add_dry_run_rejects_a_malformed_tools_json() {
    dry_run_fails_like_a_real_run(
        "tools.json",
        "{ not json",
        &["tools", "add", "lookup_order"],
    )
    .await;
}

#[tokio::test]
async fn tests_add_dry_run_rejects_a_malformed_tests_json() {
    dry_run_fails_like_a_real_run(
        "tests.json",
        r#"{"tests": "nope"}"#,
        &["tests", "add", "greeting"],
    )
    .await;
}

/// Control: without `--dry-run` the same command does reach the API, so the
/// empty request logs above are not an artifact of the harness.
#[tokio::test]
async fn agents_add_without_dry_run_creates_the_agent() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/v1/convai/agents/create"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"agent_id": "agent_1"})))
        .expect(1)
        .mount(&server)
        .await;
    let dir = tempfile::tempdir().unwrap();
    let dir = dir.path();
    ok(cli(dir, &server.uri(), &["agents", "init"]), "init");

    ok(
        cli(dir, &server.uri(), &["agents", "add", "Real Agent"]),
        "agents add",
    );

    assert!(read(dir, "agents.json").contains("agent_1"));
}
