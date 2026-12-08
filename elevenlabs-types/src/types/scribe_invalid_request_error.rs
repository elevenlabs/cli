pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ScribeInvalidRequestError {
    pub message_type: String,
    #[serde(default)]
    pub error: String,
    /// Zero-based audio channel index, present on multichannel sessions.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_index: Option<i64>,
}

impl ScribeInvalidRequestError {
    pub fn builder() -> ScribeInvalidRequestErrorBuilder {
        <ScribeInvalidRequestErrorBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ScribeInvalidRequestErrorBuilder {
    message_type: Option<String>,
    error: Option<String>,
    channel_index: Option<i64>,
}

impl ScribeInvalidRequestErrorBuilder {
    pub fn message_type(mut self, value: impl Into<String>) -> Self {
        self.message_type = Some(value.into());
        self
    }

    pub fn error(mut self, value: impl Into<String>) -> Self {
        self.error = Some(value.into());
        self
    }

    pub fn channel_index(mut self, value: i64) -> Self {
        self.channel_index = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ScribeInvalidRequestError`].
    /// This method will fail if any of the following fields are not set:
    /// - [`message_type`](ScribeInvalidRequestErrorBuilder::message_type)
    /// - [`error`](ScribeInvalidRequestErrorBuilder::error)
    pub fn build(self) -> Result<ScribeInvalidRequestError, BuildError> {
        Ok(ScribeInvalidRequestError {
            message_type: self.message_type.ok_or_else(|| BuildError::missing_field("message_type"))?,
            error: self.error.ok_or_else(|| BuildError::missing_field("error"))?,
            channel_index: self.channel_index,
        })
    }
}
