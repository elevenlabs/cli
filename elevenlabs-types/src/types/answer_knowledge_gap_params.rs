pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AnswerKnowledgeGapParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub smb_tool_type: Option<String>,
}

impl AnswerKnowledgeGapParams {
    pub fn builder() -> AnswerKnowledgeGapParamsBuilder {
        <AnswerKnowledgeGapParamsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AnswerKnowledgeGapParamsBuilder {
    smb_tool_type: Option<String>,
}

impl AnswerKnowledgeGapParamsBuilder {
    pub fn smb_tool_type(mut self, value: impl Into<String>) -> Self {
        self.smb_tool_type = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`AnswerKnowledgeGapParams`].
    pub fn build(self) -> Result<AnswerKnowledgeGapParams, BuildError> {
        Ok(AnswerKnowledgeGapParams {
            smb_tool_type: self.smb_tool_type,
        })
    }
}
