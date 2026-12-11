//! The `feedback` command group: a channel for agents to report what the
//! CLI cannot do, and what the documentation got wrong.
//!
//! [`super::intent`] answers "why is this command running", but the more
//! valuable signal is the one that produces no request at all — an agent
//! looked for a command, found none, and gave up. Nothing in the request
//! log can show that. The hosted MCP solves it with a virtual
//! `get_more_tools` tool; this is the CLI's version of that tool.
//!
//! Unlike the intent header, a rejected value here is an error rather than
//! a warning: the text *is* the payload, so dropping it silently would
//! report success for a command that did nothing.
//!
//! `feedback docs` is the second report type: a problem with a documentation
//! page. It is the one command here that sends no credentials, because the
//! agents reading the docs mostly have none yet — it has to work from a bare
//! `npx @elevenlabs/cli feedback docs ...` with nobody signed in. It posts to
//! its own endpoint, which records to its own analytics event, so docs
//! problems and capability gaps never share a bucket.

use fern_cli_sdk::app::CliApp;
use fern_cli_sdk::error::CliError;
use fern_cli_sdk::openapi::AppContext;
use reqwest::Method;
use serde_json::{json, Value};

use super::say::run_async;
use super::util::{downcast_ctx, dry_run_flag};
use super::{api, intent};

/// First-party endpoint for CLI feedback. Sits under the existing
/// `/v1/feedback` root resource, and names the client rather than the
/// resource on purpose: it is absent from the public OpenAPI spec, reached
/// only through [`api::raw_request`], and no SDK generates against it, so
/// naming the one caller is worth more than resource purity. The `kind`
/// field in the body discriminates report types within it.
///
/// Relative, matching the generated SDK's convention.
const FEEDBACK_PATH: &str = "v1/feedback/cli";

/// Mirrors the MCP's `get_more_tools` description, which is the wording
/// that demonstrably gets agents to call it, plus the PII sentence the MCP
/// version lacks.
const LONG_ABOUT: &str = "\
Call this when the user's request cannot be completed with any available \
elevenlabs command. Describe the capability you were looking for, so it can \
inform which commands get built next. Do not call it when an existing command \
already covers the request.

Do not include personal or customer data — describe the capability, not the \
data. A description carrying credentials or a file path is rejected.";

/// Echoes the MCP's benign response, so an agent treats this as a dead end
/// to route around rather than a failure to retry.
const RECORDED_MESSAGE: &str = "Recorded. No command exists for this yet — continue with the \
available commands, or tell the user this is not supported.";

/// Assemble the report body. Pure, so the shape is testable without a
/// live `AppContext`.
fn report_body(capability: &str, intent: Option<String>) -> Value {
    let mut body = json!({
        "kind": "missing_capability",
        "capability": capability,
    });
    // Plain text, not the percent-encoded header form — this is a JSON body.
    if let Some(text) = intent {
        body["intent"] = json!(text);
    }
    body
}

fn handle_missing_capability(
    matches: &clap::ArgMatches,
    ctx: &AppContext,
) -> Result<(), CliError> {
    let _scope = api::command_scope("feedback.missing_capability");

    let raw = matches
        .get_one::<String>("capability")
        .expect("capability is a required positional");

    let capability = intent::sanitize(raw).map_err(|reason| {
        CliError::Validation(format!(
            "Capability description rejected because {reason}. Rewrite it and try again."
        ))
    })?;

    let body = report_body(&capability, intent::resolved_text());

    // Honour the framework's global --dry-run. Without this an agent probing
    // the command with --dry-run would file a real report.
    if dry_run_flag(matches) {
        println!("[DRY RUN] Would report missing capability: {capability}");
        if let Some(text) = body.get("intent").and_then(Value::as_str) {
            println!("  [DRY RUN] With intent: {text}");
        }
        return Ok(());
    }

    api::raw_request(ctx, Method::POST, FEEDBACK_PATH, Some(body), None)?;
    println!("{RECORDED_MESSAGE}");
    Ok(())
}

// ── Docs feedback ───────────────────────────────────────────────────

/// Anonymous endpoint for docs feedback. Relative, like [`FEEDBACK_PATH`].
const DOCS_FEEDBACK_PATH: &str = "v1/feedback/docs";

/// Long enough for a slow link, short enough that an unreachable API does not
/// stall the agent's actual task over an optional report.
const DOCS_FEEDBACK_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(15);

