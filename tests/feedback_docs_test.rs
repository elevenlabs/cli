//! Integration tests for `elevenlabs feedback docs` against a local mock API.
//!
//! The unit tests cover what the command builds; these run the real binary to
//! show what it sends. The guarantee worth a process boundary is the negative
//! one: no credential reaches the wire, whether or not the caller has any.

use std::path::Path;
use std::process::{Command, Output};

use serde_json::{json, Value};
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, Request, ResponseTemplate};

const KEY: &str = "sk_0123456789abcdef0123456789abcdef01234567";
const PAGE: &str = "https://elevenlabs.io/docs/eleven-api/quickstart.md?utm=1#install";
const MESSAGE: &str = "the curl example omits the output_format parameter";

/// The CLI pointed at `server` with `home` as `HOME` and the developer's own
/// environment kept out, so "nobody is signed in" is true by construction.
fn cli(home: &Path, server: &str, args: &[&str]) -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_elevenlabs"));
    cmd.args(["--base-url", server])
        .args(args)
        .current_dir(home)
        .env("HOME", home)
        .env("TMPDIR", home)
        .env_remove("XDG_CONFIG_HOME")
        .env_remove("APPDATA")
        .env("NO_COLOR", "1")
        .env("FERN_CLI_CREDENTIAL_STORE", "file");
    for var in [
        "ELEVENLABS_API_KEY",
        "ELEVENLABS_BASE_URL",
        "ELEVENLABS_TELEMETRY",
        "DO_NOT_TRACK",
    ] {
        cmd.env_remove(var);
    }
    cmd
}

fn all_output(output: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

async fn accepting(server: &MockServer) {
    Mock::given(method("POST"))
        .and(path("/v1/feedback/docs"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"recorded": true})))
        .mount(server)
        .await;
}

fn assert_no_credentials(request: &Request) {
    for name in ["authorization", "xi-api-key", "cookie"] {
        assert!(
            request.headers.get(name).is_none(),
            "{name} must never be sent with docs feedback"
        );
    }
}

#[tokio::test]
async fn a_report_is_sent_with_nobody_signed_in() {
    let server = MockServer::start().await;
    accepting(&server).await;
    let home = tempfile::tempdir().unwrap();

    let output = cli(
        home.path(),
        &server.uri(),
        &["feedback", "docs", "--page", PAGE, MESSAGE],
    )
    .output()
    .unwrap();

    assert!(output.status.success(), "{}", all_output(&output));
    assert!(all_output(&output).contains("Recorded"));
    let sent = server.received_requests().await.unwrap();
    assert_eq!(sent.len(), 1);
    assert_no_credentials(&sent[0]);
    let body: Value = sent[0].body_json().unwrap();
    // The path only: the query string and fragment never leave the machine.
    assert_eq!(
        body,
        json!({"page": "/docs/eleven-api/quickstart", "message": MESSAGE})
    );
    let user_agent = sent[0].headers.get("user-agent").unwrap().to_str().unwrap();
    assert!(user_agent.contains("cmd/feedback.docs"), "{user_agent}");
}

#[tokio::test]
async fn a_configured_api_key_is_not_attached() {
    let server = MockServer::start().await;
    accepting(&server).await;
    let home = tempfile::tempdir().unwrap();

    let output = cli(
        home.path(),
        &server.uri(),
        &["feedback", "docs", "--page", PAGE, MESSAGE],
    )
    .env("ELEVENLABS_API_KEY", KEY)
    .output()
    .unwrap();

    assert!(output.status.success(), "{}", all_output(&output));
    let sent = server.received_requests().await.unwrap();
    assert_eq!(sent.len(), 1);
    assert_no_credentials(&sent[0]);
    assert!(
        !String::from_utf8_lossy(&sent[0].body).contains(KEY),
        "the key must not be in the body either"
    );
}

#[tokio::test]
async fn a_legacy_key_in_the_intent_drops_only_the_intent() {
    let server = MockServer::start().await;
    accepting(&server).await;
    let home = tempfile::tempdir().unwrap();

    let output = cli(
        home.path(),
        &server.uri(),
        &[
            "feedback",
            "docs",
            "--page",
            PAGE,
            MESSAGE,
            "--intent",
            "call the API with 0123456789abcdef0123456789abcdef",
        ],
    )
    .output()
    .unwrap();

    assert!(output.status.success(), "{}", all_output(&output));
    let sent = server.received_requests().await.unwrap();
    assert_eq!(sent.len(), 1);
    let body: Value = sent[0].body_json().unwrap();
    assert_eq!(body["message"], MESSAGE);
    assert!(body.get("intent").is_none(), "the intent must be dropped");
    assert!(
        !String::from_utf8_lossy(&sent[0].body).contains("0123456789abcdef"),
        "the key must not reach the wire"
    );
    assert!(sent[0].headers.get("x-agent-intent").is_none());
}

