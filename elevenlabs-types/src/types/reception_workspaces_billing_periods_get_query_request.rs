pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Query parameters for get
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ReceptionWorkspacesBillingPeriodsGetQueryRequest {
    /// The latest N closed periods per workspace. Give this or `ended_after_unix`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub periods: Option<i64>,
    /// Closed periods that ended at or after this time, at most 366 days ago. Give this or `periods`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ended_after_unix: Option<i64>,
}

impl ReceptionWorkspacesBillingPeriodsGetQueryRequest {
    pub fn builder() -> ReceptionWorkspacesBillingPeriodsGetQueryRequestBuilder {
        <ReceptionWorkspacesBillingPeriodsGetQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ReceptionWorkspacesBillingPeriodsGetQueryRequestBuilder {
    periods: Option<i64>,
    ended_after_unix: Option<i64>,
}

impl ReceptionWorkspacesBillingPeriodsGetQueryRequestBuilder {
    pub fn periods(mut self, value: i64) -> Self {
        self.periods = Some(value);
        self
    }

    pub fn ended_after_unix(mut self, value: i64) -> Self {
        self.ended_after_unix = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ReceptionWorkspacesBillingPeriodsGetQueryRequest`].
    pub fn build(self) -> Result<ReceptionWorkspacesBillingPeriodsGetQueryRequest, BuildError> {
        Ok(ReceptionWorkspacesBillingPeriodsGetQueryRequest {
            periods: self.periods,
            ended_after_unix: self.ended_after_unix,
        })
    }
}

