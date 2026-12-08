pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListKnowledgeGapsParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub smb_tool_type: Option<String>,
}

impl ListKnowledgeGapsParams {
    pub fn builder() -> ListKnowledgeGapsParamsBuilder {
        <ListKnowledgeGapsParamsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListKnowledgeGapsParamsBuilder {
    smb_tool_type: Option<String>,
}

impl ListKnowledgeGapsParamsBuilder {
    pub fn smb_tool_type(mut self, value: impl Into<String>) -> Self {
        self.smb_tool_type = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ListKnowledgeGapsParams`].
    pub fn build(self) -> Result<ListKnowledgeGapsParams, BuildError> {
        Ok(ListKnowledgeGapsParams {
            smb_tool_type: self.smb_tool_type,
        })
    }
}
