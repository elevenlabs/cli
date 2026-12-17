pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TurnResumed {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_type: Option<String>,
    /// Zero-based audio channel index, present on multichannel sessions.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_index: Option<i64>,
    #[serde(default)]
    pub text: String,
}

impl TurnResumed {
    pub fn builder() -> TurnResumedBuilder {
        <TurnResumedBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TurnResumedBuilder {
    message_type: Option<String>,
    channel_index: Option<i64>,
    text: Option<String>,
}

impl TurnResumedBuilder {
    pub fn message_type(mut self, value: impl Into<String>) -> Self {
        self.message_type = Some(value.into());
        self
    }

    pub fn channel_index(mut self, value: i64) -> Self {
        self.channel_index = Some(value);
        self
    }

    pub fn text(mut self, value: impl Into<String>) -> Self {
        self.text = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TurnResumed`].
    /// This method will fail if any of the following fields are not set:
    /// - [`text`](TurnResumedBuilder::text)
    pub fn build(self) -> Result<TurnResumed, BuildError> {
        Ok(TurnResumed {
            message_type: self.message_type,
            channel_index: self.channel_index,
            text: self.text.ok_or_else(|| BuildError::missing_field("text"))?,
        })
    }
}
