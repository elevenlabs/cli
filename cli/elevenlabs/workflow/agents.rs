//! The `agents` command group: init/add/status/push/pull/widget/test.
//! Ports v0's `src/agents/`.
//!
//! These are the config-oriented verbs the raw API doesn't provide. The
//! primitives (`create`/`get`/`list`/`update`/`delete`/`run_tests`, and the
//! `branches` subgroup) come from the generated API commands in the same
//! `agents` group, so the workflow deliberately does not redefine them.
//! The `agents templates` subgroup is registered from [`super::templates`].

use std::path::{Path, PathBuf};
use std::time::Duration;

use clap::{Args as _, FromArgMatches as _};
use fern_cli_sdk::app::CliApp;
use fern_cli_sdk::error::CliError;
use fern_cli_sdk::openapi::AppContext;
use serde_json::{json, Value};

use super::config_format::{is_literal_key, ConfigFormat, FORMAT_NAMES};
use super::util::{
    downcast_ctx, dry_run_flag, format_utc, opt_string, plan_pull_action, PullAction,
};
use super::version_state::{state_branch, VersionState};
use super::{api, project, settings, templates, verify};

/// Register the `agents` command group.
pub fn register(app: CliApp) -> CliApp {
    app.command_under_typed_with(
        &["agents"],
        clap::Command::new("init").about("Initialize a new agent management project"),
        handle_init,
    )
    // Non-typed, like push/pull, so it can read the global `--dry-run` flag.
    .command_under(
        &["agents"],
        AddArgs::augment_args(
            clap::Command::new("add")
                .about("Add a new agent: create config, upload to ElevenLabs, and save its ID"),
        ),
        Box::new(|matches, ctx| {
            let args = AddArgs::from_arg_matches(matches)
                .map_err(|e| CliError::Validation(e.to_string()))?;
            handle_add(args, dry_run_flag(matches), downcast_ctx(ctx)?)
        }),
    )
    .command_under_typed_with(
        &["agents"],
        clap::Command::new("status").about("Show the status of configured agents"),
        handle_status,
    )
    // push/pull use the non-typed API so they can read the framework's
    // global `--dry-run` flag (which would collide with a typed field).
    .command_under(
        &["agents"],
        push_command(),
        Box::new(|matches, ctx| handle_push(matches, downcast_ctx(ctx)?)),
    )
    .command_under(
        &["agents"],
        pull_command(),
        Box::new(|matches, ctx| handle_pull(matches, downcast_ctx(ctx)?)),
    )
    // Nested under the generated `agents widget` subgroup rather than
    // replacing it: `widget get` (config) and `widget avatar` are API
    // commands, and a custom leaf named `widget` would shadow the whole group.
    .command_under_typed_with(
        &["agents", "widget"],
        clap::Command::new("embed").about("Print an embeddable HTML widget snippet for an agent"),
        handle_widget,
    )
    .command_under_typed_with(
        &["agents"],
        clap::Command::new("test").about("Run the tests attached to an agent"),
        handle_test,
    )
}

// ── Shared helpers ──────────────────────────────────────────────────

/// Load `agents.json`, erroring with v0's "run init first" hint when it
/// is missing.
pub(super) fn require_agents() -> Result<project::AgentsConfig, CliError> {
    if !Path::new(project::AGENTS_FILE).exists() {
        return Err(CliError::Validation(
            "agents.json not found. Run 'elevenlabs agents init' first.".to_string(),
        ));
    }
    project::load_agents()
}

/// Read an agent's display name from its config file. Ports v0's
/// `getAgentName` (Unknown when unreadable, Unnamed when nameless).
pub(super) fn agent_display_name(config_path: &str) -> String {
    match project::read_value_in_project(config_path) {
        Ok(value) => value
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or("Unnamed Agent")
            .to_string(),
        Err(_) => "Unknown Agent".to_string(),
    }
}

/// Find an agent in `agents.json` by ID, falling back to the display name in
/// its config file.
///
/// ID first so existing scripts keep resolving identically. `init`'s
/// next-steps tell users to pass the name they just created, and an agent ID
/// is not something anyone has to hand at that point.
pub(super) fn find_agent<'a>(
    config: &'a project::AgentsConfig,
    key: &str,
) -> Option<&'a project::AgentDefinition> {
    config
        .agents
        .iter()
        .find(|a| a.id.as_deref() == Some(key))
        .or_else(|| {
            config
                .agents
                .iter()
                .find(|a| agent_display_name(&a.config) == key)
        })
}

/// One config file registered in `agents.json`: an agent's main config, or
/// one of its registered branches.
pub(super) struct AgentConfigEntry {
    /// The agent's display name, plus the branch for a branch config.
    pub(super) title: String,
    pub(super) config_path: String,
    pub(super) agent_id: Option<String>,
    /// The branch ID: the registered branch's, or for the main config the
    /// `branch_id` agents.json recorded for it, if any.
    pub(super) branch_id: Option<String>,
    /// Set for a registered branch: its name in agents.json.
    pub(super) branch_name: Option<String>,
}

/// Every config in `agents.json`: each agent in file order, followed by its
/// registered branches by name. Both orders are stable.
pub(super) fn config_entries(registry: &project::AgentsConfig) -> Vec<AgentConfigEntry> {
    let mut entries = Vec::new();
    for agent in &registry.agents {
        let name = agent_display_name(&agent.config);
        entries.push(AgentConfigEntry {
            title: name.clone(),
            config_path: agent.config.clone(),
            agent_id: agent.id.clone(),
            branch_id: agent.branch_id.clone(),
            branch_name: None,
        });
        for (branch, def) in agent.branches.iter().flatten() {
            entries.push(AgentConfigEntry {
                title: format!("{name} (branch '{branch}')"),
                config_path: def.config.clone(),
                agent_id: agent.id.clone(),
                branch_id: Some(def.branch_id.clone()),
                branch_name: Some(branch.clone()),
            });
        }
    }
    entries
}

// ── init ────────────────────────────────────────────────────────────

#[derive(clap::Args)]
struct InitArgs {
    /// Path to initialize the project in.
    #[arg(default_value = ".")]
    path: String,
    /// Override existing files and recreate config dirs from scratch.
    #[arg(long)]
    r#override: bool,
    /// Skip the confirmation prompt shown for --override.
    #[arg(long)]
    yes: bool,
}

/// Contents of the .gitignore written by `init`.
///
/// Only .env is ignored. The config directories are deliberately left tracked:
/// committing them is the entire point of managing agents as code, and ignoring
/// them fails silently rather than loudly — agents.json is tracked while the
/// configs it references are not, so a fresh clone gets an index pointing at
/// files that do not exist. Secrets belong in .env or in workspace secrets,
/// which pulled configs reference by locator rather than by value.
const GITIGNORE_BODY: &str =
    "# Credentials — never commit these. Use .env.example as the tracked template.\n.env\n\
     # What this checkout last pulled or pushed — differs per checkout.\n.elevenlabs/\n";

fn handle_init(args: InitArgs, _ctx: &AppContext) -> Result<(), CliError> {
    let _scope = api::command_scope("agents.init");
    let root = PathBuf::from(&args.path);
    let abs = std::env::current_dir()
        .map(|cwd| cwd.join(&root))
        .unwrap_or_else(|_| root.clone());
    println!("Initializing project in {}", abs.display());
    if args.r#override {
        // --override recursively deletes the config directories, so confirm
        // first. A non-interactive run declines, which keeps an agent or a
        // script from wiping a directory it was merely pointed at.
        // On stderr with the prompt itself: a caller redirecting stdout would
        // otherwise be asked to confirm a destructive action with no visible
        // explanation of what it destroys.
        eprintln!("⚠ Override mode: existing files will be overwritten");
        eprintln!(
            "   This deletes {}/, {}/ and {}/ under {} and their contents.",
            project::AGENT_CONFIGS_DIR,
            project::TOOL_CONFIGS_DIR,
            project::TEST_CONFIGS_DIR,
            abs.display()
        );
        if !args.yes && !project::prompt_confirm("Continue?")? {
            println!("Initialization cancelled");
            return Ok(());
        }
    }

    std::fs::create_dir_all(&root).map_err(io_err("create project directory", &root))?;

    init_index_file(
        &root.join(project::AGENTS_FILE),
        project::AGENTS_FILE,
        args.r#override,
        &project::AgentsConfig::default(),
    )?;
    init_index_file(
        &root.join(project::TOOLS_FILE),
        project::TOOLS_FILE,
        args.r#override,
        &project::ToolsConfig::default(),
    )?;
    init_index_file(
        &root.join(project::TESTS_FILE),
        project::TESTS_FILE,
        args.r#override,
        &project::TestsConfig::default(),
    )?;

    for dir in [
        project::AGENT_CONFIGS_DIR,
        project::TOOL_CONFIGS_DIR,
        project::TEST_CONFIGS_DIR,
    ] {
        let dir_path = root.join(dir);
        let existed = dir_path.exists();
        if args.r#override && existed {
            std::fs::remove_dir_all(&dir_path).map_err(io_err("remove directory", &dir_path))?;
        }
        std::fs::create_dir_all(&dir_path).map_err(io_err("create directory", &dir_path))?;
        if !args.r#override && existed {
            println!("Created directory: {dir} (already existed)");
        } else {
            println!("Created directory: {dir}");
        }
    }

    let gitignore_path = root.join(".gitignore");
    if !args.r#override && gitignore_path.exists() {
        println!(".gitignore already exists (skipped)");
    } else {
        std::fs::write(&gitignore_path, GITIGNORE_BODY)
            .map_err(io_err("write .gitignore", &gitignore_path))?;
        println!("Created .gitignore");
    }

    let env_path = root.join(".env.example");
    if !args.r#override && env_path.exists() {
        println!(".env.example already exists (skipped)");
    } else {
        std::fs::write(
            &env_path,
            "# ElevenLabs API Key\nELEVENLABS_API_KEY=your_api_key_here\n",
        )
        .map_err(io_err("write .env.example", &env_path))?;
        println!("Created .env.example");
    }

    print_next_steps();
    Ok(())
}

