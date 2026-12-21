//! Integration tests for the `agents push` check that refuses to overwrite a
//! version made outside the CLI (on the dashboard, for instance).
//!
//! The check has two ways to let a push through: the live version is the one
//! this checkout last synced (`.elevenlabs/state.json`), or its description
//! carries the tag the CLI adds to every version it pushes. Anything else is
//! refused unless `--force` is given.

use std::path::Path;
use std::process::Output;

use serde_json::{json, Value};
use wiremock::matchers::{method, path, query_param, query_param_is_missing};
use wiremock::{Mock, MockServer, Request, ResponseTemplate};

const KEY: &str = "sk_0123456789abcdef0123456789abcdef01234567";
const AGENT: &str = "/v1/convai/agents/agent_1";

fn cli_env(dir: &Path, server: &str, args: &[&str], env: &[(&str, &str)]) -> Output {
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
    // GITHUB_SHA changes the tag, and CI sets it.
    for var in [
        "ELEVENLABS_BASE_URL",
        "ELEVENLABS_VIA",
        "ELEVENLABS_OUTPUT",
        "GITHUB_SHA",
    ] {
        cmd.env_remove(var);
    }
    cmd.envs(env.iter().copied());
    cmd.output().expect("failed to spawn the elevenlabs binary")
}

fn cli(dir: &Path, server: &str, args: &[&str]) -> Output {
    cli_env(dir, server, args, &[])
}

fn stdout(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).to_string()
}

fn write(dir: &Path, file: &str, value: &Value) {
    let p = dir.join(file);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, value.to_string()).unwrap();
}

fn read(dir: &Path, file: &str) -> Value {
    serde_json::from_str(&std::fs::read_to_string(dir.join(file)).unwrap()).unwrap()
}

fn agent_config(name: &str) -> Value {
    json!({
        "name": name,
        "conversation_config": {"agent": {"first_message": "Hello"}}
    })
}

/// One agent, `agent_1`, with its config. `state` is what this checkout last
/// synced, if anything.
fn project(dir: &Path, state: Option<Value>) {
    write(
        dir,
        "agents.json",
        &json!({"agents": [{"config": "agent_configs/support.json", "id": "agent_1"}]}),
    );
    write(dir, "agent_configs/support.json", &agent_config("Support"));
    if let Some(state) = state {
        write(dir, ".elevenlabs/state.json", &json!({"versions": state}));
    }
}

/// The live agent on its main branch is at `version_id`.
async fn live_main(server: &MockServer, version_id: &str) {
    Mock::given(method("GET"))
        .and(path(AGENT))
        .and(query_param_is_missing("branch_id"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "agent_id": "agent_1",
            "version_id": version_id,
            "conversation_config": {"agent": {"first_message": "Hello"}}
        })))
        .mount(server)
        .await;
}

/// The live agent on `branch_id` is at `version_id`.
async fn live_branch(server: &MockServer, branch_id: &str, version_id: &str) {
    Mock::given(method("GET"))
        .and(path(AGENT))
        .and(query_param("branch_id", branch_id))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "agent_id": "agent_1",
            "version_id": version_id,
            "branch_id": branch_id,
            "conversation_config": {"agent": {"first_message": "Hello"}}
        })))
        .mount(server)
        .await;
}

async fn version(server: &MockServer, version_id: &str, description: &str) {
    Mock::given(method("GET"))
        .and(path(format!("{AGENT}/versions/{version_id}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "id": version_id,
            "agent_id": "agent_1",
            "version_description": description,
            "time_committed_secs": 1_735_689_600
        })))
        .mount(server)
        .await;
}

/// Every push succeeds and makes `version_id`.
async fn accept_pushes(server: &MockServer, version_id: &str) {
    Mock::given(method("PATCH"))
        .and(path(AGENT))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "agent_id": "agent_1",
            "version_id": version_id,
            "branch_id": "agtbrch_main"
        })))
        .mount(server)
        .await;
}

async fn pushes(server: &MockServer) -> Vec<Request> {
    server
        .received_requests()
        .await
        .unwrap()
        .into_iter()
        .filter(|r| r.method.as_str() == "PATCH")
        .collect()
}

