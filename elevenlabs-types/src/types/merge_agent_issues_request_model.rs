pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct MergeAgentIssuesRequestModel {
    /// Open issues of the same agent to fold into this one. They are kept with status 'merged', pointing at this issue.
    #[serde(default)]
    pub source_issue_ids: Vec<String>,
    /// Deprecated: use `source_issue_ids`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_ticket_ids: Option<Vec<String>>,
}

impl MergeAgentIssuesRequestModel {
    pub fn builder() -> MergeAgentIssuesRequestModelBuilder {
        <MergeAgentIssuesRequestModelBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MergeAgentIssuesRequestModelBuilder {
    source_issue_ids: Option<Vec<String>>,
    source_ticket_ids: Option<Vec<String>>,
}

impl MergeAgentIssuesRequestModelBuilder {
    pub fn source_issue_ids(mut self, value: Vec<String>) -> Self {
        self.source_issue_ids = Some(value);
        self
    }

    pub fn source_ticket_ids(mut self, value: Vec<String>) -> Self {
        self.source_ticket_ids = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`MergeAgentIssuesRequestModel`].
    /// This method will fail if any of the following fields are not set:
    /// - [`source_issue_ids`](MergeAgentIssuesRequestModelBuilder::source_issue_ids)
    pub fn build(self) -> Result<MergeAgentIssuesRequestModel, BuildError> {
        Ok(MergeAgentIssuesRequestModel {
            source_issue_ids: self.source_issue_ids.ok_or_else(|| BuildError::missing_field("source_issue_ids"))?,
            source_ticket_ids: self.source_ticket_ids,
        })
    }
}