fn init_index_file<T: serde::Serialize>(
    path: &Path,
    name: &str,
    overwrite: bool,
    default: &T,
) -> Result<(), CliError> {
    if !overwrite && path.exists() {
        println!("{name} already exists (skipped)");
    } else {
        project::write_json(path, default)?;
        println!("Created {name}");
    }
    Ok(())
}

/// The next-steps text printed after `init`.
///
/// A const rather than a series of `println!`s so a test can assert every
/// command in it is one the CLI actually accepts. Two of these used to fail:
/// a tool name with a space is rejected by the API's
/// `^[a-zA-Z0-9_-]{1,64}$` pattern, and `agents test` takes an agent, not a
/// display name in quotes. Copying them from here is the first thing a new
/// user does, so they have to work verbatim.
const NEXT_STEPS: &str = "\nProject initialized successfully!\n\
     Next steps:\n\
     1. Set your ElevenLabs API key: export ELEVENLABS_API_KEY=xi-...\n\
     \u{20}\u{20} (or copy .env.example to .env and put it there)\n\
     2. Create an agent: elevenlabs agents add my-agent --template default\n\
     3. Create tools: elevenlabs tools add my-webhook --type webhook\n\
     4. Create tests: elevenlabs tests add my-test --template basic-llm\n\
     5. Push to ElevenLabs: elevenlabs agents push && elevenlabs tools push && elevenlabs tests push\n\
     6. Run tests: elevenlabs agents test my-agent\n\
     \u{20}\u{20} (first add {\"test_id\": \"<id from tests.json>\"} to the agent config's\n\
     \u{20}\u{20}  platform_settings.testing.attached_tests, then push again)\n\
     \nBranch workflow (CI/CD):\n\
     \u{20} Pull all branches: elevenlabs agents pull --all --all-branches\n\
     \u{20} Push all (main + branches): elevenlabs agents push";

fn print_next_steps() {
    println!("{NEXT_STEPS}");
}

/// Build a closure that maps an [`std::io::Error`] into a [`CliError`]
/// with a consistent, contextual message.
fn io_err(action: &str, path: &Path) -> impl FnOnce(std::io::Error) -> CliError {
    let action = action.to_string();
    let path = path.display().to_string();
    move |e| CliError::Other(anyhow::anyhow!("Could not {action} {path}: {e}"))
}

// ── add ─────────────────────────────────────────────────────────────

#[derive(clap::Args)]
struct AddArgs {
    /// Name of the agent to create.
    name: Option<String>,
    /// Custom output path for the config file.
    #[arg(long = "output-path")]
    output_path: Option<String>,
    /// Template to use (default, minimal, voice-only, text-only,
    /// customer-service, assistant).
    #[arg(long)]
    template: Option<String>,
    /// Create the agent from an existing config file.
    #[arg(long = "from-file")]
    from_file: Option<String>,
    /// Format of the generated config file. Defaults to the format of
    /// --from-file, else json. With --output-path, its extension decides.
    #[arg(long = "config-format", value_parser = FORMAT_NAMES, conflicts_with = "output_path")]
    config_format: Option<String>,
}

fn handle_add(args: AddArgs, dry_run: bool, ctx: &AppContext) -> Result<(), CliError> {
    let _scope = api::command_scope("agents.add");
    if args.from_file.is_some() && args.template.is_some() {
        return Err(CliError::Validation(
            "Cannot use both --from-file and --template options together".to_string(),
        ));
    }
    if args.name.is_none() && args.from_file.is_none() {
        return Err(CliError::Validation(
            "Agent name is required in non-interactive mode".to_string(),
        ));
    }

    let mut registry = require_agents()?;

    // Build the agent config (from a file, or from a template).
    let (agent_config, agent_name): (Value, String) = if let Some(from_file) = &args.from_file {
        println!("Loading agent config from '{from_file}'...");
        let mut cfg = project::read_value(Path::new(from_file)).map_err(|e| {
            CliError::Validation(format!("Error reading config file '{from_file}': {e}"))
        })?;
        let name = args
            .name
            .clone()
            .or_else(|| cfg.get("name").and_then(Value::as_str).map(String::from))
            .ok_or_else(|| {
                CliError::Validation(
                    "Config file has no 'name' and no name was provided".to_string(),
                )
            })?;
        // An explicitly-provided name overrides the file's name.
        if args.name.is_some() {
            cfg["name"] = json!(name);
        }
        println!("Loaded config for agent: {name}");
        (cfg, name)
    } else {
        let name = args.name.clone().ok_or_else(|| {
            CliError::Validation("Agent name is required when using templates".to_string())
        })?;
        let template_type = args
            .template
            .clone()
            .unwrap_or_else(|| "default".to_string());
        let cfg = templates::template_by_name(&name, &template_type)?;
        (cfg, name)
    };

    // Resolve the on-disk config path (custom or generated from the name).
    let config_path = match &args.output_path {
        Some(path) => path.clone(),
        None => {
            let format = args
                .config_format
                .as_deref()
                .and_then(ConfigFormat::from_name)
                .or_else(|| {
                    args.from_file
                        .as_deref()
                        .map(|f| ConfigFormat::from_path(Path::new(f)))
                })
                .unwrap_or(ConfigFormat::Json);
            project::generate_unique_filename(
                project::AGENT_CONFIGS_DIR,
                &agent_name,
                format.extension(),
            )
            .display()
            .to_string()
        }
    };
    // Render before creating: a config the format can't hold (TOML needs an
    // object at the top) would otherwise leave a remote agent with no file.
    ConfigFormat::from_path(Path::new(&config_path)).render(&agent_config)?;

    if dry_run {
        println!("[DRY RUN] Would create agent: {agent_name}");
        println!("  [DRY RUN] Would write {config_path} and add it to agents.json");
        return Ok(());
    }

    // Create in ElevenLabs first to obtain an ID.
    println!("Creating agent '{agent_name}' in ElevenLabs...");
    let agent_id = api::create_agent(ctx, &agent_config)?;
    println!("Created agent in ElevenLabs with ID: {agent_id}");

    project::write_config_in_project(&config_path, &agent_config)?;
    match &args.from_file {
        Some(from_file) => println!("Created config file: {config_path} (from: {from_file})"),
        None => println!(
            "Created config file: {config_path} (template: {})",
            args.template.as_deref().unwrap_or("default")
        ),
    }

    let mut state = VersionState::load(&registry);
    registry.agents.push(project::AgentDefinition {
        config: config_path.clone(),
        id: Some(agent_id.clone()),
        branch_id: None,
        version_id: None,
        branches: None,
    });
    project::save_agents(&registry)?;
    tag_new_agent(ctx, &agent_name, &agent_id, &agent_config, &mut state);
    state.save_or_warn();
    println!("Added agent '{agent_name}' to agents.json");
    println!(
        "Edit {config_path} to customize your agent, then run 'elevenlabs agents push' to update"
    );
    Ok(())
}

// ── status ──────────────────────────────────────────────────────────

#[derive(clap::Args)]
struct NoArgs {}

fn handle_status(_args: NoArgs, _ctx: &AppContext) -> Result<(), CliError> {
    let _scope = api::command_scope("agents.status");
    let config = require_agents()?;
    if config.agents.is_empty() {
        println!("No agents configured");
        return Ok(());
    }
    let state = VersionState::load(&config);
    println!("Agent Status:");
    println!("{}", "=".repeat(50));
    for agent in &config.agents {
        println!("\n{}", agent_display_name(&agent.config));
        println!("   Config: {}", agent.config);
        println!(
            "   Agent ID: {}",
            agent.id.as_deref().unwrap_or("Not created yet")
        );
        if let Some(branch_id) = &agent.branch_id {
            println!("   Branch ID: {branch_id}");
        }
        // The version this checkout last pulled or pushed, not a live lookup.
        if let Some(version_id) = agent.id.as_deref().and_then(|id| state.get(id, None)) {
            println!("   Version ID: {version_id}");
        }
        let config_path = Path::new(&agent.config);
        if !config_path.exists() {
            println!("   Status: Config file not found");
        } else {
            match project::read_value(config_path) {
                Ok(_) if agent.id.is_some() => println!("   Status: Created (use push to update)"),
                Ok(_) => println!("   Status: Not pushed yet"),
                Err(e) => println!("   Status: Config error: {e}"),
            }
        }
    }
    Ok(())
}

// ── widget ──────────────────────────────────────────────────────────

#[derive(clap::Args)]
struct WidgetArgs {
    /// The agent ID to generate a widget for.
    agent_id: String,
}

fn handle_widget(args: WidgetArgs, _ctx: &AppContext) -> Result<(), CliError> {
    let _scope = api::command_scope("agents.widget");
    let config = require_agents()?;
    let agent = config
        .agents
        .iter()
        .find(|a| a.id.as_deref() == Some(args.agent_id.as_str()))
        .ok_or_else(|| {
            CliError::Validation(format!(
                "Agent with ID '{}' not found in configuration",
                args.agent_id
            ))
        })?;

    let residency = settings::read_residency();
    let mut html = format!("<elevenlabs-convai agent-id=\"{}\"", args.agent_id);
    // Isolated regions need the server-location attribute; global/us don't.
    if residency != "global" && residency != "us" {
        html.push_str(&format!(" server-location=\"{residency}\""));
    }
    html.push_str(
        "></elevenlabs-convai>\n<script src=\"https://unpkg.com/@elevenlabs/convai-widget-embed\" \
         async type=\"text/javascript\"></script>",
    );

    let name = agent_display_name(&agent.config);
    println!("HTML Widget for agent '{name}' (residency: {residency}):");
    println!("{}", "=".repeat(60));
    println!("{html}");
    println!("{}", "=".repeat(60));
    println!("Agent ID: {}", args.agent_id);
    Ok(())
}