fn description(push: &Request) -> String {
    let body: Value = serde_json::from_slice(&push.body).unwrap();
    body["version_description"].as_str().unwrap().to_string()
}

#[tokio::test]
async fn pushes_when_the_live_version_is_the_one_last_synced() {
    let server = MockServer::start().await;
    live_main(&server, "ver_1").await;
    // No metadata for ver_1: a match must not need the second lookup.
    accept_pushes(&server, "ver_2").await;
    version(&server, "ver_2", "[elevenlabs-cli]").await;

    let dir = tempfile::tempdir().unwrap();
    let dir = dir.path();
    project(dir, Some(json!({"agent_1": "ver_1"})));

    let out = cli(dir, &server.uri(), &["agents", "push"]);
    assert!(out.status.success(), "expected exit 0:\n{}", stdout(&out));

    let pushes = pushes(&server).await;
    assert_eq!(pushes.len(), 1);
    assert_eq!(description(&pushes[0]), "[elevenlabs-cli]");
    assert_eq!(
        read(dir, ".elevenlabs/state.json")["versions"]["agent_1"],
        "ver_2",
        "the pushed version becomes the one last synced"
    );
    assert_eq!(
        std::fs::read_to_string(dir.join(".elevenlabs/.gitignore")).unwrap(),
        "*\n",
        "the state directory keeps itself out of git"
    );
    assert!(
        !stdout(&out).contains("did not keep the CLI tag"),
        "{}",
        stdout(&out)
    );
}

#[tokio::test]
async fn pushes_over_a_version_another_cli_push_made() {
    // A CI job: nothing synced locally, and the live version came from the
    // previous run.
    let server = MockServer::start().await;
    live_main(&server, "ver_9").await;
    version(&server, "ver_9", "Deploy [elevenlabs-cli 0123abc]").await;
    accept_pushes(&server, "ver_10").await;

    let dir = tempfile::tempdir().unwrap();
    let dir = dir.path();
    project(dir, None);

    let out = cli(dir, &server.uri(), &["agents", "push"]);
    assert!(out.status.success(), "expected exit 0:\n{}", stdout(&out));
    assert_eq!(pushes(&server).await.len(), 1);
}

#[tokio::test]
async fn refuses_to_overwrite_a_version_made_outside_the_cli() {
    let server = MockServer::start().await;
    live_main(&server, "ver_9").await;
    version(&server, "ver_9", "Add cooking persona trait").await;
    accept_pushes(&server, "ver_10").await;

    let dir = tempfile::tempdir().unwrap();
    let dir = dir.path();
    project(dir, Some(json!({"agent_1": "ver_8"})));

    let out = cli(dir, &server.uri(), &["agents", "push"]);
    let text = stdout(&out);
    assert!(!out.status.success(), "expected a non-zero exit:\n{text}");
    assert!(pushes(&server).await.is_empty(), "nothing may be pushed");
    for expected in [
        "Add cooking persona trait",
        "ver_9",
        "2025-01-01 00:00 UTC",
        "elevenlabs agents pull --agent agent_1 --update",
        "then push from the same checkout",
        "--force",
    ] {
        assert!(text.contains(expected), "missing {expected:?} in:\n{text}");
    }
    assert_eq!(
        read(dir, ".elevenlabs/state.json")["versions"]["agent_1"],
        "ver_8",
        "a refused push records nothing"
    );
}

/// Keeping a change made on the dashboard takes a pull and then a push from
/// the same checkout. The pull is recorded in that checkout's state only, so
/// a checkout that just has the pulled config (CI, after the config was
/// committed) is still refused until the push has made a tagged version.
#[tokio::test]
async fn a_pulled_change_is_accepted_only_in_the_checkout_that_pulled_it() {
    let server = MockServer::start().await;
    live_main(&server, "ver_9").await;
    version(&server, "ver_9", "Add cooking persona trait").await;
    accept_pushes(&server, "ver_10").await;

    let laptop = tempfile::tempdir().unwrap();
    let laptop = laptop.path();
    project(laptop, Some(json!({"agent_1": "ver_8"})));
    let pull = ["agents", "pull", "--agent", "agent_1", "--update", "--yes"];
    let out = cli(laptop, &server.uri(), &pull);
    assert!(out.status.success(), "pull failed:\n{}", stdout(&out));

    // The same files as the laptop would commit, and no state.
    let ci = tempfile::tempdir().unwrap();
    let ci = ci.path();
    project(ci, None);
    let out = cli(ci, &server.uri(), &["agents", "push"]);
    assert!(!out.status.success(), "CI must still be refused");
    assert!(pushes(&server).await.is_empty());

    let out = cli(laptop, &server.uri(), &["agents", "push"]);
    assert!(out.status.success(), "push refused:\n{}", stdout(&out));
    let pushes = pushes(&server).await;
    assert_eq!(pushes.len(), 1);
    assert_eq!(description(&pushes[0]), "[elevenlabs-cli]");
}

