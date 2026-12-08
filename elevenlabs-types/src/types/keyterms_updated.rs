pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct KeytermsUpdated {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_type: Option<String>,
    /// Zero-based audio channel index, present on multichannel sessions.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_index: Option<i64>,
    #[serde(default)]
    pub keyterm_count: i64,
}

impl KeytermsUpdated {
    pub fn builder() -> KeytermsUpdatedBuilder {
        <KeytermsUpdatedBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct KeytermsUpdatedBuilder {
    message_type: Option<String>,
    channel_index: Option<i64>,
    keyterm_count: Option<i64>,
}

impl KeytermsUpdatedBuilder {
    pub fn message_type(mut self, value: impl Into<String>) -> Self {
        self.message_type = Some(value.into());
        self
    }

    pub fn channel_index(mut self, value: i64) -> Self {
        self.channel_index = Some(value);
        self
    }

    pub fn keyterm_count(mut self, value: i64) -> Self {
        self.keyterm_count = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`KeytermsUpdated`].
    /// This method will fail if any of the following fields are not set:
    /// - [`keyterm_count`](KeytermsUpdatedBuilder::keyterm_count)
    pub fn build(self) -> Result<KeytermsUpdated, BuildError> {
        Ok(KeytermsUpdated {
            message_type: self.message_type,
            channel_index: self.channel_index,
            keyterm_count: self.keyterm_count.ok_or_else(|| BuildError::missing_field("keyterm_count"))?,
        })
    }
}
