pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateConversationGroupRequestModel {
    /// Name of the conversation group. Names are unique per workspace, ignoring case and extra whitespace, and at most 64 characters.
    #[serde(default)]
    pub title: String,
    /// Optional description of the conversation group.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

impl CreateConversationGroupRequestModel {
    pub fn builder() -> CreateConversationGroupRequestModelBuilder {
        <CreateConversationGroupRequestModelBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateConversationGroupRequestModelBuilder {
    title: Option<String>,
    description: Option<String>,
}

impl CreateConversationGroupRequestModelBuilder {
    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateConversationGroupRequestModel`].
    /// This method will fail if any of the following fields are not set:
    /// - [`title`](CreateConversationGroupRequestModelBuilder::title)
    pub fn build(self) -> Result<CreateConversationGroupRequestModel, BuildError> {
        Ok(CreateConversationGroupRequestModel {
            title: self.title.ok_or_else(|| BuildError::missing_field("title"))?,
            description: self.description,
        })
    }
}

