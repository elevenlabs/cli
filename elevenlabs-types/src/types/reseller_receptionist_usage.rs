pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ResellerReceptionistUsage {
    #[serde(default)]
    pub channels: Vec<ResellerChannelUsage>,
    #[serde(default)]
    pub llm_tokens: Vec<ResellerLlmTokenUsage>,
    /// The receptionist; null for usage recorded before receptionists were stored.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agent_id: Option<String>,
}

impl ResellerReceptionistUsage {
    pub fn builder() -> ResellerReceptionistUsageBuilder {
        <ResellerReceptionistUsageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ResellerReceptionistUsageBuilder {
    channels: Option<Vec<ResellerChannelUsage>>,
    llm_tokens: Option<Vec<ResellerLlmTokenUsage>>,
    agent_id: Option<String>,
}

impl ResellerReceptionistUsageBuilder {
    pub fn channels(mut self, value: Vec<ResellerChannelUsage>) -> Self {
        self.channels = Some(value);
        self
    }

    pub fn llm_tokens(mut self, value: Vec<ResellerLlmTokenUsage>) -> Self {
        self.llm_tokens = Some(value);
        self
    }

    pub fn agent_id(mut self, value: impl Into<String>) -> Self {
        self.agent_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ResellerReceptionistUsage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`channels`](ResellerReceptionistUsageBuilder::channels)
    /// - [`llm_tokens`](ResellerReceptionistUsageBuilder::llm_tokens)
    pub fn build(self) -> Result<ResellerReceptionistUsage, BuildError> {
        Ok(ResellerReceptionistUsage {
            channels: self.channels.ok_or_else(|| BuildError::missing_field("channels"))?,
            llm_tokens: self.llm_tokens.ok_or_else(|| BuildError::missing_field("llm_tokens"))?,
            agent_id: self.agent_id,
        })
    }
}
