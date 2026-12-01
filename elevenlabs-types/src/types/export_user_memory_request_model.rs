pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ExportUserMemoryRequestModel {
    /// ID of the end user whose memory the agent is to export. Find it from the `user_id` your conversation initiation data sent with Find Agents User By Identity.
    #[serde(default)]
    pub user_id: String,
}

impl ExportUserMemoryRequestModel {
    pub fn builder() -> ExportUserMemoryRequestModelBuilder {
        <ExportUserMemoryRequestModelBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ExportUserMemoryRequestModelBuilder {
    user_id: Option<String>,
}

impl ExportUserMemoryRequestModelBuilder {
    pub fn user_id(mut self, value: impl Into<String>) -> Self {
        self.user_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ExportUserMemoryRequestModel`].
    /// This method will fail if any of the following fields are not set:
    /// - [`user_id`](ExportUserMemoryRequestModelBuilder::user_id)
    pub fn build(self) -> Result<ExportUserMemoryRequestModel, BuildError> {
        Ok(ExportUserMemoryRequestModel {
            user_id: self.user_id.ok_or_else(|| BuildError::missing_field("user_id"))?,
        })
    }
}