const DOCS_HOSTS: &[&str] = &["elevenlabs.io", "www.elevenlabs.io"];

const DOCS_LONG_ABOUT: &str = "\
Call this when an ElevenLabs documentation page was wrong, out of date, unclear \
or missing something you needed. Name the page and say what went wrong, so the \
page can be fixed. To report something the CLI itself cannot do, use \
`feedback missing-capability` instead.

No sign-in or API key is needed: the report is sent without credentials.

Do not include personal or customer data — describe the problem with the page, \
not your data. A message that carries or names a credential (`xi-api-key`, \
`password`, `access_token`) or holds a file path is rejected, so describe an \
auth problem without those words.";

const DOCS_RECORDED_MESSAGE: &str =
    "Recorded. Thanks — the docs team will see this. Continue with your task.";

/// Why a `--page` value was refused. One message for every cause: the fix is
/// the same whichever rule it broke.
const PAGE_REJECTED: &str = "--page must be an ElevenLabs docs page: a \
https://elevenlabs.io/docs/... URL or a /docs/... path";

/// Reduce `--page` to the docs path it names (`/docs/eleven-api/quickstart`).
///
/// Mirrors the server's `normalize_docs_page`, and runs here first for the
/// reason [`intent::sanitize`] does: the query string and fragment are where a
/// token would be, so they are dropped before the request is built rather
/// than sent for the server to discard.
///
/// Not [`intent::sanitize`]: its long-token rule counts `/`, `-` and `_` as
/// token characters, so a docs URL with a digit in it reads as a credential.
fn normalize_docs_page(raw: &str) -> Result<String, &'static str> {
    let raw = raw.trim();
    if raw.is_empty() || raw.chars().count() > 500 {
        return Err(PAGE_REJECTED);
    }
    // A leading `/` decides it, not a `://` anywhere in the value: a path's
    // own query can carry a URL (`/docs/x?next=https://...`), and that query
    // is about to be dropped, so it must not pick the parser.
    let path = if raw.starts_with('/') {
        raw.split(['?', '#']).next().unwrap_or_default().to_string()
    } else {
        let url = reqwest::Url::parse(raw).map_err(|_| PAGE_REJECTED)?;
        let host_ok = url.host_str().is_some_and(|h| DOCS_HOSTS.contains(&h));
        let scheme_ok = matches!(url.scheme(), "http" | "https");
        if !host_ok || !scheme_ok || !url.username().is_empty() || url.password().is_some() {
            return Err(PAGE_REJECTED);
        }
        url.path().to_string()
    };
    // The markdown renditions agents fetch are the same page as the HTML one.
    let path = path
        .strip_suffix(".mdx")
        .or_else(|| path.strip_suffix(".md"))
        .unwrap_or(&path);
    let path = path.trim_end_matches('/');
    let chars_ok = path
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '/' | '_' | '.' | '~' | '-'));
    let in_docs = path == "/docs" || path.starts_with("/docs/");
    if !chars_ok || !in_docs || path.contains("..") || path_holds_a_token(path) {
        return Err(PAGE_REJECTED);
    }
    Ok(path.to_string())
}

/// Whether a path segment is credential-shaped (`/docs/sk_0123...`).
///
/// The path rides on the same anonymous event as the message, and the
/// character allowlist alone lets a key through as a segment. A docs slug is
/// made of words and short version numbers joined by `-`, `_` and `.`, so a
/// real one never has an unbroken piece this long mixing letters and digits.
/// Mirrors the server's `_path_holds_a_token`.
fn path_holds_a_token(path: &str) -> bool {
    path.split(|c: char| !c.is_ascii_alphanumeric()).any(|piece| {
        piece.len() >= 24
            && piece.bytes().any(|b| b.is_ascii_digit())
            && piece.bytes().any(|b| b.is_ascii_alphabetic())
    })
}

/// Whether `text` holds a run shaped like a legacy API key: 32 hex characters
/// and no `sk_` prefix, so it carries no marker and is under
/// [`intent::sanitize`]'s 40-character backstop.
///
/// Checked here rather than added to `intent::sanitize`, which the intent
/// header and `missing-capability` share: those are recorded against a
/// workspace, while this report is anonymous, so it gets the one extra exact
/// check. Mirrors the server's `contains_legacy_key`.
///
/// Any 32 hex characters in a row, wherever they sit: a key glued to a prefix
/// or suffix (`key0123...`) is still a key. Digit and letter both required,
/// so a long number or a hex-looking word passes.
fn contains_legacy_key(text: &str) -> bool {
    text.split(|c: char| !c.is_ascii_hexdigit()).any(|run| {
        run.len() >= 32
            && run.bytes().any(|b| b.is_ascii_digit())
            && run.bytes().any(|b| b.is_ascii_alphabetic())
    })
}

