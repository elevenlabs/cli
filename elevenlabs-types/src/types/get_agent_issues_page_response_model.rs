pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct GetAgentIssuesPageResponseModel {
    #[serde(default)]
    pub issues: Vec<AgentIssueResponseModel>,
    /// Deprecated: use `issues`.
    #[serde(default)]
    pub agent_conversation_tickets: Vec<AgentIssueResponseModel>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_cursor: Option<String>,
    #[serde(default)]
    pub has_more: bool,
}

impl GetAgentIssuesPageResponseModel {
    pub fn builder() -> GetAgentIssuesPageResponseModelBuilder {
        <GetAgentIssuesPageResponseModelBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetAgentIssuesPageResponseModelBuilder {
    issues: Option<Vec<AgentIssueResponseModel>>,
    agent_conversation_tickets: Option<Vec<AgentIssueResponseModel>>,
    next_cursor: Option<String>,
    has_more: Option<bool>,
}

impl GetAgentIssuesPageResponseModelBuilder {
    pub fn issues(mut self, value: Vec<AgentIssueResponseModel>) -> Self {
        self.issues = Some(value);
        self
    }

    pub fn agent_conversation_tickets(mut self, value: Vec<AgentIssueResponseModel>) -> Self {
        self.agent_conversation_tickets = Some(value);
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

    /// Consumes the builder and constructs a [`GetAgentIssuesPageResponseModel`].
    /// This method will fail if any of the following fields are not set:
    /// - [`issues`](GetAgentIssuesPageResponseModelBuilder::issues)
    /// - [`agent_conversation_tickets`](GetAgentIssuesPageResponseModelBuilder::agent_conversation_tickets)
    /// - [`has_more`](GetAgentIssuesPageResponseModelBuilder::has_more)
    pub fn build(self) -> Result<GetAgentIssuesPageResponseModel, BuildError> {
        Ok(GetAgentIssuesPageResponseModel {
            issues: self.issues.ok_or_else(|| BuildError::missing_field("issues"))?,
            agent_conversation_tickets: self.agent_conversation_tickets.ok_or_else(|| BuildError::missing_field("agent_conversation_tickets"))?,
            next_cursor: self.next_cursor,
            has_more: self.has_more.ok_or_else(|| BuildError::missing_field("has_more"))?,
        })
    }
}
