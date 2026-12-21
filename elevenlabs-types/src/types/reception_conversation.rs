pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ReceptionConversation {
    #[serde(default)]
    pub conversation_id: String,
    #[serde(default)]
    pub workspace_id: String,
    /// The receptionist that took the conversation.
    #[serde(default)]
    pub agent_id: String,
    pub channel: UsageChannel,
    /// Null off the phone.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub direction: Option<ReceptionConversationDirection>,
    /// The telephony provider's id for the inbound leg, e.g. the Twilio CallSid; null off the phone.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_sid: Option<String>,
    pub status: ReceptionConversationStatus,
    #[serde(default)]
    pub start_time_unix_secs: i64,
    #[serde(default)]
    pub call_duration_secs: i64,
    #[serde(default)]
    pub usage: ReceptionConversationUsage,
    #[serde(default)]
    pub analysis: ReceptionConversationAnalysis,
}

impl ReceptionConversation {
    pub fn builder() -> ReceptionConversationBuilder {
        <ReceptionConversationBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ReceptionConversationBuilder {
    conversation_id: Option<String>,
    workspace_id: Option<String>,
    agent_id: Option<String>,
    channel: Option<UsageChannel>,
    direction: Option<ReceptionConversationDirection>,
    call_sid: Option<String>,
    status: Option<ReceptionConversationStatus>,
    start_time_unix_secs: Option<i64>,
    call_duration_secs: Option<i64>,
    usage: Option<ReceptionConversationUsage>,
    analysis: Option<ReceptionConversationAnalysis>,
}

impl ReceptionConversationBuilder {
    pub fn conversation_id(mut self, value: impl Into<String>) -> Self {
        self.conversation_id = Some(value.into());
        self
    }

    pub fn workspace_id(mut self, value: impl Into<String>) -> Self {
        self.workspace_id = Some(value.into());
        self
    }

    pub fn agent_id(mut self, value: impl Into<String>) -> Self {
        self.agent_id = Some(value.into());
        self
    }

    pub fn channel(mut self, value: UsageChannel) -> Self {
        self.channel = Some(value);
        self
    }

    pub fn direction(mut self, value: ReceptionConversationDirection) -> Self {
        self.direction = Some(value);
        self
    }

    pub fn call_sid(mut self, value: impl Into<String>) -> Self {
        self.call_sid = Some(value.into());
        self
    }

    pub fn status(mut self, value: ReceptionConversationStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn start_time_unix_secs(mut self, value: i64) -> Self {
        self.start_time_unix_secs = Some(value);
        self
    }

    pub fn call_duration_secs(mut self, value: i64) -> Self {
        self.call_duration_secs = Some(value);
        self
    }

    pub fn usage(mut self, value: ReceptionConversationUsage) -> Self {
        self.usage = Some(value);
        self
    }

    pub fn analysis(mut self, value: ReceptionConversationAnalysis) -> Self {
        self.analysis = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ReceptionConversation`].
    /// This method will fail if any of the following fields are not set:
    /// - [`conversation_id`](ReceptionConversationBuilder::conversation_id)
    /// - [`workspace_id`](ReceptionConversationBuilder::workspace_id)
    /// - [`agent_id`](ReceptionConversationBuilder::agent_id)
    /// - [`channel`](ReceptionConversationBuilder::channel)
    /// - [`status`](ReceptionConversationBuilder::status)
    /// - [`start_time_unix_secs`](ReceptionConversationBuilder::start_time_unix_secs)
    /// - [`call_duration_secs`](ReceptionConversationBuilder::call_duration_secs)
    /// - [`usage`](ReceptionConversationBuilder::usage)
    /// - [`analysis`](ReceptionConversationBuilder::analysis)
    pub fn build(self) -> Result<ReceptionConversation, BuildError> {
        Ok(ReceptionConversation {
            conversation_id: self.conversation_id.ok_or_else(|| BuildError::missing_field("conversation_id"))?,
            workspace_id: self.workspace_id.ok_or_else(|| BuildError::missing_field("workspace_id"))?,
            agent_id: self.agent_id.ok_or_else(|| BuildError::missing_field("agent_id"))?,
            channel: self.channel.ok_or_else(|| BuildError::missing_field("channel"))?,
            direction: self.direction,
            call_sid: self.call_sid,
            status: self.status.ok_or_else(|| BuildError::missing_field("status"))?,
            start_time_unix_secs: self.start_time_unix_secs.ok_or_else(|| BuildError::missing_field("start_time_unix_secs"))?,
            call_duration_secs: self.call_duration_secs.ok_or_else(|| BuildError::missing_field("call_duration_secs"))?,
            usage: self.usage.ok_or_else(|| BuildError::missing_field("usage"))?,
            analysis: self.analysis.ok_or_else(|| BuildError::missing_field("analysis"))?,
        })
    }
}