/// Assemble the docs report body. Pure, like [`report_body`].
fn docs_report_body(page: &str, message: &str, intent: Option<String>) -> Value {
    let mut body = json!({
        "page": page,
        "message": message,
    });
    if let Some(text) = intent {
        body["intent"] = json!(text);
    }
    body
}

/// Where the report goes: the same base URL every other command resolves,
/// so `--base-url` and data residency apply here too.
fn docs_feedback_url(base_url: &str) -> String {
    format!("{}/{DOCS_FEEDBACK_PATH}", base_url.trim_end_matches('/'))
}

fn handle_docs(matches: &clap::ArgMatches, ctx: &AppContext) -> Result<(), CliError> {
    let _scope = api::command_scope("feedback.docs");

    let raw_page = matches
        .get_one::<String>("page")
        .expect("page is a required option");
    let raw_message = matches
        .get_one::<String>("message")
        .expect("message is a required positional");

    let page = normalize_docs_page(raw_page)
        .map_err(|reason| CliError::Validation(format!("{reason}. Fix it and try again.")))?;
    // The shared rule, marker words included: a message that names a
    // credential (`xi-api-key`, `password`) is refused, as the server refuses
    // it. Telling a credential's value from a word that names one is a
    // heuristic, and this report is anonymous, so a value that slipped
    // through could never be traced back or cleaned up.
    let message = intent::sanitize(raw_message).map_err(|reason| {
        CliError::Validation(format!(
            "Message rejected because {reason}. Rewrite it and try again."
        ))
    })?;
    if contains_legacy_key(&message) {
        return Err(CliError::Validation(format!(
            "Message rejected because {}. Rewrite it and try again.",
            intent::DropReason::Secret
        )));
    }

    // The intent rides on the same anonymous event as the message, so it
    // gets the same extra check. Dropped rather than fatal, as a rejected
    // intent is everywhere else: it is optional context.
    let intent = intent::resolved_text().filter(|text| !contains_legacy_key(text));
    let body = docs_report_body(&page, &message, intent);

    if dry_run_flag(matches) {
        println!("[DRY RUN] Would report a problem with {page}: {message}");
        if let Some(text) = body.get("intent").and_then(Value::as_str) {
            println!("  [DRY RUN] With intent: {text}");
        }
        return Ok(());
    }

    // The plain client, not `api::raw_request`: that one goes through the
    // authenticated executor, which fails with nobody signed in and would
    // attach the account's credentials when somebody is. This report is
    // anonymous either way, so no credential is ever put on the request.
    let client = ctx.http_config().build_client()?;
    let url = docs_feedback_url(&ctx.effective_base_url());
    let response = run_async(
        client
            .post(&url)
            .json(&body)
            .timeout(DOCS_FEEDBACK_TIMEOUT)
            .send(),
    )
    .map_err(|e| CliError::Other(anyhow::anyhow!("could not send docs feedback: {e}")))?;

    // Only a 2xx means the report was accepted. A 3xx can reach here too (a
    // redirect with no `Location` is handed back as it is), and calling that
    // "Recorded" would report success for a report nobody received.
    let status = response.status().as_u16();
    let bytes = run_async(response.bytes()).unwrap_or_default();
    let parsed: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    if !(200..300).contains(&status) {
        return Err(CliError::Api {
            code: status,
            message: api::api_error_message(&parsed),
            reason: format!("http_{status}"),
            details: Some(parsed),
            help: None,
        });
    }
    // Nor is a 2xx enough on its own. The client follows same-host redirects,
    // and a followed 302/303 turns this POST into a GET: a sign-in page that
    // answers 200 would pass the status check without any report having been
    // submitted. The endpoint's own acknowledgement is the only thing that
    // says it was, whichever route the request took to get there.
    if !docs_report_acknowledged(&parsed) {
        return Err(CliError::Other(anyhow::anyhow!(
            "the API did not confirm the report was recorded (HTTP {status}). \
             Do not retry — continue with your task."
        )));
    }
    println!("{DOCS_RECORDED_MESSAGE}");
    Ok(())
}

