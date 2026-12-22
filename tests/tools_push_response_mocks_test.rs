use std::process::Output;

use serde_json::{json, Value};
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const KEY: &str = "sk_0123456789abcdef0123456789abcdef01234567";

fn stdout(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).to_string()
}

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).to_string()
}

fn tool_config() -> Value {
    json!({
        "name": "lookup",
        "description": "Lookup tool",
        "type": "webhook",
        "api_schema": {
            "url": "https://api.example.com/webhook",
            "method": "POST",
            "headers": {}
        }
    })
}

async fn run_push(get_response: ResponseTemplate, expect_patch: bool) -> (Output, Option<Value>) {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v1/convai/tools/tool_1"))
        .respond_with(get_response)
        .expect(1)
        .mount(&server)
        .await;

    Mock::given(method("PATCH"))
        .and(path("/v1/convai/tools/tool_1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "id": "tool_1",
            "tool_config": tool_config()
        })))
        .expect(u64::from(expect_patch))
        .mount(&server)
        .await;

    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    std::fs::create_dir_all(root.join("tool_configs")).unwrap();
    std::fs::write(
        root.join("tool_configs/lookup.json"),
        tool_config().to_string(),
    )
    .unwrap();
    std::fs::write(
        root.join("tools.json"),
        json!({
            "tools": [
                {
                    "type": "webhook",
                    "config": "tool_configs/lookup.json",
                    "id": "tool_1"
                }
            ]
        })
        .to_string(),
    )
    .unwrap();

    let mut cmd = std::process::Command::new(env!("CARGO_BIN_EXE_elevenlabs"));
    cmd.args(["--base-url", &server.uri(), "tools", "push"])
        .current_dir(root)
        .env("HOME", root)
        .env("TMPDIR", root)
        .env_remove("XDG_CONFIG_HOME")
        .env_remove("APPDATA")
        .env("NO_COLOR", "1")
        .env("FERN_CLI_CREDENTIAL_STORE", "file")
        .env("ELEVENLABS_API_KEY", KEY)
        .env("ELEVENLABS_TELEMETRY", "0");
    for var in ["ELEVENLABS_BASE_URL", "ELEVENLABS_VIA", "ELEVENLABS_OUTPUT"] {
        cmd.env_remove(var);
    }
    let out = cmd.output().expect("failed to spawn the elevenlabs binary");

    let patch_body = server
        .received_requests()
        .await
        .unwrap()
        .into_iter()
        .find(|r| r.method.as_str() == "PATCH" && r.url.path() == "/v1/convai/tools/tool_1")
        .map(|r| serde_json::from_slice(&r.body).expect("PATCH body must be JSON"));

    (out, patch_body)
}

#[tokio::test]
async fn tools_push_preserves_existing_response_mocks() {
    let mocks = json!([
        {
            "parameter_conditions": [],
            "mock_result": "{\"status\": \"ok\"}",
            "is_error": false
        },
        {
            "parameter_conditions": [
                {
                    "path": "order_id",
                    "eval": { "type": "exact", "expected": "missing" }
                }
            ],
            "mock_result": "not found",
            "is_error": true
        }
    ]);

    let mut server_tool_config = tool_config();
    server_tool_config["description"] = json!("Old server description");

    let (out, patch) = run_push(
        ResponseTemplate::new(200).set_body_json(json!({
            "id": "tool_1",
            "tool_config": server_tool_config,
            "response_mocks": mocks
        })),
        true,
    )
    .await;

    assert!(out.status.success(), "expected exit 0:\n{}", stdout(&out));
    let body = patch.expect("expected a PATCH request");
    assert_eq!(body.get("tool_config"), Some(&tool_config()));
    assert_eq!(
        body.get("response_mocks"),
        Some(&mocks),
        "PATCH body must include existing response_mocks so the API does not clear them"
    );
}

#[tokio::test]
async fn tools_push_omits_response_mocks_when_null_on_server() {
    let (out, patch) = run_push(
        ResponseTemplate::new(200).set_body_json(json!({
            "id": "tool_1",
            "tool_config": tool_config(),
            "response_mocks": null
        })),
        true,
    )
    .await;

    assert!(out.status.success(), "expected exit 0:\n{}", stdout(&out));
    let body = patch.expect("expected a PATCH request");
    assert_eq!(body.get("tool_config"), Some(&tool_config()));
    assert!(
        body.get("response_mocks").is_none(),
        "PATCH body should omit response_mocks when server value is null"
    );
}

#[tokio::test]
async fn tools_push_omits_response_mocks_when_absent_on_server() {
    let (out, patch) = run_push(
        ResponseTemplate::new(200).set_body_json(json!({
            "id": "tool_1",
            "tool_config": tool_config()
        })),
        true,
    )
    .await;

    assert!(out.status.success(), "expected exit 0:\n{}", stdout(&out));
    let body = patch.expect("expected a PATCH request");
    assert_eq!(body.get("tool_config"), Some(&tool_config()));
    assert!(
        body.get("response_mocks").is_none(),
        "PATCH body should omit response_mocks when key is absent on server"
    );
}

#[tokio::test]
async fn tools_push_forwards_empty_response_mocks_array() {
    let (out, patch) = run_push(
        ResponseTemplate::new(200).set_body_json(json!({
            "id": "tool_1",
            "tool_config": tool_config(),
            "response_mocks": []
        })),
        true,
    )
    .await;

    assert!(out.status.success(), "expected exit 0:\n{}", stdout(&out));
    let body = patch.expect("expected a PATCH request");
    assert_eq!(body.get("tool_config"), Some(&tool_config()));
    assert_eq!(
        body.get("response_mocks"),
        Some(&json!([])),
        "PATCH body should forward an empty response_mocks array as-is"
    );
}

#[tokio::test]
async fn tools_push_falls_back_to_plain_patch_when_get_lacks_read_permission() {
    for status in [401, 403] {
        let (out, patch) = run_push(
            ResponseTemplate::new(status).set_body_json(json!({
                "detail": {
                    "status": "missing_permissions",
                    "message": "The API key you used is missing the permission convai_read to execute this operation."
                }
            })),
            true,
        )
        .await;

        assert!(
            out.status.success(),
            "expected exit 0 for HTTP {status}:\n{}",
            stdout(&out)
        );
        assert!(
            stderr(&out).contains("response_mocks"),
            "expected stderr warning about response_mocks for HTTP {status}:\n{}",
            stderr(&out)
        );
        let body = patch.expect("expected a PATCH request");
        assert_eq!(body.get("tool_config"), Some(&tool_config()));
        assert!(body.get("response_mocks").is_none());
    }
}

#[tokio::test]
async fn tools_push_refuses_patch_on_get_errors() {
    let cases = [
        (403, json!({"detail": "forbidden"})),
        (
            401,
            json!({"detail": {"status": "invalid_api_key", "message": "Invalid API key"}}),
        ),
        (404, json!({"detail": "not found"})),
    ];

    for (status, body) in cases {
        let (out, _) = run_push(ResponseTemplate::new(status).set_body_json(body), false).await;
        assert!(
            !out.status.success(),
            "expected non-zero exit for HTTP {status}:\n{}",
            stdout(&out)
        );
    }
}

#[tokio::test]
async fn tools_push_refuses_patch_when_get_response_is_malformed() {
    let (out, _) = run_push(
        ResponseTemplate::new(200).set_body_json(json!({"tool_config": null})),
        false,
    )
    .await;

    assert!(
        !out.status.success(),
        "expected non-zero exit when GET response lacks tool_config:\n{}",
        stdout(&out)
    );
}