// ── test ────────────────────────────────────────────────────────────

#[derive(clap::Args)]
struct TestArgs {
    /// The agent ID or name whose attached tests to run.
    agent: String,
}

fn handle_test(args: TestArgs, ctx: &AppContext) -> Result<(), CliError> {
    let _scope = api::command_scope("agents.test");
    let config = require_agents()?;
    let agent = find_agent(&config, &args.agent).ok_or_else(|| {
        CliError::Validation(format!(
            "No agent with ID or name '{}' in agents.json",
            args.agent
        ))
    })?;

    let config_path = Path::new(&agent.config);
    if !config_path.exists() {
        let name = agent_display_name(&agent.config);
        return Err(CliError::Validation(format!(
            "Config file not found for agent '{name}': {}",
            agent.config
        )));
    }
    let agent_config = project::read_value(config_path)?;
    let agent_name = agent_config
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or("Unnamed Agent")
        .to_string();

    let test_ids: Vec<String> = agent_config
        .get("platform_settings")
        .and_then(|p| p.get("testing"))
        .and_then(|t| t.get("attached_tests"))
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(|t| t.get("test_id").and_then(Value::as_str).map(String::from))
                .collect()
        })
        .unwrap_or_default();

    if test_ids.is_empty() {
        return Err(CliError::Validation(format!(
            "No tests attached to agent '{agent_name}'. Add tests to the agent's testing configuration."
        )));
    }

    println!(
        "Running {} test(s) for agent '{agent_name}'...",
        test_ids.len()
    );
    println!();

    // Send the resolved id, not `args.agent` — that may be a display name now
    // that this command accepts either, and the API only knows ids.
    let agent_id = agent.id.as_deref().ok_or_else(|| {
        CliError::Validation(format!(
            "Agent '{agent_name}' has no id in agents.json. Run 'elevenlabs agents push' first."
        ))
    })?;
    let invocation = api::run_tests_on_agent(ctx, agent_id, &test_ids, None)?;
    let invocation_id = invocation
        .get("id")
        .and_then(Value::as_str)
        .ok_or_else(|| {
            CliError::Other(anyhow::anyhow!(
                "Test invocation response did not contain an id: {invocation}"
            ))
        })?
        .to_string();
    println!("Test invocation started (ID: {invocation_id})");
    println!("Waiting for tests to complete...");
    println!();

    // Poll every 5s, up to 5 minutes (60 attempts).
    const MAX_ATTEMPTS: u32 = 60;
    for _ in 0..MAX_ATTEMPTS {
        std::thread::sleep(Duration::from_secs(5));
        let status = api::get_test_invocation(ctx, &invocation_id)?;
        let test_runs = status
            .get("test_runs")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let all_complete = !test_runs.is_empty()
            && test_runs.iter().all(|run| {
                matches!(
                    run.get("status").and_then(Value::as_str),
                    Some("passed") | Some("failed")
                )
            });
        if !all_complete {
            continue;
        }

        println!("Test Results:");
        println!("{}", "=".repeat(50));
        let (mut passed, mut failed) = (0u32, 0u32);
        for run in &test_runs {
            let status = run.get("status").and_then(Value::as_str).unwrap_or("");
            let mark = if status == "passed" { "✓" } else { "✗" };
            let name = run
                .get("test_name")
                .and_then(Value::as_str)
                .or_else(|| run.get("test_id").and_then(Value::as_str))
                .unwrap_or("Unknown");
            println!("{mark} {name}: {status}");
            if status == "passed" {
                passed += 1;
            } else {
                failed += 1;
            }
        }
        println!("{}", "=".repeat(50));
        println!(
            "Total: {} | Passed: {passed} | Failed: {failed}",
            test_runs.len()
        );
        if failed > 0 {
            std::process::exit(1);
        }
        return Ok(());
    }

    eprintln!("Tests did not complete within the timeout period.");
    std::process::exit(1);
}

// ── push ────────────────────────────────────────────────────────────

fn push_command() -> clap::Command {
    clap::Command::new("push")
        .about("Push local agent configs to ElevenLabs")
        .arg(
            clap::Arg::new("agent")
                .long("agent")
                .help("Push only the agent with this ID"),
        )
        .arg(
            clap::Arg::new("branch")
                .long("branch")
                .help("Push to a specific branch (name or agtbrch_ id)"),
        )
        .arg(
            clap::Arg::new("version-description")
                .long("version-description")
                .help("Version description recorded with the update"),
        )
        .arg(
            clap::Arg::new("force")
                .long("force")
                .action(clap::ArgAction::SetTrue)
                .help(
                    "Push without checking whether the agent was changed outside the CLI \
                     (on the dashboard, for instance), overwriting any such change",
                ),
        )
}

/// The live version of an agent, or of one of its branches, that a push would
/// replace.
struct LiveVersion {
    id: String,
    description: String,
    committed_secs: Option<i64>,
}

/// How the live version relates to what the CLI last put there.
enum Remote {
    /// It is the version this checkout last pulled or pushed.
    InSync,
    /// Another CLI push made it: a teammate's, or CI's. The configs in git are
    /// the source of truth for those, so pushing over one loses nothing that
    /// isn't in git already.
    PushedByCli,
    /// It was made outside the CLI, on the dashboard for instance.
    ChangedElsewhere(LiveVersion),
}

/// Look up the live version of an agent (of a branch, with `branch_id`) and
/// work out whether a push would overwrite a change made outside the CLI.
///
/// The version this checkout last synced (in `state`) is only a shortcut: a
/// CI job starts with none, so the answer there rests on the tag the CLI
/// leaves in the description of every version it pushes. `known_main` is the
/// agent's main branch as `agents.json` has it, for when the API does not say.
fn check_remote(
    ctx: &AppContext,
    agent_id: &str,
    branch_id: Option<&str>,
    state: &VersionState,
    known_main: Option<&str>,
) -> Result<Remote, CliError> {
    let live = api::get_agent(ctx, agent_id, branch_id)?;
    let Some(version_id) = live.get("version_id").and_then(Value::as_str) else {
        return Err(CliError::Validation(
            "the API did not say which version is live".to_string(),
        ));
    };
    let main = live
        .get("main_branch_id")
        .and_then(Value::as_str)
        .or(known_main);
    if state.get(agent_id, state_branch(branch_id, main)) == Some(version_id) {
        return Ok(Remote::InSync);
    }
    let meta = api::get_agent_version(ctx, agent_id, version_id)?;
    let description = meta
        .get("version_description")
        .and_then(Value::as_str)
        .unwrap_or_default();
    if api::is_cli_version(description) {
        return Ok(Remote::PushedByCli);
    }
    Ok(Remote::ChangedElsewhere(LiveVersion {
        id: version_id.to_string(),
        description: description.to_string(),
        committed_secs: meta.get("time_committed_secs").and_then(Value::as_i64),
    }))
}

/// Whether a push may replace the live version. Says why when it may not,
/// including when the lookup itself failed: a check that could not run must
/// not wave the push through.
///
/// `named_branch` is the `--branch` the user gave, if any. Such a push sends
/// the agent's own config file to that branch, so the pull to suggest is the
/// one that writes the branch into that file. Pulling every branch would
/// record the branch as synced while leaving main's config in the file, and
/// the retry would then overwrite the branch with it.
fn may_push(
    ctx: &AppContext,
    label: &str,
    agent_id: &str,
    branch_id: Option<&str>,
    named_branch: Option<&str>,
    state: &VersionState,
    known_main: Option<&str>,
) -> bool {
    match check_remote(ctx, agent_id, branch_id, state, known_main) {
        Ok(Remote::InSync | Remote::PushedByCli) => true,
        Ok(Remote::ChangedElsewhere(live)) => {
            // The description is whatever someone typed on the platform.
            let description: String = live
                .description
                .chars()
                .filter(|c| !c.is_control())
                .take(120)
                .collect();
            let when = live
                .committed_secs
                .map(|secs| format!(", {}", format_utc(secs)))
                .unwrap_or_default();
            let scope = match (named_branch, branch_id) {
                // The command is there to be copied, so a name a shell would
                // split or expand gives way to the branch's ID.
                (Some(name), Some(id)) if !is_shell_safe(name) => {
                    format!("--branch {id} --update")
                }
                (Some(branch), _) => format!("--branch {branch} --update"),
                (None, Some(_)) => "--all-branches --update".to_string(),
                (None, None) => "--update".to_string(),
            };
            println!("  ✗ {label}: changed on ElevenLabs outside the CLI, not pushed");
            println!(
                "      The live version {} (\"{description}\"{when}) was not made by a CLI push.",
                live.id
            );
            // The pull alone does not unblock other checkouts: it is recorded
            // in the state file of the checkout that ran it, which CI never
            // sees. The push that follows makes a tagged version, which every
            // checkout accepts.
            println!(
                "      To keep that change, pull it (this overwrites the local config file), \
                 then push from the same checkout: elevenlabs agents pull --agent {agent_id} {scope}"
            );
            println!(
                "      Other checkouts and CI keep refusing until that push: the pull is \
                 recorded only in the checkout that ran it."
            );
            println!("      To overwrite it, push again with --force.");
            false
        }
        Err(e) => {
            println!("  ✗ {label}: could not check for changes made outside the CLI: {e}");
            println!("      Not pushed. Use --force to push without the check.");
            false
        }
    }
}

