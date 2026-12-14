pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ReceptionResellerWorkspacesBillingPeriodsResponse {
    #[serde(default)]
    pub workspaces: Vec<ReceptionResellerWorkspaceBillingPeriods>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_cursor: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_more: Option<bool>,
}

impl ReceptionResellerWorkspacesBillingPeriodsResponse {
    pub fn builder() -> ReceptionResellerWorkspacesBillingPeriodsResponseBuilder {
        <ReceptionResellerWorkspacesBillingPeriodsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ReceptionResellerWorkspacesBillingPeriodsResponseBuilder {
    workspaces: Option<Vec<ReceptionResellerWorkspaceBillingPeriods>>,
    next_cursor: Option<String>,
    has_more: Option<bool>,
}

impl ReceptionResellerWorkspacesBillingPeriodsResponseBuilder {
    pub fn workspaces(mut self, value: Vec<ReceptionResellerWorkspaceBillingPeriods>) -> Self {
        self.workspaces = Some(value);
        self
    }

    pub fn next_cursor(mut self, value: impl Into<String>) -> Self {
        self.next_cursor = Some(value.into());
        self
    }

    pub fn has_more(mut self, value: bool) -> Self {
        self.has_more = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ReceptionResellerWorkspacesBillingPeriodsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`workspaces`](ReceptionResellerWorkspacesBillingPeriodsResponseBuilder::workspaces)
    pub fn build(self) -> Result<ReceptionResellerWorkspacesBillingPeriodsResponse, BuildError> {
        Ok(ReceptionResellerWorkspacesBillingPeriodsResponse {
            workspaces: self.workspaces.ok_or_else(|| BuildError::missing_field("workspaces"))?,
            next_cursor: self.next_cursor,
            has_more: self.has_more,
        })
    }
}
