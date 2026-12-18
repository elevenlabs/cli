//! Which platform version of each agent this checkout last pulled or pushed.
//!
//! Kept in `.elevenlabs/state.json`, out of git on purpose. A version id is
//! set by the platform on every save, so a copy committed with `agents.json`
//! is out of date as soon as anyone else pushes (a CI job pushing from `main`
//! cannot write the new id back). `agents push` uses the id only as a
//! shortcut: when the live version is the one recorded here, nothing changed
//! since this checkout last synced. Without a match it falls back to asking
//! the platform who made the live version.
//!
//! The file is a cache. A missing or unreadable one means "nothing recorded",
//! never an error.

use std::collections::BTreeMap;

use fern_cli_sdk::error::CliError;
use serde::{Deserialize, Serialize};

use super::project::{self, AgentsConfig};

const STATE_FILE: &str = ".elevenlabs/state.json";
/// Makes the directory ignore itself, so a project whose `.gitignore`
/// predates this file needs no edit.
const STATE_GITIGNORE: &str = ".elevenlabs/.gitignore";

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct VersionState {
    /// Version ids keyed by agent id, or `<agent id>/<branch id>` for a branch.
    #[serde(default)]
    versions: BTreeMap<String, String>,
    #[serde(skip)]
    dirty: bool,
}

fn key(agent_id: &str, branch_id: Option<&str>) -> String {
    match branch_id {
        Some(branch_id) => format!("{agent_id}/{branch_id}"),
        None => agent_id.to_string(),
    }
}

/// The branch to file a version under: `None` for the agent's main branch,
/// whether or not it was named. `push --branch <main>` and a plain push
/// update the same branch, so they have to read and write the same entry.
pub fn state_branch<'a>(branch_id: Option<&'a str>, main_branch_id: Option<&str>) -> Option<&'a str> {
    branch_id.filter(|branch_id| Some(*branch_id) != main_branch_id)
}

impl VersionState {
    /// The state on disk, plus any version ids an older CLI left in
    /// `agents.json`. Those are no longer written there, so they are copied
    /// here before the next save of `agents.json` drops them.
    pub fn load(registry: &AgentsConfig) -> Self {
        let mut state: Self = project::resolve_in_project(STATE_FILE)
            .and_then(|path| project::read_json(&path))
            .unwrap_or_default();
        state.seed(registry);
        state
    }

    /// Take the version ids still in `agents.json` for anything not recorded
    /// here yet. A version already recorded is newer, and wins.
    fn seed(&mut self, registry: &AgentsConfig) {
        for agent in &registry.agents {
            let Some(agent_id) = agent.id.as_deref() else {
                continue;
            };
            if let Some(version_id) = agent.version_id.as_deref() {
                self.set_if_absent(agent_id, None, version_id);
            }
            for branch in agent.branches.iter().flat_map(|b| b.values()) {
                if let Some(version_id) = branch.version_id.as_deref() {
                    self.set_if_absent(agent_id, Some(&branch.branch_id), version_id);
                }
            }
        }
    }

    pub fn get(&self, agent_id: &str, branch_id: Option<&str>) -> Option<&str> {
        self.versions
            .get(&key(agent_id, branch_id))
            .map(String::as_str)
    }

    pub fn set(&mut self, agent_id: &str, branch_id: Option<&str>, version_id: &str) {
        let previous = self
            .versions
            .insert(key(agent_id, branch_id), version_id.to_string());
        if previous.as_deref() != Some(version_id) {
            self.dirty = true;
        }
    }

    fn set_if_absent(&mut self, agent_id: &str, branch_id: Option<&str>, version_id: &str) {
        if self.get(agent_id, branch_id).is_none() {
            self.set(agent_id, branch_id, version_id);
        }
    }

    /// Write the state back if it changed.
    pub fn save(&self) -> Result<(), CliError> {
        if !self.dirty {
            return Ok(());
        }
        project::write_json(&project::resolve_in_project(STATE_FILE)?, self)?;
        project::create_text_in_project(STATE_GITIGNORE, "*\n")
    }

    /// [`Self::save`], for callers whose work already succeeded: losing the
    /// cache only costs the next push one more lookup, so it warns instead of
    /// failing the command.
    pub fn save_or_warn(&self) {
        if let Err(e) = self.save() {
            println!("⚠ Could not save {STATE_FILE}: {e}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::project::{AgentDefinition, BranchDefinition};

    fn registry(version_id: Option<&str>, branch_version: Option<&str>) -> AgentsConfig {
        AgentsConfig {
            agents: vec![AgentDefinition {
                config: "agent_configs/a.json".to_string(),
                id: Some("agent_1".to_string()),
                branch_id: None,
                version_id: version_id.map(String::from),
                branches: Some(BTreeMap::from([(
                    "beta".to_string(),
                    BranchDefinition {
                        config: "agent_configs/a.beta.json".to_string(),
                        branch_id: "agtbrch_beta".to_string(),
                        version_id: branch_version.map(String::from),
                    },
                )])),
            }],
        }
    }

    #[test]
    fn main_and_branch_versions_are_kept_apart() {
        let mut state = VersionState::default();
        state.set("agent_1", None, "ver_main");
        state.set("agent_1", Some("agtbrch_beta"), "ver_beta");
        assert_eq!(state.get("agent_1", None), Some("ver_main"));
        assert_eq!(state.get("agent_1", Some("agtbrch_beta")), Some("ver_beta"));
        assert_eq!(state.get("agent_2", None), None);
    }

    #[test]
    fn a_recorded_version_wins_over_one_left_in_agents_json() {
        let mut state = VersionState::default();
        state.set("agent_1", None, "ver_new");
        state.seed(&registry(Some("ver_old"), Some("ver_beta_old")));
        assert_eq!(state.get("agent_1", None), Some("ver_new"));
        assert_eq!(
            state.get("agent_1", Some("agtbrch_beta")),
            Some("ver_beta_old")
        );
    }

    #[test]
    fn the_main_branch_shares_the_agents_own_entry() {
        let main = Some("agtbrch_main");
        assert_eq!(state_branch(None, main), None);
        assert_eq!(state_branch(Some("agtbrch_main"), main), None);
        assert_eq!(state_branch(Some("agtbrch_beta"), main), Some("agtbrch_beta"));
        // Main unknown: a named branch keeps its own entry.
        assert_eq!(state_branch(Some("agtbrch_main"), None), Some("agtbrch_main"));
    }

    #[test]
    fn setting_the_same_version_again_is_not_a_change() {
        let mut state = VersionState::default();
        state.set("agent_1", None, "ver_1");
        state.dirty = false;
        state.set("agent_1", None, "ver_1");
        assert!(!state.dirty);
        state.set("agent_1", None, "ver_2");
        assert!(state.dirty);
    }
}