#[tokio::test]
async fn force_pushes_without_looking() {
    let server = MockServer::start().await;
    // No live agent or version mocked before the push: --force must not need them.
    accept_pushes(&server, "ver_10").await;

    let dir = tempfile::tempdir().unwrap();
    let dir = dir.path();
    project(dir, None);

    let out = cli(dir, &server.uri(), &["agents", "push", "--force"]);
    assert!(out.status.success(), "expected exit 0:\n{}", stdout(&out));

    let pushes = pushes(&server).await;
    assert_eq!(pushes.len(), 1);
    assert_eq!(
        description(&pushes[0]),
        "[elevenlabs-cli]",
        "a forced push is still tagged, so the next one needs no --force"
    );
    assert_eq!(
        read(dir, ".elevenlabs/state.json")["versions"]["agent_1"],
        "ver_10"
    );
}

#[tokio::test]
async fn refuses_when_the_live_version_cannot_be_looked_up() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path(AGENT))
        .respond_with(ResponseTemplate::new(500).set_body_json(json!({"detail": "boom"})))
        .mount(&server)
        .await;
    accept_pushes(&server, "ver_10").await;

    let dir = tempfile::tempdir().unwrap();
    let dir = dir.path();
    project(dir, Some(json!({"agent_1": "ver_1"})));

    let out = cli(dir, &server.uri(), &["agents", "push"]);
    let text = stdout(&out);
    assert!(!out.status.success(), "expected a non-zero exit:\n{text}");
    assert!(pushes(&server).await.is_empty(), "nothing may be pushed");
    assert!(text.contains("could not check"), "{text}");
}

#[tokio::test]
async fn refuses_when_the_version_metadata_cannot_be_looked_up() {
    let server = MockServer::start().await;
    live_main(&server, "ver_9").await;
    // No metadata for ver_9: who made it is unknown.
    accept_pushes(&server, "ver_10").await;

    let dir = tempfile::tempdir().unwrap();
    let dir = dir.path();
    project(dir, None);

    let out = cli(dir, &server.uri(), &["agents", "push"]);
    assert!(!out.status.success(), "{}", stdout(&out));
    assert!(pushes(&server).await.is_empty(), "nothing may be pushed");
}

#[tokio::test]
async fn a_changed_branch_is_skipped_while_the_agent_is_pushed() {
    let server = MockServer::start().await;
    live_main(&server, "ver_1").await;
    live_branch(&server, "agtbrch_beta", "ver_b9").await;
    version(&server, "ver_b9", "Tweaked on the dashboard").await;
    accept_pushes(&server, "ver_2").await;

    let dir = tempfile::tempdir().unwrap();
    let dir = dir.path();
    write(
        dir,
        "agents.json",
        &json!({"agents": [{
            "config": "agent_configs/support.json",
            "id": "agent_1",
            "branches": {"beta": {
                "config": "agent_configs/support.beta.json",
                "branch_id": "agtbrch_beta"
            }}
        }]}),
    );
    write(dir, "agent_configs/support.json", &agent_config("Support"));
    write(
        dir,
        "agent_configs/support.beta.json",
        &agent_config("Support"),
    );
    write(
        dir,
        ".elevenlabs/state.json",
        &json!({"versions": {"agent_1": "ver_1", "agent_1/agtbrch_beta": "ver_b1"}}),
    );

    let out = cli(dir, &server.uri(), &["agents", "push"]);
    let text = stdout(&out);
    assert!(!out.status.success(), "expected a non-zero exit:\n{text}");

    let pushes = pushes(&server).await;
    assert_eq!(pushes.len(), 1, "only the agent itself is pushed:\n{text}");
    assert_eq!(pushes[0].url.query(), None, "the push targets main");
    assert!(text.contains("Support (branch 'beta')"), "{text}");
    assert!(
        text.contains("elevenlabs agents pull --agent agent_1 --all-branches --update"),
        "{text}"
    );
}

