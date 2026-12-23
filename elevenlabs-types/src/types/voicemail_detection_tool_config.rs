pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// End the call when the agent detects a voicemail greeting instead of a human.
/// 
/// The agent can leave a spoken message before hanging up, run a saved tool
/// after the call ends, do both, or do neither.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct VoicemailDetectionToolConfig {
    /// Optional message to leave on voicemail when detected. If not provided, the call will end immediately when voicemail is detected. Supports dynamic variables (e.g., {{system__time}}, {{system__call_duration_secs}}, {{custom_variable}}).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voicemail_message: Option<String>,
    /// ID of an existing workspace webhook, integration webhook, or code tool. Set this on the agent, not a workflow node. When voicemail is detected, the agent collects the tool's inputs and runs it after the call ends, even if no voicemail_message is set. For example, select a tool that sends the recipient a WhatsApp message. Set to null for no follow-up. The tool does not run in simulations or in workspaces that require PCI compliance.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub follow_up_tool_id: Option<String>,
}

impl VoicemailDetectionToolConfig {
    pub fn builder() -> VoicemailDetectionToolConfigBuilder {
        <VoicemailDetectionToolConfigBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct VoicemailDetectionToolConfigBuilder {
    voicemail_message: Option<String>,
    follow_up_tool_id: Option<String>,
}

impl VoicemailDetectionToolConfigBuilder {
    pub fn voicemail_message(mut self, value: impl Into<String>) -> Self {
        self.voicemail_message = Some(value.into());
        self
    }

    pub fn follow_up_tool_id(mut self, value: impl Into<String>) -> Self {
        self.follow_up_tool_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`VoicemailDetectionToolConfig`].
    pub fn build(self) -> Result<VoicemailDetectionToolConfig, BuildError> {
        Ok(VoicemailDetectionToolConfig {
            voicemail_message: self.voicemail_message,
            follow_up_tool_id: self.follow_up_tool_id,
        })
    }
}
