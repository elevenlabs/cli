pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct AgentResponseMetadataClientEventData {
    #[serde(default)]
    pub metadata: HashMap<String, serde_json::Value>,
    #[serde(default)]
    pub event_id: i64,
}

impl AgentResponseMetadataClientEventData {
    pub fn builder() -> AgentResponseMetadataClientEventDataBuilder {
        <AgentResponseMetadataClientEventDataBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AgentResponseMetadataClientEventDataBuilder {
    metadata: Option<HashMap<String, serde_json::Value>>,
    event_id: Option<i64>,
}

impl AgentResponseMetadataClientEventDataBuilder {
    pub fn metadata(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.metadata = Some(value);
        self
    }

    pub fn event_id(mut self, value: i64) -> Self {
        self.event_id = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AgentResponseMetadataClientEventData`].
    /// This method will fail if any of the following fields are not set:
    /// - [`metadata`](AgentResponseMetadataClientEventDataBuilder::metadata)
    /// - [`event_id`](AgentResponseMetadataClientEventDataBuilder::event_id)
    pub fn build(self) -> Result<AgentResponseMetadataClientEventData, BuildError> {
        Ok(AgentResponseMetadataClientEventData {
            metadata: self.metadata.ok_or_else(|| BuildError::missing_field("metadata"))?,
            event_id: self.event_id.ok_or_else(|| BuildError::missing_field("event_id"))?,
        })
    }
}