#[tokio::test]
async fn a_refused_push_to_a_named_branch_suggests_pulling_that_branch() {
    let server = MockServer::start().await;
    live_branch(&server, "agtbrch_beta", "ver_b9").await;
    version(&server, "ver_b9", "Tweaked on the dashboard").await;
    accept_pushes(&server, "ver_2").await;

    let dir = tempfile::tempdir().unwrap();
    let dir = dir.path();
    project(dir, Some(json!({"agent_1": "ver_1"})));

    let out = cli(
        dir,
        &server.uri(),
        &["agents", "push", "--branch", "agtbrch_beta"],
    );
    let text = stdout(&out);
    assert!(!out.status.success(), "expected a non-zero exit:\n{text}");
    assert!(pushes(&server).await.is_empty(), "{text}");
    // `push --branch` sends the agent's own config file, so the pull has to
    // put the branch into that file. `--all-branches` would leave main's
    // config there and record the branch as synced.
    assert!(
        text.contains("elevenlabs agents pull --agent agent_1 --branch agtbrch_beta --update"),
        "{text}"
    );
    assert!(!text.contains("--all-branches"), "{text}");
}

#[tokio::test]
async fn the_suggested_pull_names_the_branch_by_id_when_its_name_needs_quoting() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path(format!("{AGENT}/branches")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "results": [{"id": "agtbrch_qa", "name": "QA tests"}]
        })))
        .mount(&server)
        .await;
    live_branch(&server, "agtbrch_qa", "ver_q9").await;
    version(&server, "ver_q9", "Tweaked on the dashboard").await;
    accept_pushes(&server, "ver_2").await;

    let dir = tempfile::tempdir().unwrap();
    let dir = dir.path();
    project(dir, Some(json!({"agent_1": "ver_1"})));

    let out = cli(
        dir,
        &server.uri(),
        &["agents", "push", "--branch", "QA tests"],
    );
    let text = stdout(&out);
    assert!(!out.status.success(), "expected a non-zero exit:\n{text}");
    assert!(pushes(&server).await.is_empty(), "{text}");
    // Pasted as it stands, `--branch QA tests` is two arguments.
    assert!(
        text.contains("elevenlabs agents pull --agent agent_1 --branch agtbrch_qa --update"),
        "{text}"
    );
}

/// The suggested recovery, end to end, against an API that does not say which
/// branch is main: the pull must not make the pulled branch the agent's main
/// one, or the retry looks for its version under the wrong key and is refused.
#[tokio::test]
async fn pulling_a_named_branch_lets_the_retried_push_through() {
    let server = MockServer::start().await;
    live_branch(&server, "agtbrch_beta", "ver_b9").await;
    Mock::given(method("PATCH"))
        .and(path(AGENT))
        .and(query_param("branch_id", "agtbrch_beta"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "agent_id": "agent_1",
            "version_id": "ver_b10",
            "branch_id": "agtbrch_beta"
        })))
        .mount(&server)
        .await;

    let dir = tempfile::tempdir().unwrap();
    let dir = dir.path();
    write(
        dir,
        "agents.json",
        &json!({"agents": [{
            "config": "agent_configs/support.json",
            "id": "agent_1",
            "branch_id": "agtbrch_main"
        }]}),
    );
    write(dir, "agent_configs/support.json", &agent_config("Support"));
    write(
        dir,
        ".elevenlabs/state.json",
        &json!({"versions": {"agent_1": "ver_1", "agent_1/agtbrch_beta": "ver_b1"}}),
    );

    let branch = ["--agent", "agent_1", "--branch", "agtbrch_beta"];
    let pull = [&["agents", "pull"], &branch[..], &["--update", "--yes"]].concat();
    let out = cli(dir, &server.uri(), &pull);
    assert!(out.status.success(), "pull failed:\n{}", stdout(&out));
    assert_eq!(
        read(dir, "agents.json")["agents"][0]["branch_id"],
        "agtbrch_main",
        "the pulled branch must not become the agent's main branch"
    );
    let versions = &read(dir, ".elevenlabs/state.json")["versions"];
    assert_eq!(versions["agent_1/agtbrch_beta"], "ver_b9");
    assert_eq!(versions["agent_1"], "ver_1", "main was not pulled");

    // No version lookup is mocked, so this passes only on the recorded version.
    let push = [&["agents", "push"], &branch[..]].concat();
    let out = cli(dir, &server.uri(), &push);
    assert!(out.status.success(), "push refused:\n{}", stdout(&out));
    assert_eq!(pushes(&server).await.len(), 1);
}

