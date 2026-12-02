pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AddLeadsResponse {
    pub campaign: CampaignResponse,
    /// Recipients the campaign didn't have yet.
    #[serde(default)]
    pub added: i64,
}

impl AddLeadsResponse {
    pub fn builder() -> AddLeadsResponseBuilder {
        <AddLeadsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AddLeadsResponseBuilder {
    campaign: Option<CampaignResponse>,
    added: Option<i64>,
}

impl AddLeadsResponseBuilder {
    pub fn campaign(mut self, value: CampaignResponse) -> Self {
        self.campaign = Some(value);
        self
    }

    pub fn added(mut self, value: i64) -> Self {
        self.added = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AddLeadsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`campaign`](AddLeadsResponseBuilder::campaign)
    /// - [`added`](AddLeadsResponseBuilder::added)
    pub fn build(self) -> Result<AddLeadsResponse, BuildError> {
        Ok(AddLeadsResponse {
            campaign: self.campaign.ok_or_else(|| BuildError::missing_field("campaign"))?,
            added: self.added.ok_or_else(|| BuildError::missing_field("added"))?,
        })
    }
}