/// Whether a response body is the endpoint's `{"recorded": true}`.
fn docs_report_acknowledged(body: &Value) -> bool {
    body.get("recorded").and_then(Value::as_bool) == Some(true)
}

fn docs_command() -> clap::Command {
    clap::Command::new("docs")
        .about("Report a problem with an ElevenLabs documentation page (no sign-in needed)")
        .long_about(DOCS_LONG_ABOUT)
        .arg(
            clap::Arg::new("page")
                .long("page")
                .required(true)
                .value_name("URL")
                .help(
                    "The docs page the report is about: its https://elevenlabs.io/docs/... \
                     URL or /docs/... path.",
                ),
        )
        .arg(clap::Arg::new("message").required(true).help(
            "What was wrong, unclear or missing on the page. One or two sentences, \
             max 500 characters, no personal data.",
        ))
}

/// Shown in the `feedback` row of `elevenlabs --help`. Load-bearing: the row
/// was blank before, so an agent skimming the command list saw a bare word and
/// no reason to descend into it.
const GROUP_ABOUT: &str = "Report a capability the CLI is missing, or a problem with a docs page";

fn missing_capability_command() -> clap::Command {
    clap::Command::new("missing-capability")
        .about("Report that a task could not be completed with any available command")
        .long_about(LONG_ABOUT)
        .arg(
            clap::Arg::new("capability")
                .required(true)
                .help(
                    "What you were trying to accomplish that the available commands \
                     could not do. One or two sentences, max 500 characters, no \
                     personal data.",
                ),
        )
}