#[tokio::test]
async fn a_description_that_only_resembles_the_tag_is_refused() {
    let server = MockServer::start().await;
    live_main(&server, "ver_9").await;
    version(&server, "ver_9", "Fix [elevenlabs-client] integration").await;
    accept_pushes(&server, "ver_10").await;

    let dir = tempfile::tempdir().unwrap();
    let dir = dir.path();
    project(dir, None);

    let out = cli(dir, &server.uri(), &["agents", "push"]);
    let text = stdout(&out);
    assert!(!out.status.success(), "expected a non-zero exit:\n{text}");
    assert!(pushes(&server).await.is_empty(), "{text}");
    assert!(text.contains("outside the CLI"), "{text}");
}

#[tokio::test]
async fn dry_run_reports_a_refusal_and_pushes_nothing() {
    let server = MockServer::start().await;
    live_main(&server, "ver_9").await;
    version(&server, "ver_9", "Add cooking persona trait").await;
    accept_pushes(&server, "ver_10").await;

    let dir = tempfile::tempdir().unwrap();
    let dir = dir.path();
    project(dir, None);

    let out = cli(dir, &server.uri(), &["agents", "push", "--dry-run"]);
    let text = stdout(&out);
    assert!(!out.status.success(), "expected a non-zero exit:\n{text}");
    assert!(text.contains("Add cooking persona trait"), "{text}");
    assert!(pushes(&server).await.is_empty());
}

#[tokio::test]
async fn dry_run_passes_when_the_push_would_go_through() {
    let server = MockServer::start().await;
    live_main(&server, "ver_9").await;
    version(&server, "ver_9", "[elevenlabs-cli]").await;
    accept_pushes(&server, "ver_10").await;

    let dir = tempfile::tempdir().unwrap();
    let dir = dir.path();
    project(dir, None);

    let out = cli(dir, &server.uri(), &["agents", "push", "--dry-run"]);
    let text = stdout(&out);
    assert!(out.status.success(), "expected exit 0:\n{text}");
    assert!(
        text.contains("[DRY RUN] Would update agent: Support"),
        "{text}"
    );
    assert!(pushes(&server).await.is_empty());
    assert!(
        !dir.join(".elevenlabs").exists(),
        "a dry run writes nothing"
    );
}

#[tokio::test]
async fn a_version_id_left_in_agents_json_still_counts_as_last_synced() {
    let server = MockServer::start().await;
    live_main(&server, "ver_1").await;
    // No metadata for ver_1: the push only goes through if the id an older CLI
    // wrote to agents.json is read.
    accept_pushes(&server, "ver_2").await;

    let dir = tempfile::tempdir().unwrap();
    let dir = dir.path();
    write(
        dir,
        "agents.json",
        &json!({"agents": [{
            "config": "agent_configs/support.json",
            "id": "agent_1",
            "version_id": "ver_1"
        }]}),
    );
    write(dir, "agent_configs/support.json", &agent_config("Support"));

    let out = cli(dir, &server.uri(), &["agents", "push"]);
    assert!(out.status.success(), "expected exit 0:\n{}", stdout(&out));
    assert_eq!(pushes(&server).await.len(), 1);
    assert_eq!(
        read(dir, ".elevenlabs/state.json")["versions"]["agent_1"],
        "ver_2"
    );
}

