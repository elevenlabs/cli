pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// The conversation's usage, in the same shape as the usage API.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ReceptionConversationUsage {
    #[serde(default)]
    pub channels: Vec<ResellerChannelUsage>,
    #[serde(default)]
    pub llm_tokens: Vec<ResellerLlmTokenUsage>,
    /// Where the usage stood against the plan's allowance; null when the conversation drew nothing or ended before this was recorded.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<ReceptionUsageState>,
}

impl ReceptionConversationUsage {
    pub fn builder() -> ReceptionConversationUsageBuilder {
        <ReceptionConversationUsageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ReceptionConversationUsageBuilder {
    channels: Option<Vec<ResellerChannelUsage>>,
    llm_tokens: Option<Vec<ResellerLlmTokenUsage>>,
    state: Option<ReceptionUsageState>,
}

impl ReceptionConversationUsageBuilder {
    pub fn channels(mut self, value: Vec<ResellerChannelUsage>) -> Self {
        self.channels = Some(value);
        self
    }

    pub fn llm_tokens(mut self, value: Vec<ResellerLlmTokenUsage>) -> Self {
        self.llm_tokens = Some(value);
        self
    }

    pub fn state(mut self, value: ReceptionUsageState) -> Self {
        self.state = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ReceptionConversationUsage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`channels`](ReceptionConversationUsageBuilder::channels)
    /// - [`llm_tokens`](ReceptionConversationUsageBuilder::llm_tokens)
    pub fn build(self) -> Result<ReceptionConversationUsage, BuildError> {
        Ok(ReceptionConversationUsage {
            channels: self.channels.ok_or_else(|| BuildError::missing_field("channels"))?,
            llm_tokens: self.llm_tokens.ok_or_else(|| BuildError::missing_field("llm_tokens"))?,
            state: self.state,
        })
    }
}