/// Whether `word` can be pasted into a shell command as one argument, with
/// no quoting, in POSIX shells, PowerShell and cmd alike.
fn is_shell_safe(word: &str) -> bool {
    !word.is_empty()
        && !word.starts_with('-')
        && word
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.' | '/'))
}

/// Follow a create with a tagged push of the same config.
///
/// The create endpoint takes no version description, so a new agent's first
/// version looks like one made outside the CLI, and the first push from a
/// checkout that never saw it (CI, after the agent was added on a laptop)
/// would be refused.
fn tag_new_agent(
    ctx: &AppContext,
    label: &str,
    agent_id: &str,
    config: &Value,
    state: &mut VersionState,
) {
    match api::update_agent(ctx, agent_id, config, Some("Created with the CLI"), None) {
        Ok(result) => {
            if let Some(version_id) = result.version_id {
                state.set(agent_id, None, &version_id);
                warn_if_untagged(ctx, label, agent_id, &version_id);
            }
        }
        Err(e) => println!(
            "  ⚠ {label}: could not tag the new agent as created by the CLI ({e}). \
             Its first push from another checkout will need --force."
        ),
    }
}

/// Confirm the platform kept the CLI tag on the version a push just made.
/// Every later check depends on it, so losing it is worth saying now rather
/// than as an unexplained refusal on the next push. A failed lookup is not:
/// the push itself went through.
fn warn_if_untagged(ctx: &AppContext, label: &str, agent_id: &str, version_id: &str) {
    let Ok(meta) = api::get_agent_version(ctx, agent_id, version_id) else {
        return;
    };
    let description = meta
        .get("version_description")
        .and_then(Value::as_str)
        .unwrap_or_default();
    if !api::is_cli_version(description) {
        println!(
            "  ⚠ {label}: ElevenLabs did not keep the CLI tag on this version, so the next \
             push from another checkout (CI, for instance) will be refused unless it uses --force."
        );
    }
}

fn handle_push(matches: &clap::ArgMatches, ctx: &AppContext) -> Result<(), CliError> {
    let _scope = api::command_scope("agents.push");
    let agent = opt_string(matches, "agent");
    let branch = opt_string(matches, "branch");
    let version_description = opt_string(matches, "version-description");
    let dry_run = dry_run_flag(matches);
    let force = matches.get_flag("force");

    let mut registry = require_agents()?;
    let mut state = VersionState::load(&registry);

    let indices: Vec<usize> = registry
        .agents
        .iter()
        .enumerate()
        .filter(|(_, a)| {
            agent
                .as_ref()
                .map_or(true, |id| a.id.as_deref() == Some(id.as_str()))
        })
        .map(|(i, _)| i)
        .collect();
    if let Some(agent_id) = &agent {
        if indices.is_empty() {
            return Err(CliError::Validation(format!(
                "Agent with ID {agent_id} not found in agents.json"
            )));
        }
    }

    println!("Pushing {} agent(s) to ElevenLabs...", indices.len());
    let mut registry_changed = false;
    let mut failed: usize = 0;

    for idx in indices {
        let config_path = registry.agents[idx].config.clone();
        let current_id = registry.agents[idx].id.clone();
        let branches = registry.agents[idx].branches.clone();
        let known_main = registry.agents[idx].branch_id.clone();
        let known_main = known_main.as_deref();

        if config_path.is_empty() {
            println!("Warning: No config path found for agent");
            continue;
        }
        if !Path::new(&config_path).exists() {
            println!("Warning: Config file not found: {config_path}");
            continue;
        }
        let agent_config = match project::read_value_in_project(&config_path) {
            Ok(v) => v,
            Err(e) => {
                println!("Error reading config for {config_path}: {e}");
                failed += 1;
                continue;
            }
        };
        let name = agent_config
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or("Unnamed Agent")
            .to_string();

        if force {
            println!("{name}: Will push (force override)");
        } else {
            println!("{name}: Will push");
        }

        // Resolve a target branch id when --branch is given.
        let branch_id: Option<String> = match (&branch, &current_id) {
            (Some(branch), Some(id)) => match api::resolve_branch_id(ctx, id, branch) {
                Ok(bid) => {
                    println!("Pushing to branch: {branch}");
                    Some(bid)
                }
                Err(e) => {
                    println!("Error processing {name}: {e}");
                    failed += 1;
                    continue;
                }
            },
            _ => None,
        };

        // A refused agent takes its registered branches with it, like any
        // other failure to push the agent itself.
        if let (Some(id), false) = (&current_id, force) {
            if !may_push(
                ctx,
                &name,
                id,
                branch_id.as_deref(),
                branch.as_deref(),
                &state,
                known_main,
            ) {
                failed += 1;
                continue;
            }
        }

        if dry_run {
            println!("[DRY RUN] Would update agent: {name}");
            if let Some(branch) = &branch {
                println!("  [DRY RUN] Would push to branch '{branch}'");
            }
        } else {
            match &current_id {
                None => match api::create_agent(ctx, &agent_config) {
                    Ok(new_id) => {
                        println!("Created agent {name} (ID: {new_id})");
                        registry.agents[idx].id = Some(new_id.clone());
                        registry_changed = true;
                        tag_new_agent(ctx, &name, &new_id, &agent_config, &mut state);
                        verify::verify_agent_push(ctx, &name, &new_id, &agent_config, None);
                    }
                    Err(e) => {
                        println!("Error processing {name}: {e}");
                        failed += 1;
                        continue;
                    }
                },
                Some(id) => match api::update_agent(
                    ctx,
                    id,
                    &agent_config,
                    version_description.as_deref(),
                    branch_id.as_deref(),
                ) {
                    Ok(result) => {
                        println!("Updated agent {name} (ID: {id})");
                        // A push to --branch says nothing about the agent's
                        // own (main) branch, so only a plain push records it.
                        if let (None, Some(b)) = (&branch_id, result.branch_id) {
                            if registry.agents[idx].branch_id.as_deref() != Some(b.as_str()) {
                                registry.agents[idx].branch_id = Some(b);
                                registry_changed = true;
                            }
                        }
                        verify::verify_agent_push(
                            ctx,
                            &name,
                            id,
                            &agent_config,
                            branch_id.as_deref(),
                        );
                        if let Some(version_id) = &result.version_id {
                            let main = result.main_branch_id.as_deref().or(known_main);
                            state.set(id, state_branch(branch_id.as_deref(), main), version_id);
                            warn_if_untagged(ctx, &name, id, version_id);
                        }
                    }
                    Err(e) => {
                        println!("Error processing {name}: {e}");
                        failed += 1;
                        continue;
                    }
                },
            }
        }

        // Auto-push every registered branch config, unless a specific
        // --branch was targeted.
        if branch.is_none() {
            if let (Some(brs), Some(id)) = (branches, current_id) {
                for (branch_name, branch_def) in &brs {
                    if !Path::new(&branch_def.config).exists() {
                        println!(
                            "  Warning: Branch config file not found: {}",
                            branch_def.config
                        );
                        continue;
                    }
                    let branch_config = match project::read_value_in_project(&branch_def.config) {
                        Ok(v) => v,
                        Err(e) => {
                            println!("  ✗ Error pushing branch '{branch_name}': {e}");
                            failed += 1;
                            continue;
                        }
                    };
                    let label = format!("{name} (branch '{branch_name}')");
                    let bid = branch_def.branch_id.as_str();
                    if !force && !may_push(ctx, &label, &id, Some(bid), None, &state, known_main) {
                        failed += 1;
                        continue;
                    }
                    if dry_run {
                        println!("  [DRY RUN] Would push branch '{branch_name}'");
                        continue;
                    }
                    println!("  Pushing branch '{branch_name}'...");
                    match api::update_agent(
                        ctx,
                        &id,
                        &branch_config,
                        version_description.as_deref(),
                        Some(bid),
                    ) {
                        Ok(result) => {
                            println!("  ✓ Pushed branch '{branch_name}'");
                            verify::verify_agent_push(ctx, &label, &id, &branch_config, Some(bid));
                            if let Some(version_id) = &result.version_id {
                                let main = result.main_branch_id.as_deref().or(known_main);
                                state.set(&id, state_branch(Some(bid), main), version_id);
                                warn_if_untagged(ctx, &label, &id, version_id);
                            }
                        }
                        Err(e) => {
                            println!("  ✗ Error pushing branch '{branch_name}': {e}");
                            failed += 1;
                        }
                    }
                }
            }
        }
    }

    if !dry_run {
        state.save_or_warn();
    }
    if registry_changed {
        project::save_agents(&registry)?;
    }
    if failed > 0 {
        return Err(CliError::Validation(format!(
            "{failed} resource(s) could not be pushed; see the errors above"
        )));
    }
    Ok(())
}

// ── pull ────────────────────────────────────────────────────────────