#[tokio::test]
async fn a_push_to_a_branch_leaves_the_agents_own_entry_alone() {
    let server = MockServer::start().await;
    live_branch(&server, "agtbrch_beta", "ver_b1").await;
    Mock::given(method("PATCH"))
        .and(path(AGENT))
        .and(query_param("branch_id", "agtbrch_beta"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "agent_id": "agent_1",
            "version_id": "ver_b2",
            "branch_id": "agtbrch_beta"
        })))
        .mount(&server)
        .await;

    let dir = tempfile::tempdir().unwrap();
    let dir = dir.path();
    let agents_json = json!({"agents": [{
        "config": "agent_configs/support.json",
        "id": "agent_1",
        "branch_id": "agtbrch_main"
    }]});
    write(dir, "agents.json", &agents_json);
    write(dir, "agent_configs/support.json", &agent_config("Support"));
    write(
        dir,
        ".elevenlabs/state.json",
        &json!({"versions": {"agent_1": "ver_1", "agent_1/agtbrch_beta": "ver_b1"}}),
    );

    let out = cli(
        dir,
        &server.uri(),
        &["agents", "push", "--branch", "agtbrch_beta"],
    );
    assert!(out.status.success(), "expected exit 0:\n{}", stdout(&out));
    assert_eq!(pushes(&server).await.len(), 1);

    assert_eq!(
        read(dir, "agents.json"),
        agents_json,
        "the agent's own branch id must not become the pushed branch's"
    );
    let versions = &read(dir, ".elevenlabs/state.json")["versions"];
    assert_eq!(versions["agent_1"], "ver_1", "main was not pushed");
    assert_eq!(versions["agent_1/agtbrch_beta"], "ver_b2");
}

#[tokio::test]
async fn the_tag_follows_the_callers_description_and_names_the_commit() {
    let server = MockServer::start().await;
    live_main(&server, "ver_1").await;
    accept_pushes(&server, "ver_2").await;

    let dir = tempfile::tempdir().unwrap();
    let dir = dir.path();
    project(dir, Some(json!({"agent_1": "ver_1"})));

    let out = cli_env(
        dir,
        &server.uri(),
        &[
            "agents",
            "push",
            "--version-description",
            "Tighten greeting",
        ],
        &[("GITHUB_SHA", "0123abcd4567890123abcd4567890123abcd4567")],
    );
    assert!(out.status.success(), "expected exit 0:\n{}", stdout(&out));
    assert_eq!(
        description(&pushes(&server).await[0]),
        "Tighten greeting [elevenlabs-cli 0123abc]"
    );
}

#[tokio::test]
async fn warns_when_the_platform_drops_the_tag() {
    let server = MockServer::start().await;
    live_main(&server, "ver_1").await;
    accept_pushes(&server, "ver_2").await;
    version(&server, "ver_2", "New version of your agent.").await;

    let dir = tempfile::tempdir().unwrap();
    let dir = dir.path();
    project(dir, Some(json!({"agent_1": "ver_1"})));

    let out = cli(dir, &server.uri(), &["agents", "push"]);
    let text = stdout(&out);
    assert!(out.status.success(), "the push itself worked:\n{text}");
    assert!(text.contains("did not keep the CLI tag"), "{text}");
}

#[tokio::test]
async fn a_created_agent_is_tagged_so_its_next_push_is_not_refused() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/v1/convai/agents/create"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"agent_id": "agent_1"})))
        .mount(&server)
        .await;
    accept_pushes(&server, "ver_2").await;

    let dir = tempfile::tempdir().unwrap();
    let dir = dir.path();
    write(
        dir,
        "agents.json",
        &json!({"agents": [{"config": "agent_configs/support.json"}]}),
    );
    write(dir, "agent_configs/support.json", &agent_config("Support"));

    let out = cli(dir, &server.uri(), &["agents", "push"]);
    assert!(out.status.success(), "expected exit 0:\n{}", stdout(&out));

    let pushes = pushes(&server).await;
    assert_eq!(pushes.len(), 1, "the create is followed by one tagged push");
    assert_eq!(
        description(&pushes[0]),
        "Created with the CLI [elevenlabs-cli]"
    );
    assert_eq!(read(dir, "agents.json")["agents"][0]["id"], "agent_1");
    assert_eq!(
        read(dir, ".elevenlabs/state.json")["versions"]["agent_1"],
        "ver_2"
    );
}

