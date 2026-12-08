pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateAgentIssueRequestModel {
    /// Conversation this agent issue is about.
    #[serde(default)]
    pub conversation_id: String,
    /// One-line headline shown in the issues list. Defaults to one derived from the comments, falling back to the conversation's summary title. Ignored when the comment is added to the conversation's open issue.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// The problem this agent issue is about, covering the whole conversation rather than a single turn.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub qa_comment: Option<String>,
    /// Optional turn-level comments on what went wrong.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub turn_comments: Option<Vec<TurnCommentRequestModel>>,
    /// How urgently the agent issue needs attention. If the conversation already has an open issue, it is raised to this priority when lower.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub priority: Option<AgentIssuePriority>,
}

impl CreateAgentIssueRequestModel {
    pub fn builder() -> CreateAgentIssueRequestModelBuilder {
        <CreateAgentIssueRequestModelBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateAgentIssueRequestModelBuilder {
    conversation_id: Option<String>,
    title: Option<String>,
    qa_comment: Option<String>,
    turn_comments: Option<Vec<TurnCommentRequestModel>>,
    priority: Option<AgentIssuePriority>,
}

impl CreateAgentIssueRequestModelBuilder {
    pub fn conversation_id(mut self, value: impl Into<String>) -> Self {
        self.conversation_id = Some(value.into());
        self
    }

    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    pub fn qa_comment(mut self, value: impl Into<String>) -> Self {
        self.qa_comment = Some(value.into());
        self
    }

    pub fn turn_comments(mut self, value: Vec<TurnCommentRequestModel>) -> Self {
        self.turn_comments = Some(value);
        self
    }

    pub fn priority(mut self, value: AgentIssuePriority) -> Self {
        self.priority = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateAgentIssueRequestModel`].
    /// This method will fail if any of the following fields are not set:
    /// - [`conversation_id`](CreateAgentIssueRequestModelBuilder::conversation_id)
    pub fn build(self) -> Result<CreateAgentIssueRequestModel, BuildError> {
        Ok(CreateAgentIssueRequestModel {
            conversation_id: self.conversation_id.ok_or_else(|| BuildError::missing_field("conversation_id"))?,
            title: self.title,
            qa_comment: self.qa_comment,
            turn_comments: self.turn_comments,
            priority: self.priority,
        })
    }
}