fn pull_command() -> clap::Command {
    clap::Command::new("pull")
        .about("Pull agent configs from ElevenLabs")
        .arg(
            clap::Arg::new("agent")
                .long("agent")
                .help("Pull only the agent with this ID"),
        )
        .arg(
            clap::Arg::new("branch")
                .long("branch")
                .help("Pull from a specific branch (requires --agent)"),
        )
        .arg(
            clap::Arg::new("all-branches")
                .long("all-branches")
                .action(clap::ArgAction::SetTrue)
                .help("Pull every (non-archived) branch for each agent"),
        )
        .arg(
            clap::Arg::new("output-dir")
                .long("output-dir")
                .default_value("agent_configs")
                .help("Directory to write config files into"),
        )
        .arg(
            clap::Arg::new("config-format")
                .long("config-format")
                .value_parser(FORMAT_NAMES)
                .help(
                    "Format of newly created config files: json (default), yaml or toml. \
                     Existing files keep their format; a new branch file follows its agent's",
                ),
        )
        .arg(
            clap::Arg::new("update")
                .long("update")
                .action(clap::ArgAction::SetTrue)
                .help("Update existing agents only; skip new ones"),
        )
        .arg(
            clap::Arg::new("all")
                .long("all")
                .action(clap::ArgAction::SetTrue)
                .help("Pull everything (new and existing)"),
        )
        .arg(
            clap::Arg::new("sparse")
                .long("sparse")
                .action(clap::ArgAction::SetTrue)
                .help(
                    "Keep the authored config shape. An existing file keeps its keys \
                     and gains only live values that are not null or empty; a new file \
                     drops nulls, empty objects, and empty arrays. Workflow node and \
                     edge ids follow the live workflow, and free-form JSON values are \
                     copied whole. Without this flag, --update writes the full server \
                     representation",
                ),
        )
        .arg(
            clap::Arg::new("yes")
                .long("yes")
                .action(clap::ArgAction::SetTrue)
                .help("Skip the confirmation prompt (for unattended use)"),
        )
}

fn handle_pull(matches: &clap::ArgMatches, ctx: &AppContext) -> Result<(), CliError> {
    let _scope = api::command_scope("agents.pull");
    let agent = opt_string(matches, "agent");
    let branch = opt_string(matches, "branch");
    let all_branches = matches.get_flag("all-branches");
    let output_dir =
        opt_string(matches, "output-dir").unwrap_or_else(|| "agent_configs".to_string());
    let config_format = opt_string(matches, "config-format")
        .as_deref()
        .and_then(ConfigFormat::from_name);
    let dry_run = dry_run_flag(matches);
    let update = matches.get_flag("update");
    let all = matches.get_flag("all");
    let sparse = matches.get_flag("sparse");

    if branch.is_some() && agent.is_none() {
        return Err(CliError::Validation(
            "--branch requires --agent to be specified, since branch names are per-agent."
                .to_string(),
        ));
    }

    println!("Pulling agents from ElevenLabs...");

    let branch_id: Option<String> = match (&branch, &agent) {
        (Some(branch), Some(agent)) => {
            println!("Pulling from branch: {branch}");
            Some(api::resolve_branch_id(ctx, agent, branch)?)
        }
        _ => None,
    };

    let mut registry = if Path::new(project::AGENTS_FILE).exists() {
        project::load_agents()?
    } else {
        println!(
            "{} not found. Creating initial agents configuration...",
            project::AGENTS_FILE
        );
        let registry = project::AgentsConfig::default();
        project::save_agents(&registry)?;
        registry
    };
    let mut state = VersionState::load(&registry);

    // Build the remote work list: (agent_id, name).
    let remote: Vec<(String, String)> = if let Some(agent) = &agent {
        println!("Pulling agent with ID: {agent}...");
        let details = api::get_agent(ctx, agent, branch_id.as_deref()).map_err(|e| {
            CliError::Validation(format!("Failed to fetch agent with ID '{agent}': {e}"))
        })?;
        let id = details
            .get("agent_id")
            .and_then(Value::as_str)
            .unwrap_or(agent)
            .to_string();
        let name = details
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        println!("Found agent: {name}");
        vec![(id, name)]
    } else {
        println!("Pulling all agents from ElevenLabs...");
        let list = api::list_agents(ctx, None)?;
        if list.is_empty() {
            println!("No agents found in your ElevenLabs workspace.");
            return Ok(());
        }
        println!("Found {} agent(s)", list.len());
        list.iter()
            .filter_map(|a| {
                let id = a
                    .get("agent_id")
                    .or_else(|| a.get("agentId"))
                    .and_then(Value::as_str)?;
                let name = a
                    .get("name")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string();
                Some((id.to_string(), name))
            })
            .collect()
    };

    // Plan: create / update / skip.
    let mut plan: Vec<(PullAction, String, String, Option<usize>)> = Vec::new();
    let (mut n_create, mut n_update, mut n_skip) = (0usize, 0usize, 0usize);
    for (id, name) in &remote {
        let existing = registry
            .agents
            .iter()
            .position(|a| a.id.as_deref() == Some(id.as_str()));
        let action = plan_pull_action(existing.is_some(), update, all);
        match action {
            PullAction::Create => n_create += 1,
            PullAction::Update => n_update += 1,
            PullAction::Skip => n_skip += 1,
        }
        plan.push((action, id.clone(), name.clone(), existing));
    }

    println!("\nPlan: {n_create} create, {n_update} update, {n_skip} skip");
    if n_skip > 0 && !update && !all {
        if n_create == 0 {
            println!(
                "\n💡 Tip: Use --update to update existing agents or --all to pull everything"
            );
        } else {
            println!("\n💡 Tip: Use --all to also update existing agents");
        }
    }

    let assume_yes = matches.get_flag("yes");
    if !dry_run
        && (n_create > 0 || n_update > 0)
        && !assume_yes
        && !project::prompt_confirm("Proceed?")?
    {
        println!("Pull cancelled");
        return Ok(());
    }

    let mut processed = 0;
    // Configs that couldn't be written (TOML can't hold some values). The
    // rest are still registered, so a retry doesn't duplicate their files.
    let mut failed = 0;
    for (action, id, name, existing_idx) in &plan {
        if *action == PullAction::Skip {
            println!("⊘ Skipping '{name}' (already exists, use --update to overwrite)");
            continue;
        }
        if dry_run {
            let verb = if *action == PullAction::Update {
                "update"
            } else {
                "pull"
            };
            println!("[DRY RUN] Would {verb} agent: {name} (ID: {id})");
            continue;
        }

        let verb = if *action == PullAction::Update {
            "↻ Updating"
        } else {
            "+ Pulling"
        };
        println!("{verb} config for '{name}'...");

        let live = match api::get_agent(ctx, id, branch_id.as_deref()) {
            Ok(v) => v,
            Err(e) => {
                println!("  ✗ Error pulling agent '{name}': {e}");
                continue;
            }
        };
        let full = build_pulled_config(name, &live);
        let version_id = live
            .get("version_id")
            .and_then(Value::as_str)
            .map(String::from);
        let live_branch_id = live
            .get("branch_id")
            .and_then(Value::as_str)
            .map(String::from);
        let live_main = live.get("main_branch_id").and_then(Value::as_str);
        // The agent's entry names its main branch. A plain pull reads that
        // branch; with --branch the one read is some other branch, which must
        // not take its place: push and `--all-branches` would then treat it
        // as main.
        let agent_main = match &branch_id {
            None => live_branch_id.clone(),
            Some(_) => live_main.map(String::from),
        };

        let entry_idx = match existing_idx {
            Some(i) => {
                let cfg_path = registry.agents[*i].config.clone();
                let config = match config_to_write(&full, Some(&cfg_path), sparse) {
                    Ok(config) => config,
                    Err(e) => {
                        println!("  ✗ Error reading '{name}': {e}");
                        failed += 1;
                        continue;
                    }
                };
                if let Err(e) = project::write_config_in_project(&cfg_path, &config) {
                    println!("  ✗ Error saving '{name}': {e}");
                    failed += 1;
                    continue;
                }
                if let Some(b) = &agent_main {
                    registry.agents[*i].branch_id = Some(b.clone());
                }
                println!("  ✓ Updated '{name}' (config: {cfg_path})");
                *i
            }
            None => {
                let ext = new_config_ext(config_format, None);
                let cfg_path = project::generate_unique_filename(&output_dir, name, ext)
                    .display()
                    .to_string();
                // No file yet: `--sparse` prunes defaults instead of merging.
                let config = match config_to_write(&full, None, sparse) {
                    Ok(config) => config,
                    Err(e) => {
                        println!("  ✗ Error preparing '{name}': {e}");
                        failed += 1;
                        continue;
                    }
                };
                if let Err(e) = project::write_config_in_project(&cfg_path, &config) {
                    println!("  ✗ Error saving '{name}': {e}");
                    failed += 1;
                    continue;
                }
                registry.agents.push(project::AgentDefinition {
                    config: cfg_path.clone(),
                    id: Some(id.clone()),
                    branch_id: agent_main.clone(),
                    version_id: None,
                    branches: None,
                });
                println!("  ✓ Added '{name}' (config: {cfg_path})");
                registry.agents.len() - 1
            }
        };
        processed += 1;
        // Recorded only now that the file holds the live config: a version
        // marked as synced whose config never reached disk would let the next
        // push overwrite it. With --branch the version is that branch's, and
        // is recorded once the branch file is written too.
        if let (None, Some(v)) = (&branch_id, &version_id) {
            state.set(id, None, v);
        }

        // --branch: persist the branch config alongside the main one.
        if let (Some(branch), Some(bid)) = (&branch, &branch_id) {
            // A branch pulled before keeps its file (and so its format), found
            // by the name or ID it was registered under, rather than gaining a
            // second file next to a stale one.
            let registered = registry.agents[entry_idx].branches.as_ref().and_then(|m| {
                m.iter()
                    .find(|(key, def)| *key == branch || def.branch_id == *bid)
                    .map(|(key, def)| (key.clone(), def.config.clone()))
            });
            let (branch_key, branch_path, existing_branch_path) = match registered {
                Some((key, path)) => (key, path.clone(), Some(path)),
                None => (
                    branch.clone(),
                    project::generate_unique_filename(
                        &output_dir,
                        &format!("{name}.{branch}"),
                        new_config_ext(config_format, Some(&registry.agents[entry_idx].config)),
                    )
                    .display()
                    .to_string(),
                    None,
                ),
            };
            let branch_config =
                match config_to_write(&full, existing_branch_path.as_deref(), sparse) {
                    Ok(config) => config,
                    Err(e) => {
                        println!("  ✗ Error reading branch '{branch}' of '{name}': {e}");
                        failed += 1;
                        continue;
                    }
                };
            if let Err(e) = project::write_config_in_project(&branch_path, &branch_config) {
                println!("  ✗ Error saving branch '{branch}' of '{name}': {e}");
                failed += 1;
                continue;
            }
            let branches = registry.agents[entry_idx]
                .branches
                .get_or_insert_with(Default::default);
            branches.insert(
                branch_key,
                project::BranchDefinition {
                    config: branch_path.clone(),
                    branch_id: bid.clone(),
                    version_id: None,
                },
            );
            if let Some(v) = &version_id {
                // The same main branch a push will go by: the API's, else the
                // one in agents.json.
                let main = live_main.or(registry.agents[entry_idx].branch_id.as_deref());
                state.set(id, state_branch(Some(bid), main), v);
            }
            println!("  ✓ Stored branch '{branch}' config ({branch_path})");
        }

        if all_branches {
            match pull_all_branches(
                ctx,
                id,
                name,
                entry_idx,
                &mut registry,
                &mut state,
                &output_dir,
                config_format,
                sparse,
            ) {
                Ok(n) => failed += n,
                Err(e) => {
                    println!("  ✗ Error pulling branches of '{name}': {e}");
                    failed += 1;
                }
            }
        }
    }

    if !dry_run && processed > 0 {
        state.save_or_warn();
        project::save_agents(&registry)?;
        println!("\nUpdated {}", project::AGENTS_FILE);
    }

    if dry_run {
        println!("\n[DRY RUN] Would process {} agent(s)", n_create + n_update);
    } else {
        println!("\n✓ Summary: {n_create} created, {n_update} updated, {n_skip} skipped");
        if processed > 0 {
            println!(
                "You can now edit the config files in '{}/' and run 'elevenlabs agents push' to update",
                output_dir
            );
        }
    }
    if failed > 0 {
        return Err(CliError::Validation(format!(
            "{failed} config(s) could not be saved; see the errors above"
        )));
    }
    Ok(())
}

