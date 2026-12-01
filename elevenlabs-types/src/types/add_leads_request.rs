pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct AddLeadsRequest {
    /// Who to add. A recipient whose `id` the campaign already has is skipped, so retrying a request with ids is safe. Recipients without an `id` are always added.
    #[serde(default)]
    pub recipients: Vec<SubmitCampaignRecipient>,
}

impl AddLeadsRequest {
    pub fn builder() -> AddLeadsRequestBuilder {
        <AddLeadsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AddLeadsRequestBuilder {
    recipients: Option<Vec<SubmitCampaignRecipient>>,
}

impl AddLeadsRequestBuilder {
    pub fn recipients(mut self, value: Vec<SubmitCampaignRecipient>) -> Self {
        self.recipients = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AddLeadsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`recipients`](AddLeadsRequestBuilder::recipients)
    pub fn build(self) -> Result<AddLeadsRequest, BuildError> {
        Ok(AddLeadsRequest {
            recipients: self.recipients.ok_or_else(|| BuildError::missing_field("recipients"))?,
        })
    }
}

