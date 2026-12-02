pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ExportUserMemoryResponseModel {
    /// ID of the agent whose memory was exported.
    #[serde(default)]
    pub agent_id: String,
    /// ID of the end user the export is about.
    #[serde(default)]
    pub user_id: String,
    /// When the export was taken.
    #[serde(default)]
    pub exported_at_unix_secs: i64,
    /// Everything the agent remembers about the user, by who or what it is about, the user first. Includes what is no longer believed.
    #[serde(default)]
    pub entities: Vec<RenderedUserMemoryEntity>,
}

impl ExportUserMemoryResponseModel {
    pub fn builder() -> ExportUserMemoryResponseModelBuilder {
        <ExportUserMemoryResponseModelBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ExportUserMemoryResponseModelBuilder {
    agent_id: Option<String>,
    user_id: Option<String>,
    exported_at_unix_secs: Option<i64>,
    entities: Option<Vec<RenderedUserMemoryEntity>>,
}

impl ExportUserMemoryResponseModelBuilder {
    pub fn agent_id(mut self, value: impl Into<String>) -> Self {
        self.agent_id = Some(value.into());
        self
    }

    pub fn user_id(mut self, value: impl Into<String>) -> Self {
        self.user_id = Some(value.into());
        self
    }

    pub fn exported_at_unix_secs(mut self, value: i64) -> Self {
        self.exported_at_unix_secs = Some(value);
        self
    }

    pub fn entities(mut self, value: Vec<RenderedUserMemoryEntity>) -> Self {
        self.entities = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ExportUserMemoryResponseModel`].
    /// This method will fail if any of the following fields are not set:
    /// - [`agent_id`](ExportUserMemoryResponseModelBuilder::agent_id)
    /// - [`user_id`](ExportUserMemoryResponseModelBuilder::user_id)
    /// - [`exported_at_unix_secs`](ExportUserMemoryResponseModelBuilder::exported_at_unix_secs)
    /// - [`entities`](ExportUserMemoryResponseModelBuilder::entities)
    pub fn build(self) -> Result<ExportUserMemoryResponseModel, BuildError> {
        Ok(ExportUserMemoryResponseModel {
            agent_id: self.agent_id.ok_or_else(|| BuildError::missing_field("agent_id"))?,
            user_id: self.user_id.ok_or_else(|| BuildError::missing_field("user_id"))?,
            exported_at_unix_secs: self.exported_at_unix_secs.ok_or_else(|| BuildError::missing_field("exported_at_unix_secs"))?,
            entities: self.entities.ok_or_else(|| BuildError::missing_field("entities"))?,
        })
    }
}
