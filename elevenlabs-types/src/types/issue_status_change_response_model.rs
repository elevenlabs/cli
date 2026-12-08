pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct IssueStatusChangeResponseModel {
    pub status: AgentIssueStatus,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub changed_by_user_id: Option<String>,
    #[serde(default)]
    pub changed_at_unix_secs: i64,
}

impl IssueStatusChangeResponseModel {
    pub fn builder() -> IssueStatusChangeResponseModelBuilder {
        <IssueStatusChangeResponseModelBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct IssueStatusChangeResponseModelBuilder {
    status: Option<AgentIssueStatus>,
    changed_by_user_id: Option<String>,
    changed_at_unix_secs: Option<i64>,
}

impl IssueStatusChangeResponseModelBuilder {
    pub fn status(mut self, value: AgentIssueStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn changed_by_user_id(mut self, value: impl Into<String>) -> Self {
        self.changed_by_user_id = Some(value.into());
        self
    }

    pub fn changed_at_unix_secs(mut self, value: i64) -> Self {
        self.changed_at_unix_secs = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`IssueStatusChangeResponseModel`].
    /// This method will fail if any of the following fields are not set:
    /// - [`status`](IssueStatusChangeResponseModelBuilder::status)
    /// - [`changed_at_unix_secs`](IssueStatusChangeResponseModelBuilder::changed_at_unix_secs)
    pub fn build(self) -> Result<IssueStatusChangeResponseModel, BuildError> {
        Ok(IssueStatusChangeResponseModel {
            status: self.status.ok_or_else(|| BuildError::missing_field("status"))?,
            changed_by_user_id: self.changed_by_user_id,
            changed_at_unix_secs: self.changed_at_unix_secs.ok_or_else(|| BuildError::missing_field("changed_at_unix_secs"))?,
        })
    }
}