/// Extension for a config file a pull creates: `--config-format` when given,
/// else the format of `agent_config` (the agent's main config, so its branch
/// files match it), else JSON.
fn new_config_ext(flag: Option<ConfigFormat>, agent_config: Option<&str>) -> &'static str {
    flag.or_else(|| agent_config.map(|c| ConfigFormat::from_path(Path::new(c))))
        .unwrap_or(ConfigFormat::Json)
        .extension()
}

/// Pull every non-archived, non-main branch for an agent into config files
/// tracked under its `agents.json` entry. Ports v0's `pullAllBranches`.
/// Returns how many branch configs couldn't be written.
fn pull_all_branches(
    ctx: &AppContext,
    agent_id: &str,
    agent_name: &str,
    entry_idx: usize,
    registry: &mut project::AgentsConfig,
    state: &mut VersionState,
    output_dir: &str,
    config_format: Option<ConfigFormat>,
    sparse: bool,
) -> Result<usize, CliError> {
    println!("  Fetching branches for '{agent_name}'...");
    let branches = api::list_branches(ctx, agent_id, false)?;
    if branches.is_empty() {
        println!("  No branches found for '{agent_name}'");
        return Ok(0);
    }

    let mut failed = 0;

    let parent_branch_id = registry.agents[entry_idx].branch_id.clone();
    for branch in &branches {
        if branch
            .get("is_archived")
            .and_then(Value::as_bool)
            .unwrap_or(false)
        {
            continue;
        }
        let bid = branch.get("id").and_then(Value::as_str).unwrap_or("");
        let bname = branch.get("name").and_then(Value::as_str).unwrap_or("");
        // Skip the main branch (matches the agent's branch_id, or is named
        // "main" when the agent has no branch_id).
        let is_main = Some(bid) == parent_branch_id.as_deref()
            || (parent_branch_id.is_none() && bname == "main");
        if is_main {
            continue;
        }

        let live = match api::get_agent(ctx, agent_id, Some(bid)) {
            Ok(v) => v,
            Err(e) => {
                println!("  ✗ Error pulling branch '{bname}': {e}");
                continue;
            }
        };
        let full = build_pulled_config(agent_name, &live);

        let existing_path = registry.agents[entry_idx]
            .branches
            .as_ref()
            .and_then(|m| m.get(bname))
            .map(|b| b.config.clone());
        let branch_path = existing_path.clone().unwrap_or_else(|| {
            let ext = new_config_ext(config_format, Some(&registry.agents[entry_idx].config));
            project::generate_unique_filename(output_dir, &format!("{agent_name}.{bname}"), ext)
                .display()
                .to_string()
        });
        let branch_config = match config_to_write(&full, existing_path.as_deref(), sparse) {
            Ok(config) => config,
            Err(e) => {
                println!("  ✗ Error reading branch '{bname}': {e}");
                failed += 1;
                continue;
            }
        };
        if let Err(e) = project::write_config_in_project(&branch_path, &branch_config) {
            println!("  ✗ Error saving branch '{bname}': {e}");
            failed += 1;
            continue;
        }

        let map = registry.agents[entry_idx]
            .branches
            .get_or_insert_with(Default::default);
        map.insert(
            bname.to_string(),
            project::BranchDefinition {
                config: branch_path.clone(),
                branch_id: bid.to_string(),
                version_id: None,
            },
        );
        // Only once the file is written; see the same step in `handle_pull`.
        if let Some(version_id) = live.get("version_id").and_then(Value::as_str) {
            let main = live
                .get("main_branch_id")
                .and_then(Value::as_str)
                .or(parent_branch_id.as_deref());
            state.set(agent_id, state_branch(Some(bid), main), version_id);
        }
        println!("  ✓ Branch '{bname}' ({branch_path})");
    }

    let count = registry.agents[entry_idx]
        .branches
        .as_ref()
        .map(|m| m.len())
        .unwrap_or(0);
    if count > 0 {
        println!("  {count} branch(es) stored");
    }
    Ok(failed)
}

/// Extract the on-disk config (name + conversation_config + platform_settings
/// + tags [+ workflow]) from a live agent response. Ports the config
/// assembly in v0's `pull-impl.ts`.
fn build_pulled_config(name: &str, live: &Value) -> Value {
    let mut obj = serde_json::Map::new();
    obj.insert("name".to_string(), json!(name));
    obj.insert(
        "conversation_config".to_string(),
        live.get("conversation_config")
            .cloned()
            .unwrap_or_else(|| json!({})),
    );
    obj.insert(
        "platform_settings".to_string(),
        live.get("platform_settings")
            .cloned()
            .unwrap_or_else(|| json!({})),
    );
    obj.insert(
        "tags".to_string(),
        live.get("tags").cloned().unwrap_or_else(|| json!([])),
    );
    if let Some(workflow) = live.get("workflow") {
        if !workflow.is_null() {
            obj.insert("workflow".to_string(), workflow.clone());
        }
    }
    Value::Object(obj)
}

/// Config to write for one pull. Without `--sparse` this is `full` unchanged.
/// With it, an existing file is merged and a missing file is pruned.
fn config_to_write(
    full: &Value,
    existing_path: Option<&str>,
    sparse: bool,
) -> Result<Value, CliError> {
    let local = if sparse {
        match existing_path {
            Some(path) => read_existing_config(path)?,
            None => None,
        }
    } else {
        None
    };
    Ok(stored_pulled_config(full, local.as_ref(), sparse))
}

/// The on-disk config at `path_str`, or `None` when that file does not exist
/// yet. The extension selects JSON, YAML, or TOML.
fn read_existing_config(path_str: &str) -> Result<Option<Value>, CliError> {
    let path = project::resolve_in_project(path_str)?;
    if !path.is_file() {
        return Ok(None);
    }
    project::read_value_in_project(path_str).map(Some)
}

/// `full` when `sparse` is false, so a pull without the flag still writes the
/// whole server representation. Otherwise [`sparse_pulled_config`].
fn stored_pulled_config(full: &Value, local: Option<&Value>, sparse: bool) -> Value {
    if sparse {
        sparse_pulled_config(full, local)
    } else {
        full.clone()
    }
}

/// Sparse on-disk config.
///
/// `full` is [`build_pulled_config`]. `local` is the file already on disk, or
/// `None` when this pull creates the file.
///
/// An existing file keeps every key path it already has. Objects are walked;
/// arrays and scalars are replaced with the live value (arrays are leaves).
/// A live key the file does not have is added only when it is not a platform
/// default: JSON null, an empty object, an empty array, or an object that
/// prunes to empty. Scalars stay, including `false`, `0`, and `""`. `name`
/// is always kept. A null `workflow` is already absent from `full` and is not
/// copied back from the local file. `agent_id` and `version_id` are never
/// written — those stay in `agents.json`.
///
/// Two shapes are not ordinary config trees. `workflow.nodes` and
/// `workflow.edges` are id maps: membership follows the live workflow, so a
/// node or edge deleted in the dashboard is not written back, while a
/// surviving entry keeps the local field's shape. A free-form JSON value
/// ([`is_literal_key`]) is copied whole.
fn sparse_pulled_config(full: &Value, local: Option<&Value>) -> Value {
    let value = match local {
        Some(local @ Value::Object(_)) => merge_sparse(full, local),
        _ => prune_defaults(full).unwrap_or_else(|| json!({})),
    };
    finish_sparse_config(full, value)
}

/// Walk `local` against `full`. Objects recurse. Anything else takes the live
/// value, including null, so a key the user authored is still written when
/// the server clears it.
fn merge_sparse(full: &Value, local: &Value) -> Value {
    merge_sparse_at(full, local, "")
}

