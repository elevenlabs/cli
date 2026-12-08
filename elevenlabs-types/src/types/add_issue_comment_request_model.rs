pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AddIssueCommentRequestModel {
    /// A comment discussing how to resolve the agent issue.
    #[serde(default)]
    pub comment: String,
}

impl AddIssueCommentRequestModel {
    pub fn builder() -> AddIssueCommentRequestModelBuilder {
        <AddIssueCommentRequestModelBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AddIssueCommentRequestModelBuilder {
    comment: Option<String>,
}

impl AddIssueCommentRequestModelBuilder {
    pub fn comment(mut self, value: impl Into<String>) -> Self {
        self.comment = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`AddIssueCommentRequestModel`].
    /// This method will fail if any of the following fields are not set:
    /// - [`comment`](AddIssueCommentRequestModelBuilder::comment)
    pub fn build(self) -> Result<AddIssueCommentRequestModel, BuildError> {
        Ok(AddIssueCommentRequestModel {
            comment: self.comment.ok_or_else(|| BuildError::missing_field("comment"))?,
        })
    }
}