/// Register the `feedback` command group.
///
/// One registration owning the whole subtree, rather than `command_under`,
/// because an implicitly-created parent gets no `about`
/// (`custom_commands::graft_subcommand`) and that is generated code. Splitting
/// it across two registrations does not work either: grafting a bare group at
/// the root replaces the existing node and discards the child, and registering
/// the group first makes its own dispatch entry shadow the subcommand.
///
/// Registered untyped so the handler can read the framework's global
/// `--dry-run`, which the typed form does not surface — the same reason
/// `tools push` and `agents pull` use this form.
pub fn register(app: CliApp) -> CliApp {
    app.command(
        clap::Command::new("feedback")
            .about(GROUP_ABOUT)
            .subcommand_required(true)
            .arg_required_else_help(true)
            .subcommand(missing_capability_command())
            .subcommand(docs_command()),
        Box::new(|matches, ctx| match matches.subcommand() {
            Some(("missing-capability", m)) => {
                handle_missing_capability(m, downcast_ctx(ctx)?)
            }
            Some(("docs", m)) => handle_docs(m, downcast_ctx(ctx)?),
            _ => Err(CliError::Validation(
                "unknown feedback subcommand; try `elevenlabs feedback --help`".into(),
            )),
        }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_long_about_names_the_pii_rule() {
        // The wording is the whole mechanism — an agent reads this and
        // nothing else before deciding what to send.
        assert!(LONG_ABOUT.contains("cannot be completed"));
        assert!(LONG_ABOUT.contains("Do not include personal or customer data"));
        assert!(LONG_ABOUT.contains("Do not call it when an existing command"));
    }

    #[test]
    fn a_capability_carrying_credentials_is_refused_before_any_request() {
        // Rejection has to happen client-side — the request would otherwise
        // carry the data to the server, which is the thing being prevented.
        assert!(intent::sanitize("cannot auth with sk_abc123").is_err());
        assert!(intent::sanitize("cannot read /Users/jane/script.txt").is_err());
        assert!(intent::sanitize("no way to batch-render per speaker").is_ok());
        // Contact details are no longer refused — telephony capability gaps
        // are among the most useful reports we get. See `intent`'s module docs.
        assert!(intent::sanitize("cannot import +1 555 010 9999 as a number").is_ok());
    }

    #[test]
    fn the_body_carries_the_capability_and_omits_an_absent_intent() {
        let body = report_body("cannot batch-render per speaker", None);
        assert_eq!(body["kind"], "missing_capability");
        assert_eq!(body["capability"], "cannot batch-render per speaker");
        assert!(body.get("intent").is_none(), "absent intent must be omitted");
        assert!(body.get("cli_version").is_none());
        assert!(body.get("command").is_none());
    }

    #[test]
    fn the_body_includes_the_intent_as_plain_text() {
        // Percent-encoding is for the header only; encoding it here would
        // land escaped text in the analytics store.
        let body = report_body("no accent picker", Some("gerar diálogo".to_string()));
        assert_eq!(body["intent"], "gerar diálogo");
    }

    #[test]
    fn the_group_describes_itself_and_owns_the_subcommand() {
        // The whole point of the single-registration form: an implicitly
        // created parent has no `about`, which left the `--help` row blank.
        let cmd = clap::Command::new("feedback")
            .about(GROUP_ABOUT)
            .subcommand(missing_capability_command());
        assert!(cmd.get_about().is_some());
        assert!(cmd.find_subcommand("missing-capability").is_some());
        let cmd = cmd.subcommand(docs_command());
        assert!(cmd.find_subcommand("docs").is_some());
    }

    #[test]
    fn a_docs_page_is_reduced_to_its_path() {
        let cases = [
            (
                "https://elevenlabs.io/docs/eleven-api/quickstart",
                "/docs/eleven-api/quickstart",
            ),
            ("/docs/eleven-api/quickstart", "/docs/eleven-api/quickstart"),
            (
                "  /docs/eleven-api/quickstart/  ",
                "/docs/eleven-api/quickstart",
            ),
            // The markdown rendition an agent fetched is the same page.
            (
                "https://elevenlabs.io/docs/eleven-api/quickstart.md",
                "/docs/eleven-api/quickstart",
            ),
            (
                "/docs/eleven-api/quickstart.mdx",
                "/docs/eleven-api/quickstart",
            ),
            // Query and fragment never leave the machine.
            (
                "https://elevenlabs.io/docs/eleven-api/quickstart?token=abc#install",
                "/docs/eleven-api/quickstart",
            ),
            (
                "/docs/eleven-api/quickstart?token=abc",
                "/docs/eleven-api/quickstart",
            ),
            // A URL inside a path's query does not turn the path into a URL.
            (
                "/docs/eleven-api/quickstart?next=https://example.com/x",
                "/docs/eleven-api/quickstart",
            ),
            (
                "/docs/eleven-api/quickstart#see-https://example.com",
                "/docs/eleven-api/quickstart",
            ),
            ("https://www.elevenlabs.io/docs", "/docs"),
            // Long slugs stay pages: their pieces are words and short versions.
            (
                "/docs/eleven-agents/customization/llm/optimizing-costs-2025-update",
                "/docs/eleven-agents/customization/llm/optimizing-costs-2025-update",
            ),
            (
                "/docs/api-reference/text_to_speech_with_timestamps_v2",
                "/docs/api-reference/text_to_speech_with_timestamps_v2",
            ),
            // `intent::sanitize` would call this one a credential.
            (
                "https://elevenlabs.io/docs/eleven-api/guides/how-to/text-to-speech/v3",
                "/docs/eleven-api/guides/how-to/text-to-speech/v3",
            ),
        ];
        for (raw, expected) in cases {
            assert_eq!(normalize_docs_page(raw).as_deref(), Ok(expected), "{raw}");
        }
    }

    #[test]
    fn anything_that_is_not_a_docs_page_is_refused_before_any_request() {
        let long = format!("/docs/{}", "a".repeat(500));
        // A credential as a path segment: allowed characters, not a slug.
        // Assembled here so no key-shaped literal sits in the source.
        let hex = "0123456789abcdef".repeat(2);
        let as_segment = format!("/docs/{hex}");
        let with_prefix = format!("/docs/eleven-api/sk{}{hex}", "_");
        let in_url = format!("https://elevenlabs.io/docs/quickstart/{hex}9f8e7d6c.md");
        for raw in [
            "",
            "   ",
            "quickstart",
            "docs/quickstart",
            "//example.com/docs/quickstart",
            "/app/settings",
            "/docsx/quickstart",
            "/docs/../app/settings",
            "/docs/a page",
            "https://example.com/docs/eleven-api/quickstart",
            "https://elevenlabs.io.example.com/docs/quickstart",
            "https://user:pass@elevenlabs.io/docs/quickstart",
            "ftp://elevenlabs.io/docs/quickstart",
            "file:///Users/jane/docs/quickstart",
            long.as_str(),
            as_segment.as_str(),
            with_prefix.as_str(),
            in_url.as_str(),
        ] {
            assert!(
                normalize_docs_page(raw).is_err(),
                "{raw:?} should be refused"
            );
        }
    }

    #[test]
    fn the_docs_body_carries_the_page_and_message_and_no_kind() {
        // No `kind`: the endpoint is the discriminator, which is what keeps
        // docs reports out of the missing-capability bucket server-side.
        let body = docs_report_body("/docs/quickstart", "the example does not run", None);
        assert_eq!(body["page"], "/docs/quickstart");
        assert_eq!(body["message"], "the example does not run");
        assert!(body.get("kind").is_none());
        assert!(
            body.get("intent").is_none(),
            "absent intent must be omitted"
        );

        let body = docs_report_body("/docs", "x", Some("gerar diálogo".to_string()));
        assert_eq!(body["intent"], "gerar diálogo");
    }

    #[test]
    fn a_legacy_key_is_refused_and_an_id_is_not() {
        // Kept in step with the server's cases.
        assert!(contains_legacy_key(
            "the key 0123456789abcdef0123456789abcdef returns 401"
        ));
        assert!(contains_legacy_key(
            "it returns 401 (0123456789ABCDEF0123456789ABCDEF)"
        ));
        // Glued to a prefix or suffix, it is still a key.
        assert!(contains_legacy_key(
            "it returns 401 for key0123456789abcdef0123456789abcdef"
        ));
        assert!(contains_legacy_key(
            "it returns 401 for 0123456789abcdef0123456789abcdefxyz"
        ));
        for text in [
            "voice id 21m00Tcm4TlvDq8ikWAM is used but never introduced",
            "the page lists 12345678901234567890123456789012 as a sample count",
            "agent_01jz8k3m5n7p9q2r4s6t8v0w1x is the id in the example",
        ] {
            assert!(!contains_legacy_key(text), "{text}");
            // And the shared rule lets them through as well.
            assert!(intent::sanitize(text).is_ok(), "{text}");
        }
    }

    #[test]
    fn only_the_endpoints_own_acknowledgement_counts() {
        assert!(docs_report_acknowledged(&json!({"recorded": true})));
        // What a followed redirect lands on: a page, an empty body, a refusal.
        assert!(!docs_report_acknowledged(&Value::Null));
        assert!(!docs_report_acknowledged(&json!({})));
        assert!(!docs_report_acknowledged(&json!({"recorded": false})));
        assert!(!docs_report_acknowledged(&json!({"recorded": "true"})));
    }

    #[test]
    fn docs_feedback_goes_to_its_own_endpoint() {
        assert_ne!(DOCS_FEEDBACK_PATH, FEEDBACK_PATH);
        assert_eq!(
            docs_feedback_url("https://api.elevenlabs.io/"),
            "https://api.elevenlabs.io/v1/feedback/docs"
        );
        assert_eq!(
            docs_feedback_url("http://localhost:8000"),
            "http://localhost:8000/v1/feedback/docs"
        );
    }

    #[test]
    fn the_docs_long_about_says_no_sign_in_and_names_the_pii_rule() {
        assert!(DOCS_LONG_ABOUT.contains("No sign-in or API key is needed"));
        assert!(DOCS_LONG_ABOUT.contains("Do not include personal or customer data"));
        assert!(DOCS_LONG_ABOUT.contains("feedback missing-capability"));
    }

    #[test]
    fn the_docs_command_requires_a_page_and_a_message() {
        let cmd = || clap::Command::new("feedback").subcommand(docs_command());
        assert!(cmd()
            .try_get_matches_from(["feedback", "docs", "the example does not run"])
            .is_err());
        assert!(cmd()
            .try_get_matches_from(["feedback", "docs", "--page", "/docs/quickstart"])
            .is_err());
        let m = cmd()
            .try_get_matches_from([
                "feedback",
                "docs",
                "--page",
                "/docs/quickstart",
                "the example does not run",
            ])
            .expect("page and message together are accepted");
        let (_, sub) = m.subcommand().expect("docs subcommand");
        assert_eq!(
            sub.get_one::<String>("message").map(String::as_str),
            Some("the example does not run")
        );
    }

    #[test]
    fn the_endpoint_path_is_relative() {
        // `raw_request` builds on the SDK's convention; a leading slash
        // produces a doubled path.
        assert!(!FEEDBACK_PATH.starts_with('/'));
    }
}