fn merge_sparse_at(full: &Value, local: &Value, path: &str) -> Value {
    match (full, local) {
        (Value::Object(full_map), Value::Object(local_map)) => {
            // Node and edge ids are the map's keys. A key only the local file
            // has was deleted on the server; copying it back would make the
            // next push restore it.
            let id_map = path == "workflow.nodes" || path == "workflow.edges";
            let mut out = serde_json::Map::new();
            for (key, local_value) in local_map {
                match full_map.get(key) {
                    Some(full_value) if is_literal_key(key) => {
                        // The whole subtree is data, including nulls and empty
                        // containers. A null for the field itself still records
                        // that an authored key was cleared.
                        out.insert(key.clone(), full_value.clone());
                    }
                    Some(full_value) => {
                        out.insert(
                            key.clone(),
                            merge_sparse_at(full_value, local_value, &join_path(path, key)),
                        );
                    }
                    // The live workflow omitted `nodes` or `edges` entirely.
                    None if workflow_id_key(path, key) => {}
                    None if id_map => {}
                    None => {
                        out.insert(key.clone(), local_value.clone());
                    }
                }
            }
            for (key, full_value) in full_map {
                if local_map.contains_key(key) {
                    continue;
                }
                if is_literal_key(key) {
                    if !full_value.is_null() {
                        out.insert(key.clone(), full_value.clone());
                    }
                    continue;
                }
                if let Some(pruned) = prune_defaults(full_value) {
                    out.insert(key.clone(), pruned);
                }
            }
            Value::Object(out)
        }
        (full, _) => full.clone(),
    }
}

fn join_path(path: &str, key: &str) -> String {
    if path.is_empty() {
        key.to_string()
    } else {
        format!("{path}.{key}")
    }
}

/// `nodes` and `edges` directly under `workflow`. Their keys are ids, not
/// authored fields.
fn workflow_id_key(path: &str, key: &str) -> bool {
    path == "workflow" && (key == "nodes" || key == "edges")
}

/// `None` when `value` is a default stand-in and should be left out of a
/// sparse file. Arrays are leaves: a non-empty array is kept whole, null
/// elements included. A free-form JSON value is kept whole too, except a
/// null for the field itself, which still means unset.
fn prune_defaults(value: &Value) -> Option<Value> {
    prune_defaults_in(value, false)
}

fn prune_defaults_in(value: &Value, literal: bool) -> Option<Value> {
    if literal {
        return match value {
            Value::Null => None,
            other => Some(other.clone()),
        };
    }
    match value {
        Value::Null => None,
        Value::Array(items) if items.is_empty() => None,
        Value::Object(map) => {
            let mut out = serde_json::Map::new();
            for (key, child) in map {
                if let Some(pruned) = prune_defaults_in(child, is_literal_key(key)) {
                    out.insert(key.clone(), pruned);
                }
            }
            if out.is_empty() {
                None
            } else {
                Some(Value::Object(out))
            }
        }
        _ => Some(value.clone()),
    }
}

