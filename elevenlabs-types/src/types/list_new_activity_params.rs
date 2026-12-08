pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListNewActivityParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub smb_tool_type: Option<String>,
}

impl ListNewActivityParams {
    pub fn builder() -> ListNewActivityParamsBuilder {
        <ListNewActivityParamsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListNewActivityParamsBuilder {
    smb_tool_type: Option<String>,
}

impl ListNewActivityParamsBuilder {
    pub fn smb_tool_type(mut self, value: impl Into<String>) -> Self {
        self.smb_tool_type = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ListNewActivityParams`].
    pub fn build(self) -> Result<ListNewActivityParams, BuildError> {
        Ok(ListNewActivityParams {
            smb_tool_type: self.smb_tool_type,
        })
    }
}
