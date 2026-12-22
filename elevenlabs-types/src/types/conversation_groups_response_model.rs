pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ConversationGroupsResponseModel {
    #[serde(default)]
    pub conversation_groups: Vec<ConversationGroupResponseModel>,
    /// Cursor to pass to the next request to fetch the following page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_cursor: Option<String>,
    /// Whether more conversation groups are available beyond this page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_more: Option<bool>,
}

impl ConversationGroupsResponseModel {
    pub fn builder() -> ConversationGroupsResponseModelBuilder {
        <ConversationGroupsResponseModelBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ConversationGroupsResponseModelBuilder {
    conversation_groups: Option<Vec<ConversationGroupResponseModel>>,
    next_cursor: Option<String>,
    has_more: Option<bool>,
}

impl ConversationGroupsResponseModelBuilder {
    pub fn conversation_groups(mut self, value: Vec<ConversationGroupResponseModel>) -> Self {
        self.conversation_groups = Some(value);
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

    /// Consumes the builder and constructs a [`ConversationGroupsResponseModel`].
    /// This method will fail if any of the following fields are not set:
    /// - [`conversation_groups`](ConversationGroupsResponseModelBuilder::conversation_groups)
    pub fn build(self) -> Result<ConversationGroupsResponseModel, BuildError> {
        Ok(ConversationGroupsResponseModel {
            conversation_groups: self.conversation_groups.ok_or_else(|| BuildError::missing_field("conversation_groups"))?,
            next_cursor: self.next_cursor,
            has_more: self.has_more,
        })
    }
}