fn finish_sparse_config(full: &Value, mut value: Value) -> Value {
    if let Some(obj) = value.as_object_mut() {
        if let Some(name) = full.get("name") {
            obj.insert("name".to_string(), name.clone());
        }
        obj.remove("agent_id");
        obj.remove("version_id");
        // A null or absent workflow is left out of `full`. Dropping it here
        // too matches a full pull: the file does not keep a workflow the
        // server no longer has, which push would otherwise send.
        if full.get("workflow").is_none() {
            obj.remove("workflow");
        }
    }
    value
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_words_no_shell_would_split_or_expand_are_printed_bare() {
        for word in ["beta", "agtbrch_01abc", "release/2.1", "qa-tests"] {
            assert!(is_shell_safe(word), "{word:?}");
        }
        for word in [
            "",
            "QA tests",
            "-beta",
            "a;b",
            "$HOME",
            "it's",
            "a\"b",
            "caf\u{e9}",
        ] {
            assert!(!is_shell_safe(word), "{word:?}");
        }
    }

    /// Every command in the next-steps must be one a new user can paste and
    /// run. A tester copied these and hit a 422 on the tool name and a
    /// validation error on `agents test`.
    ///
    /// This asserts the shape of what we print, not the API's rules — the
    /// server owns those and they can change without us. Names here are
    /// plain single tokens, which is the safe subset for every resource.
    #[test]
    fn next_steps_only_prints_runnable_commands() {
        // A quoted argument means a name with a space. Nothing here needs one,
        // and it is what the tool endpoint rejected. Only the command lines
        // are checked — the parenthetical notes legitimately show JSON.
        for line in NEXT_STEPS.lines().filter(|l| l.contains("elevenlabs ")) {
            assert!(
                !line.contains('"'),
                "command must not quote arguments (a name with a space): {line}"
            );
        }
        // `agents test` resolves an id or a name from agents.json, so the
        // example has to be the agent created two steps earlier.
        assert!(
            NEXT_STEPS.contains("elevenlabs agents add my-agent"),
            "step 2 must create the agent that step 6 refers to"
        );
        assert!(
            NEXT_STEPS.contains("elevenlabs agents test my-agent"),
            "step 6 must reference the agent created in step 2"
        );
        // `agents test` reads platform_settings.testing.test_ids, and nothing
        // in the CLI writes it — `tests add` does not attach. Without saying
        // so, step 6 always errors for anyone who followed steps 1-5.
        assert!(
            NEXT_STEPS.contains("attached_tests"),
            "step 6 must state that a test has to be attached to the agent first"
        );
    }

    #[test]
    fn gitignore_covers_env_but_never_the_config_dirs() {
        assert!(GITIGNORE_BODY.lines().any(|l| l.trim() == ".env"));
        for dir in [
            project::AGENT_CONFIGS_DIR,
            project::TOOL_CONFIGS_DIR,
            project::TEST_CONFIGS_DIR,
        ] {
            assert!(
                !GITIGNORE_BODY.contains(dir),
                ".gitignore must not ignore {dir}: agents.json would be tracked while \
                 the configs it references are not, breaking only on a fresh clone"
            );
        }
    }

    #[test]
    fn pulled_config_keeps_only_the_on_disk_shape() {
        // Server-side metadata (agent_id, version_id, …) must not leak into the
        // config file — ids live in agents.json, so a pulled config stays
        // pushable as-is.
        let live = json!({
            "agent_id": "agent_1",
            "version_id": "ver_1",
            "conversation_config": { "agent": { "language": "en" } },
            "platform_settings": { "auth": { "enable_auth": false } },
            "tags": ["a"]
        });
        let config = build_pulled_config("My Agent", &live);
        assert_eq!(config["name"], json!("My Agent"));
        assert_eq!(
            config["conversation_config"]["agent"]["language"],
            json!("en")
        );
        assert_eq!(config["tags"], json!(["a"]));
        assert!(config.get("agent_id").is_none());
        assert!(config.get("version_id").is_none());
    }

    #[test]
    fn pulled_config_fills_defaults_for_missing_blocks() {
        let config = build_pulled_config("A", &json!({}));
        assert_eq!(config["conversation_config"], json!({}));
        assert_eq!(config["platform_settings"], json!({}));
        assert_eq!(config["tags"], json!([]));
    }

    #[test]
    fn workflow_is_included_only_when_present_and_non_null() {
        let with = build_pulled_config("A", &json!({ "workflow": { "nodes": [] } }));
        assert_eq!(with["workflow"], json!({ "nodes": [] }));

        // A null workflow would be rejected on push, so it's omitted entirely.
        let null = build_pulled_config("A", &json!({ "workflow": Value::Null }));
        assert!(null.get("workflow").is_none());

        let absent = build_pulled_config("A", &json!({}));
        assert!(absent.get("workflow").is_none());
    }

    #[test]
    fn pull_accepts_sparse() {
        let matches = pull_command().get_matches_from(["pull", "--sparse", "--update"]);
        assert!(matches.get_flag("sparse"));
        assert!(matches.get_flag("update"));
    }

    #[test]
    fn sparse_update_of_a_minimal_config_stays_minimal() {
        // The authored file is a name, one nested prompt, and a workflow.
        // The live agent is the same shape buried in nulls and empty arrays.
        let local = json!({
            "name": "Support",
            "agent_id": "local-id",
            "version_id": "local-ver",
            "conversation_config": {
                "agent": { "prompt": { "prompt": "old prompt" } }
            },
            "workflow": {
                "nodes": { "start": { "type": "start" } },
                "edges": { "e": { "source": "start", "target": "end" } }
            }
        });
        let live = json!({
            "agent_id": "agent_1",
            "version_id": "ver_1",
            "conversation_config": {
                "agent": {
                    "first_message": null,
                    "language": null,
                    "prompt": {
                        "prompt": "live prompt",
                        "llm": null,
                        "temperature": null,
                        "tool_ids": [],
                        "tools": [],
                        "knowledge_base": []
                    }
                },
                "tts": {},
                "asr": { "keywords": [] }
            },
            "platform_settings": {
                "auth": { "enable_auth": null },
                "widget": {},
                "evaluation": { "criteria": [] }
            },
            "tags": [],
            "workflow": {
                "nodes": { "start": { "type": "start", "position": null } },
                "edges": {
                    "e": { "source": "start", "target": "end", "forward_condition": null }
                },
                "prevent_subagent_loops": null
            }
        });
        let full = build_pulled_config("Support", &live);
        let sparse = sparse_pulled_config(&full, Some(&local));
        assert_eq!(
            sparse,
            json!({
                "name": "Support",
                "conversation_config": {
                    "agent": { "prompt": { "prompt": "live prompt" } }
                },
                "workflow": {
                    "nodes": { "start": { "type": "start" } },
                    "edges": { "e": { "source": "start", "target": "end" } }
                }
            })
        );
        assert!(sparse.get("agent_id").is_none());
        assert!(sparse.get("version_id").is_none());
    }

    #[test]
    fn sparse_adds_a_live_value_absent_locally() {
        let local = json!({
            "name": "Support",
            "conversation_config": {
                "agent": { "prompt": { "prompt": "hi" } }
            }
        });
        let live = json!({
            "conversation_config": {
                "agent": {
                    "first_message": "Hello there",
                    "prompt": { "prompt": "hi" }
                }
            },
            "platform_settings": {
                "auth": { "enable_auth": false, "shareable_token": null }
            },
            "tags": ["billing"]
        });
        let full = build_pulled_config("Support", &live);
        let sparse = sparse_pulled_config(&full, Some(&local));
        assert_eq!(
            sparse["conversation_config"]["agent"]["first_message"],
            json!("Hello there")
        );
        assert_eq!(sparse["tags"], json!(["billing"]));
        // A new object is pruned: the null sibling is not copied in with it.
        assert_eq!(
            sparse["platform_settings"],
            json!({ "auth": { "enable_auth": false } })
        );
        assert_eq!(
            sparse["conversation_config"]["agent"]["prompt"]["prompt"],
            "hi"
        );
    }

    #[test]
    fn sparse_skips_null_empty_object_and_empty_array_absent_locally() {
        let local = json!({ "name": "Support" });
        let live = json!({
            "conversation_config": {
                "agent": {
                    "language": null,
                    "prompt": { "llm": null, "tool_ids": [] }
                },
                "tts": {}
            },
            "platform_settings": {
                "widget": {},
                "auth": { "enable_auth": null }
            },
            "tags": []
        });
        let full = build_pulled_config("Support", &live);
        let sparse = sparse_pulled_config(&full, Some(&local));
        assert_eq!(sparse, json!({ "name": "Support" }));
    }

    #[test]
    fn sparse_keeps_a_local_key_when_the_live_value_is_null() {
        // The user authored the key, so a later null still has to be written.
        // Otherwise the next push would leave the old server value in place.
        let local = json!({
            "name": "Support",
            "conversation_config": {
                "agent": {
                    "language": "en",
                    "prompt": { "prompt": "hi", "llm": "gemini-2.5-flash" }
                }
            },
            "tags": ["support"]
        });
        let live = json!({
            "conversation_config": {
                "agent": {
                    "language": null,
                    "prompt": { "prompt": "hi", "llm": null }
                }
            },
            "tags": []
        });
        let full = build_pulled_config("Support", &live);
        let sparse = sparse_pulled_config(&full, Some(&local));
        assert_eq!(
            sparse["conversation_config"]["agent"]["language"],
            Value::Null
        );
        assert_eq!(
            sparse["conversation_config"]["agent"]["prompt"]["llm"],
            Value::Null
        );
        assert_eq!(
            sparse["conversation_config"]["agent"]["prompt"]["prompt"],
            json!("hi")
        );
        // An authored array is a leaf: the live value replaces it, even when
        // that value is empty.
        assert_eq!(sparse["tags"], json!([]));
    }

    #[test]
    fn without_sparse_the_full_payload_is_unchanged() {
        let local = json!({
            "name": "Support",
            "conversation_config": {
                "agent": { "prompt": { "prompt": "only this" } }
            }
        });
        let live = json!({
            "agent_id": "agent_1",
            "version_id": "ver_1",
            "conversation_config": {
                "agent": {
                    "language": null,
                    "prompt": { "prompt": "only this", "tools": [] }
                }
            },
            "platform_settings": { "widget": {} },
            "tags": []
        });
        let full = build_pulled_config("Support", &live);
        let written = stored_pulled_config(&full, Some(&local), false);
        assert_eq!(written, full);
        assert_eq!(
            written["conversation_config"]["agent"]["language"],
            Value::Null
        );
        assert_eq!(
            written["conversation_config"]["agent"]["prompt"]["tools"],
            json!([])
        );
        assert_eq!(written["platform_settings"], json!({ "widget": {} }));
        assert_eq!(written["tags"], json!([]));
        assert!(written.get("agent_id").is_none());
        assert!(written.get("version_id").is_none());
    }

    #[test]
    fn sparse_omits_a_null_workflow() {
        let live = json!({
            "conversation_config": {
                "agent": { "prompt": { "prompt": "hi" } }
            },
            "platform_settings": {},
            "tags": [],
            "workflow": Value::Null
        });
        let full = build_pulled_config("Support", &live);
        assert!(full.get("workflow").is_none());

        // A first sparse pull prunes the empty blocks and still has no workflow.
        let created = sparse_pulled_config(&full, None);
        assert!(created.get("workflow").is_none());
        assert_eq!(
            created,
            json!({
                "name": "Support",
                "conversation_config": {
                    "agent": { "prompt": { "prompt": "hi" } }
                }
            })
        );

        // An existing file's workflow is dropped too: the server no longer has one.
        let local = json!({
            "name": "Support",
            "conversation_config": {
                "agent": { "prompt": { "prompt": "old" } }
            },
            "workflow": { "nodes": { "start": { "type": "start" } } }
        });
        let updated = sparse_pulled_config(&full, Some(&local));
        assert!(updated.get("workflow").is_none());
        assert_eq!(
            updated["conversation_config"]["agent"]["prompt"]["prompt"],
            json!("hi")
        );
    }

    #[test]
    fn sparse_new_file_drops_defaults_but_keeps_a_real_workflow() {
        let live = json!({
            "conversation_config": {
                "agent": {
                    "language": null,
                    "prompt": { "prompt": "hi", "tools": [] }
                },
                "tts": {}
            },
            "platform_settings": {},
            "tags": [],
            "workflow": {
                "nodes": { "start": { "type": "start", "position": null } },
                "edges": {}
            }
        });
        let full = build_pulled_config("Support", &live);
        let sparse = sparse_pulled_config(&full, None);
        assert_eq!(
            sparse,
            json!({
                "name": "Support",
                "conversation_config": {
                    "agent": { "prompt": { "prompt": "hi" } }
                },
                "workflow": {
                    "nodes": { "start": { "type": "start" } }
                }
            })
        );
    }

    #[test]
    fn sparse_update_drops_workflow_nodes_and_edges_deleted_remotely() {
        // Membership of the id maps follows the live workflow. A surviving
        // entry keeps fields the local file authored and the server did not
        // return, and does not gain a null the server added.
        let local = json!({
            "name": "Support",
            "workflow": {
                "nodes": {
                    "start": { "type": "start", "label": "Start" },
                    "middle": { "type": "override_agent", "label": "Gone" }
                },
                "edges": {
                    "e1": { "source": "start", "target": "middle" },
                    "e2": { "source": "middle", "target": "end" }
                }
            }
        });
        let live = json!({
            "workflow": {
                "nodes": {
                    "start": { "type": "start", "position": null },
                    "end": { "type": "end", "label": "End" }
                },
                "edges": {
                    "e1": { "source": "start", "target": "end", "forward_condition": null }
                }
            }
        });
        let full = build_pulled_config("Support", &live);
        let sparse = sparse_pulled_config(&full, Some(&local));
        assert_eq!(
            sparse["workflow"],
            json!({
                "nodes": {
                    "start": { "type": "start", "label": "Start" },
                    "end": { "type": "end", "label": "End" }
                },
                "edges": {
                    "e1": { "source": "start", "target": "end" }
                }
            })
        );

        // The live workflow dropped `edges` entirely, rather than sending the
        // map with the deleted id removed.
        let no_edges = json!({
            "workflow": {
                "nodes": { "start": { "type": "start" } }
            }
        });
        let full = build_pulled_config("Support", &no_edges);
        let sparse = sparse_pulled_config(&full, Some(&local));
        assert!(sparse["workflow"].get("edges").is_none());
        assert!(sparse["workflow"]["nodes"].get("middle").is_none());
        assert_eq!(
            sparse["workflow"]["nodes"]["start"]["label"],
            json!("Start")
        );
    }

    #[test]
    fn sparse_preserves_literal_placeholder_json() {
        // Nulls and empty containers inside a placeholder are data. Pruning
        // them would make the next push overwrite the value on the server.
        let placeholders = json!({
            "payload": { "keep": 1, "cleared": null, "items": [] }
        });
        let live = json!({
            "conversation_config": {
                "agent": {
                    "prompt": { "prompt": "hi", "tools": [] },
                    "dynamic_variables": {
                        "dynamic_variable_placeholders": placeholders
                    }
                }
            },
            "tags": []
        });
        let full = build_pulled_config("Support", &live);

        let created = sparse_pulled_config(&full, None);
        assert_eq!(
            created["conversation_config"]["agent"]["dynamic_variables"]
                ["dynamic_variable_placeholders"],
            placeholders
        );
        assert!(created["conversation_config"]["agent"]["prompt"]
            .get("tools")
            .is_none());

        // Added onto an existing file that did not mention the key yet.
        let local = json!({
            "name": "Support",
            "conversation_config": {
                "agent": { "prompt": { "prompt": "old" } }
            }
        });
        let added = sparse_pulled_config(&full, Some(&local));
        assert_eq!(
            added["conversation_config"]["agent"]["dynamic_variables"]
                ["dynamic_variable_placeholders"],
            placeholders
        );

        // An existing partial placeholder is replaced by the live value whole,
        // not merged in a way that drops the nulls.
        let partial = json!({
            "name": "Support",
            "conversation_config": {
                "agent": {
                    "prompt": { "prompt": "old" },
                    "dynamic_variables": {
                        "dynamic_variable_placeholders": { "payload": { "keep": 0 } }
                    }
                }
            }
        });
        let merged = sparse_pulled_config(&full, Some(&partial));
        assert_eq!(
            merged["conversation_config"]["agent"]["dynamic_variables"]
                ["dynamic_variable_placeholders"],
            placeholders
        );
    }
}
