pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct MarkActivityReadParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub smb_tool_type: Option<String>,
}

impl MarkActivityReadParams {
    pub fn builder() -> MarkActivityReadParamsBuilder {
        <MarkActivityReadParamsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MarkActivityReadParamsBuilder {
    smb_tool_type: Option<String>,
}

impl MarkActivityReadParamsBuilder {
    pub fn smb_tool_type(mut self, value: impl Into<String>) -> Self {
        self.smb_tool_type = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`MarkActivityReadParams`].
    pub fn build(self) -> Result<MarkActivityReadParams, BuildError> {
        Ok(MarkActivityReadParams {
            smb_tool_type: self.smb_tool_type,
        })
    }
}
