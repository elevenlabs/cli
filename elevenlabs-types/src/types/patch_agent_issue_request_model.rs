pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PatchAgentIssueRequestModel {
    /// If provided, updates the agent issue's title. Omit to leave unchanged.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// If provided, updates the agent issue's description. Omit to leave unchanged.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub qa_comment: Option<String>,
    /// If provided, updates the agent issue's status. Omit to leave unchanged.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<AgentIssueStatus>,
    /// If provided, updates who is responsible for resolving this agent issue. Must be a workspace member with at least viewer access to the agent. Pass null to unassign. Omit to leave unchanged.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub assignee_user_id: Option<String>,
    /// If provided, updates how urgently the agent issue needs attention. Pass null to clear it. Omit to leave unchanged.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub priority: Option<AgentIssuePriority>,
    /// If provided, replaces the agent issue's labels with this list. Pass an empty list to remove them all. Omit to leave unchanged. Each label is trimmed and must be 1 to 50 characters; duplicates are dropped.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub labels: Option<Vec<String>>,
}

impl PatchAgentIssueRequestModel {
    pub fn builder() -> PatchAgentIssueRequestModelBuilder {
        <PatchAgentIssueRequestModelBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PatchAgentIssueRequestModelBuilder {
    title: Option<String>,
    qa_comment: Option<String>,
    status: Option<AgentIssueStatus>,
    assignee_user_id: Option<String>,
    priority: Option<AgentIssuePriority>,
    labels: Option<Vec<String>>,
}

impl PatchAgentIssueRequestModelBuilder {
    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    pub fn qa_comment(mut self, value: impl Into<String>) -> Self {
        self.qa_comment = Some(value.into());
        self
    }

    pub fn status(mut self, value: AgentIssueStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn assignee_user_id(mut self, value: impl Into<String>) -> Self {
        self.assignee_user_id = Some(value.into());
        self
    }

    pub fn priority(mut self, value: AgentIssuePriority) -> Self {
        self.priority = Some(value);
        self
    }

    pub fn labels(mut self, value: Vec<String>) -> Self {
        self.labels = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PatchAgentIssueRequestModel`].
    pub fn build(self) -> Result<PatchAgentIssueRequestModel, BuildError> {
        Ok(PatchAgentIssueRequestModel {
            title: self.title,
            qa_comment: self.qa_comment,
            status: self.status,
            assignee_user_id: self.assignee_user_id,
            priority: self.priority,
            labels: self.labels,
        })
    }
}
