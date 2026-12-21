//! ElevenLabs "agents-as-code" workflow — hand-written custom commands
//! layered on top of the Fern-generated CLI.
//!
//! This module tree ports the bespoke workflow from the v0 (TypeScript)
//! CLI: local project files (`agents.json`/`tools.json`/`tests.json` +
//! `*_configs/` dirs) plus push/pull/verify/branch tooling that the raw
//! generated API commands do not provide.
//!
//! Everything here is protected from regeneration via `.fernignore`.
//! Each submodule exposes `register(app) -> CliApp`, and [`register`]
//! composes them. New top-level groups (`agents`, `tools`, `tests`) are
//! distinct from the generated `conversational-ai agents …` commands.

use fern_cli_sdk::app::CliApp;
use fern_cli_sdk::auth::PkceLoginFlow;

mod agents;
mod api;
mod components;
mod config_format;
mod diagram;
mod feedback;
mod flows_wait;
mod graph;
mod intent;
mod mermaid;
mod migrate;
mod oauth_region;
mod onboard;
mod platform;
mod project;
mod residency;
mod say;
mod settings;
mod skills;
mod skills_copy;
mod telemetry;
mod templates;
mod tests;
mod tool_diagram;
mod tools;
mod util;
mod verify;
mod version_state;

/// Point the generated login flow at the configured data-residency region;
/// see [`oauth_region`].
pub fn regional_login(flow: PkceLoginFlow) -> PkceLoginFlow {
    oauth_region::regional_login(flow)
}

/// Register every custom command group on the CLI app builder.
pub fn register(app: CliApp) -> CliApp {
    // First: `intent::register` resolves the agent-supplied intent from argv
    // and the environment, which has to happen before `CliApp::run` parses
    // anything (see that module's docs).
    let app = intent::register(app);
    // Also before `run`: the platform tags go into the User-Agent suffix env
    // var, which the generated commands read when their client is built.
    let app = telemetry::register(app);
    let app = onboard::register(app);
    let app = migrate::register(app);
    let app = agents::register(app);
    let app = templates::register(app);
    let app = diagram::register(app);
    let app = graph::register(app);
    let app = tools::register(app);
    let app = tool_diagram::register(app);
    let app = tests::register(app);
    let app = residency::register(app);
    let app = feedback::register(app);
    let app = say::register(app);
    let app = flows_wait::register(app);
    // Shadows the framework's built-in; see that module's docs.
    let app = skills::register(app);
    components::register(app)
}
