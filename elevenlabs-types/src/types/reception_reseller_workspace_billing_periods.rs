pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ReceptionResellerWorkspaceBillingPeriods {
    #[serde(default)]
    pub workspace_id: String,
    #[serde(default)]
    pub business_name: String,
    /// Your own key-value pairs for the workspace.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<HashMap<String, String>>,
    /// Closed periods, newest first.
    #[serde(default)]
    pub periods: Vec<ReceptionResellerBillingPeriod>,
}

impl ReceptionResellerWorkspaceBillingPeriods {
    pub fn builder() -> ReceptionResellerWorkspaceBillingPeriodsBuilder {
        <ReceptionResellerWorkspaceBillingPeriodsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ReceptionResellerWorkspaceBillingPeriodsBuilder {
    workspace_id: Option<String>,
    business_name: Option<String>,
    metadata: Option<HashMap<String, String>>,
    periods: Option<Vec<ReceptionResellerBillingPeriod>>,
}

impl ReceptionResellerWorkspaceBillingPeriodsBuilder {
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

    pub fn periods(mut self, value: Vec<ReceptionResellerBillingPeriod>) -> Self {
        self.periods = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ReceptionResellerWorkspaceBillingPeriods`].
    /// This method will fail if any of the following fields are not set:
    /// - [`workspace_id`](ReceptionResellerWorkspaceBillingPeriodsBuilder::workspace_id)
    /// - [`business_name`](ReceptionResellerWorkspaceBillingPeriodsBuilder::business_name)
    /// - [`periods`](ReceptionResellerWorkspaceBillingPeriodsBuilder::periods)
    pub fn build(self) -> Result<ReceptionResellerWorkspaceBillingPeriods, BuildError> {
        Ok(ReceptionResellerWorkspaceBillingPeriods {
            workspace_id: self.workspace_id.ok_or_else(|| BuildError::missing_field("workspace_id"))?,
            business_name: self.business_name.ok_or_else(|| BuildError::missing_field("business_name"))?,
            metadata: self.metadata,
            periods: self.periods.ok_or_else(|| BuildError::missing_field("periods"))?,
        })
    }
}