#[tokio::test]
async fn a_dry_run_sends_nothing() {
    let server = MockServer::start().await;
    accepting(&server).await;
    let home = tempfile::tempdir().unwrap();

    let output = cli(
        home.path(),
        &server.uri(),
        &["feedback", "docs", "--dry-run", "--page", PAGE, MESSAGE],
    )
    .output()
    .unwrap();

    assert!(output.status.success(), "{}", all_output(&output));
    assert!(all_output(&output).contains("[DRY RUN]"));
    assert_eq!(server.received_requests().await.unwrap().len(), 0);
}

#[tokio::test]
async fn a_refused_page_or_message_sends_nothing() {
    let server = MockServer::start().await;
    accepting(&server).await;
    let home = tempfile::tempdir().unwrap();

    for args in [
        ["feedback", "docs", "--page", "https://example.com/docs/x", MESSAGE],
        ["feedback", "docs", "--page", PAGE, "authenticate with sk_abc123"],
        // A legacy key: no prefix, under the shared rule's length backstop.
        ["feedback", "docs", "--page", PAGE, "the key 0123456789abcdef0123456789abcdef returns 401"],
        // Naming a credential is refused too, not only carrying one.
        ["feedback", "docs", "--page", PAGE, "the page never explains the xi-api-key header"],
    ] {
        let output = cli(home.path(), &server.uri(), &args).output().unwrap();
        assert!(!output.status.success(), "{args:?} should fail");
    }
    assert_eq!(server.received_requests().await.unwrap().len(), 0);
}

#[tokio::test]
async fn only_a_2xx_counts_as_recorded() {
    // A 302 with no `Location` is not followed, so it arrives as the final
    // response; a 429 is the rate limit. Neither accepted the report.
    for status in [302, 429, 500] {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/v1/feedback/docs"))
            .respond_with(ResponseTemplate::new(status))
            .mount(&server)
            .await;
        let home = tempfile::tempdir().unwrap();

        let output = cli(
            home.path(),
            &server.uri(),
            &["feedback", "docs", "--page", PAGE, MESSAGE],
        )
        .output()
        .unwrap();

        assert!(!output.status.success(), "a {status} must not exit 0");
        assert!(
            !all_output(&output).contains("Recorded"),
            "a {status} must not be reported as recorded"
        );
    }
}

#[tokio::test]
async fn a_followed_redirect_to_a_page_that_answers_200_is_not_recorded() {
    // The client follows a same-host 302/303 and re-sends it as a GET, so the
    // final response can be a 200 from somewhere that never saw the report.
    for status in [302, 303] {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/v1/feedback/docs"))
            .respond_with(ResponseTemplate::new(status).insert_header("location", "/sign-in"))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/sign-in"))
            .respond_with(ResponseTemplate::new(200).set_body_string("<html>Sign in</html>"))
            .mount(&server)
            .await;
        let home = tempfile::tempdir().unwrap();

        let output = cli(
            home.path(),
            &server.uri(),
            &["feedback", "docs", "--page", PAGE, MESSAGE],
        )
        .output()
        .unwrap();

        assert!(!output.status.success(), "a followed {status} must not exit 0");
        assert!(!all_output(&output).contains("Recorded"));
        // The redirect was followed, which is what makes this case real.
        let sent = server.received_requests().await.unwrap();
        assert!(
            sent.iter().any(|r| r.url.path() == "/sign-in"),
            "the {status} was expected to be followed"
        );
    }
}

#[tokio::test]
async fn a_200_without_the_acknowledgement_is_not_recorded() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/v1/feedback/docs"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({})))
        .mount(&server)
        .await;
    let home = tempfile::tempdir().unwrap();

    let output = cli(
        home.path(),
        &server.uri(),
        &["feedback", "docs", "--page", PAGE, MESSAGE],
    )
    .output()
    .unwrap();

    assert!(!output.status.success());
    assert!(!all_output(&output).contains("Recorded"));
}
