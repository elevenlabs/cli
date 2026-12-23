pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Query parameters for list
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ReceptionWorkspacesBillingPeriodsListQueryRequest {
    /// The latest N closed periods per workspace. Give this or `ended_after_unix`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub periods: Option<i64>,
    /// Closed periods that ended at or after this time, at most 366 days ago. Give this or `periods`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ended_after_unix: Option<i64>,
    /// Pagination cursor from previous response
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// Number of workspaces per page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
}

impl ReceptionWorkspacesBillingPeriodsListQueryRequest {
    pub fn builder() -> ReceptionWorkspacesBillingPeriodsListQueryRequestBuilder {
        <ReceptionWorkspacesBillingPeriodsListQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ReceptionWorkspacesBillingPeriodsListQueryRequestBuilder {
    periods: Option<i64>,
    ended_after_unix: Option<i64>,
    cursor: Option<String>,
    page_size: Option<i64>,
}

impl ReceptionWorkspacesBillingPeriodsListQueryRequestBuilder {
    pub fn periods(mut self, value: i64) -> Self {
        self.periods = Some(value);
        self
    }

    pub fn ended_after_unix(mut self, value: i64) -> Self {
        self.ended_after_unix = Some(value);
        self
    }

    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }

    pub fn page_size(mut self, value: i64) -> Self {
        self.page_size = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ReceptionWorkspacesBillingPeriodsListQueryRequest`].
    pub fn build(self) -> Result<ReceptionWorkspacesBillingPeriodsListQueryRequest, BuildError> {
        Ok(ReceptionWorkspacesBillingPeriodsListQueryRequest {
            periods: self.periods,
            ended_after_unix: self.ended_after_unix,
            cursor: self.cursor,
            page_size: self.page_size,
        })
    }
}

