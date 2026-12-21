pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ReceptionConversationDetail {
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
    pub direction: Option<ReceptionConversationDetailDirection>,
    /// The telephony provider's id for the inbound leg, e.g. the Twilio CallSid; null off the phone.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_sid: Option<String>,
    pub status: ReceptionConversationDetailStatus,
    #[serde(default)]
    pub start_time_unix_secs: i64,
    #[serde(default)]
    pub call_duration_secs: i64,
    #[serde(default)]
    pub usage: ReceptionConversationUsage,
    #[serde(default)]
    pub analysis: ReceptionConversationAnalysis,
    #[serde(default)]
    pub recording_available: bool,
    #[serde(default)]
    pub transcript: Vec<ReceptionTranscriptTurn>,
    /// Messages the caller left on the conversation.
    #[serde(default)]
    pub messages: Vec<ReceptionConversationCallerMessage>,
    /// Questions the receptionist could not answer on the conversation.
    #[serde(default)]
    pub knowledge_gaps: Vec<ReceptionConversationKnowledgeGap>,
}

impl ReceptionConversationDetail {
    pub fn builder() -> ReceptionConversationDetailBuilder {
        <ReceptionConversationDetailBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ReceptionConversationDetailBuilder {
    conversation_id: Option<String>,
    workspace_id: Option<String>,
    agent_id: Option<String>,
    channel: Option<UsageChannel>,
    direction: Option<ReceptionConversationDetailDirection>,
    call_sid: Option<String>,
    status: Option<ReceptionConversationDetailStatus>,
    start_time_unix_secs: Option<i64>,
    call_duration_secs: Option<i64>,
    usage: Option<ReceptionConversationUsage>,
    analysis: Option<ReceptionConversationAnalysis>,
    recording_available: Option<bool>,
    transcript: Option<Vec<ReceptionTranscriptTurn>>,
    messages: Option<Vec<ReceptionConversationCallerMessage>>,
    knowledge_gaps: Option<Vec<ReceptionConversationKnowledgeGap>>,
}

impl ReceptionConversationDetailBuilder {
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

    pub fn direction(mut self, value: ReceptionConversationDetailDirection) -> Self {
        self.direction = Some(value);
        self
    }

    pub fn call_sid(mut self, value: impl Into<String>) -> Self {
        self.call_sid = Some(value.into());
        self
    }

    pub fn status(mut self, value: ReceptionConversationDetailStatus) -> Self {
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

    pub fn recording_available(mut self, value: bool) -> Self {
        self.recording_available = Some(value);
        self
    }

    pub fn transcript(mut self, value: Vec<ReceptionTranscriptTurn>) -> Self {
        self.transcript = Some(value);
        self
    }

    pub fn messages(mut self, value: Vec<ReceptionConversationCallerMessage>) -> Self {
        self.messages = Some(value);
        self
    }

    pub fn knowledge_gaps(mut self, value: Vec<ReceptionConversationKnowledgeGap>) -> Self {
        self.knowledge_gaps = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ReceptionConversationDetail`].
    /// This method will fail if any of the following fields are not set:
    /// - [`conversation_id`](ReceptionConversationDetailBuilder::conversation_id)
    /// - [`workspace_id`](ReceptionConversationDetailBuilder::workspace_id)
    /// - [`agent_id`](ReceptionConversationDetailBuilder::agent_id)
    /// - [`channel`](ReceptionConversationDetailBuilder::channel)
    /// - [`status`](ReceptionConversationDetailBuilder::status)
    /// - [`start_time_unix_secs`](ReceptionConversationDetailBuilder::start_time_unix_secs)
    /// - [`call_duration_secs`](ReceptionConversationDetailBuilder::call_duration_secs)
    /// - [`usage`](ReceptionConversationDetailBuilder::usage)
    /// - [`analysis`](ReceptionConversationDetailBuilder::analysis)
    /// - [`recording_available`](ReceptionConversationDetailBuilder::recording_available)
    /// - [`transcript`](ReceptionConversationDetailBuilder::transcript)
    /// - [`messages`](ReceptionConversationDetailBuilder::messages)
    /// - [`knowledge_gaps`](ReceptionConversationDetailBuilder::knowledge_gaps)
    pub fn build(self) -> Result<ReceptionConversationDetail, BuildError> {
        Ok(ReceptionConversationDetail {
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
            recording_available: self.recording_available.ok_or_else(|| BuildError::missing_field("recording_available"))?,
            transcript: self.transcript.ok_or_else(|| BuildError::missing_field("transcript"))?,
            messages: self.messages.ok_or_else(|| BuildError::missing_field("messages"))?,
            knowledge_gaps: self.knowledge_gaps.ok_or_else(|| BuildError::missing_field("knowledge_gaps"))?,
        })
    }
}
