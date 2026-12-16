pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ResellerWorkspaceUsage {
    #[serde(default)]
    pub channels: Vec<ResellerChannelUsage>,
    #[serde(default)]
    pub llm_tokens: Vec<ResellerLlmTokenUsage>,
    #[serde(default)]
    pub workspace_id: String,
    #[serde(default)]
    pub business_name: String,
    /// Your own key-value pairs for the workspace.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<HashMap<String, String>>,
    /// Numbers assigned to the business's receptionists now.
    #[serde(default)]
    pub phone_numbers: Vec<String>,
    /// The business's totals split by receptionist.
    #[serde(default)]
    pub receptionists: Vec<ResellerReceptionistUsage>,
}

impl ResellerWorkspaceUsage {
    pub fn builder() -> ResellerWorkspaceUsageBuilder {
        <ResellerWorkspaceUsageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ResellerWorkspaceUsageBuilder {
    channels: Option<Vec<ResellerChannelUsage>>,
    llm_tokens: Option<Vec<ResellerLlmTokenUsage>>,
    workspace_id: Option<String>,
    business_name: Option<String>,
    metadata: Option<HashMap<String, String>>,
    phone_numbers: Option<Vec<String>>,
    receptionists: Option<Vec<ResellerReceptionistUsage>>,
}

impl ResellerWorkspaceUsageBuilder {
    pub fn channels(mut self, value: Vec<ResellerChannelUsage>) -> Self {
        self.channels = Some(value);
        self
    }

    pub fn llm_tokens(mut self, value: Vec<ResellerLlmTokenUsage>) -> Self {
        self.llm_tokens = Some(value);
        self
    }

    pub fn workspace_id(mut self, value: impl Into<String>) -> Self {
        self.workspace_id = Some(value.into());
        self
    }

    pub fn business_name(mut self, value: impl Into<String>) -> Self {
        self.business_name = Some(value.into());
        self
    }

    pub fn metadata(mut self, value: HashMap<String, String>) -> Self {
        self.metadata = Some(value);
        self
    }

    pub fn phone_numbers(mut self, value: Vec<String>) -> Self {
        self.phone_numbers = Some(value);
        self
    }

    pub fn receptionists(mut self, value: Vec<ResellerReceptionistUsage>) -> Self {
        self.receptionists = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ResellerWorkspaceUsage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`channels`](ResellerWorkspaceUsageBuilder::channels)
    /// - [`llm_tokens`](ResellerWorkspaceUsageBuilder::llm_tokens)
    /// - [`workspace_id`](ResellerWorkspaceUsageBuilder::workspace_id)
    /// - [`business_name`](ResellerWorkspaceUsageBuilder::business_name)
    /// - [`phone_numbers`](ResellerWorkspaceUsageBuilder::phone_numbers)
    /// - [`receptionists`](ResellerWorkspaceUsageBuilder::receptionists)
    pub fn build(self) -> Result<ResellerWorkspaceUsage, BuildError> {
        Ok(ResellerWorkspaceUsage {
            channels: self.channels.ok_or_else(|| BuildError::missing_field("channels"))?,
            llm_tokens: self.llm_tokens.ok_or_else(|| BuildError::missing_field("llm_tokens"))?,
            workspace_id: self.workspace_id.ok_or_else(|| BuildError::missing_field("workspace_id"))?,
            business_name: self.business_name.ok_or_else(|| BuildError::missing_field("business_name"))?,
            metadata: self.metadata,
            phone_numbers: self.phone_numbers.ok_or_else(|| BuildError::missing_field("phone_numbers"))?,
            receptionists: self.receptionists.ok_or_else(|| BuildError::missing_field("receptionists"))?,
        })
    }
}