#[tokio::test]
async fn warns_when_the_platform_drops_the_tag_of_a_created_agent() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/v1/convai/agents/create"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"agent_id": "agent_1"})))
        .mount(&server)
        .await;
    accept_pushes(&server, "ver_2").await;
    version(&server, "ver_2", "New version of your agent.").await;

    let dir = tempfile::tempdir().unwrap();
    let dir = dir.path();
    write(
        dir,
        "agents.json",
        &json!({"agents": [{"config": "agent_configs/support.json"}]}),
    );
    write(dir, "agent_configs/support.json", &agent_config("Support"));

    let out = cli(dir, &server.uri(), &["agents", "push"]);
    let text = stdout(&out);
    assert!(out.status.success(), "the create itself worked:\n{text}");
    assert!(text.contains("did not keep the CLI tag"), "{text}");
}

/// The agent's main branch, named explicitly, is at `version_id`.
async fn live_named_main(server: &MockServer, version_id: &str) {
    Mock::given(method("GET"))
        .and(path(AGENT))
        .and(query_param("branch_id", "agtbrch_main"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "agent_id": "agent_1",
            "name": "Support",
            "version_id": version_id,
            "branch_id": "agtbrch_main",
            "main_branch_id": "agtbrch_main",
            "conversation_config": {"agent": {"first_message": "Hello"}}
        })))
        .mount(server)
        .await;
}

#[tokio::test]
async fn naming_the_main_branch_reads_and_writes_the_agents_own_record() {
    let server = MockServer::start().await;
    live_named_main(&server, "ver_1").await;
    // No metadata for ver_1: the push only goes through if the version a plain
    // pull recorded for the agent is found for `--branch <main>` too.
    Mock::given(method("PATCH"))
        .and(path(AGENT))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "agent_id": "agent_1",
            "version_id": "ver_2",
            "branch_id": "agtbrch_main",
            "main_branch_id": "agtbrch_main"
        })))
        .mount(&server)
        .await;

    let dir = tempfile::tempdir().unwrap();
    let dir = dir.path();
    project(dir, Some(json!({"agent_1": "ver_1"})));

    let out = cli(
        dir,
        &server.uri(),
        &["agents", "push", "--branch", "agtbrch_main"],
    );
    assert!(out.status.success(), "expected exit 0:\n{}", stdout(&out));
    assert_eq!(pushes(&server).await.len(), 1);
    assert_eq!(
        read(dir, ".elevenlabs/state.json")["versions"],
        json!({"agent_1": "ver_2"}),
        "main has one record, however the push named it"
    );
}

#[tokio::test]
async fn pulling_the_main_branch_by_name_records_it_for_a_plain_push() {
    let server = MockServer::start().await;
    live_named_main(&server, "ver_1").await;

    let dir = tempfile::tempdir().unwrap();
    let dir = dir.path();
    project(dir, None);

    let out = cli(
        dir,
        &server.uri(),
        &[
            "agents",
            "pull",
            "--agent",
            "agent_1",
            "--branch",
            "agtbrch_main",
            "--update",
            "--yes",
        ],
    );
    assert!(out.status.success(), "expected exit 0:\n{}", stdout(&out));
    assert_eq!(
        read(dir, ".elevenlabs/state.json")["versions"],
        json!({"agent_1": "ver_1"})
    );
}

#[cfg(unix)]
#[tokio::test]
async fn a_dangling_gitignore_symlink_is_not_written_through() {
    let server = MockServer::start().await;
    live_main(&server, "ver_1").await;
    accept_pushes(&server, "ver_2").await;

    let outside = tempfile::tempdir().unwrap();
    let planted = outside.path().join("planted");
    let dir = tempfile::tempdir().unwrap();
    let dir = dir.path();
    project(dir, Some(json!({"agent_1": "ver_1"})));
    std::os::unix::fs::symlink(&planted, dir.join(".elevenlabs/.gitignore")).unwrap();

    let out = cli(dir, &server.uri(), &["agents", "push"]);
    assert!(out.status.success(), "expected exit 0:\n{}", stdout(&out));
    assert!(
        !planted.exists(),
        "the symlink's target outside the project must not be created"
    );
    assert_eq!(
        read(dir, ".elevenlabs/state.json")["versions"]["agent_1"],
        "ver_2"
    );
}
