pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateManualIssueRequestModel {
    /// One-line headline shown in the issues list. Defaults to one derived from qa_comment.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// What the agent issue is about, e.g. a follow-up task for the agent.
    #[serde(default)]
    pub qa_comment: String,
    /// How urgently the agent issue needs attention.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub priority: Option<AgentIssuePriority>,
}

impl CreateManualIssueRequestModel {
    pub fn builder() -> CreateManualIssueRequestModelBuilder {
        <CreateManualIssueRequestModelBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateManualIssueRequestModelBuilder {
    title: Option<String>,
    qa_comment: Option<String>,
    priority: Option<AgentIssuePriority>,
}

impl CreateManualIssueRequestModelBuilder {
    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    pub fn qa_comment(mut self, value: impl Into<String>) -> Self {
        self.qa_comment = Some(value.into());
        self
    }

    pub fn priority(mut self, value: AgentIssuePriority) -> Self {
        self.priority = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateManualIssueRequestModel`].
    /// This method will fail if any of the following fields are not set:
    /// - [`qa_comment`](CreateManualIssueRequestModelBuilder::qa_comment)
    pub fn build(self) -> Result<CreateManualIssueRequestModel, BuildError> {
        Ok(CreateManualIssueRequestModel {
            title: self.title,
            qa_comment: self.qa_comment.ok_or_else(|| BuildError::missing_field("qa_comment"))?,
            priority: self.priority,
        })
    }
}
