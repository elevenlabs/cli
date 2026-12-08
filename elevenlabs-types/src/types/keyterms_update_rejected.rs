pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct KeytermsUpdateRejected {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_type: Option<String>,
    /// Zero-based audio channel index, present on multichannel sessions.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_index: Option<i64>,
    pub reason: KeytermsUpdateRejectedReason,
    #[serde(default)]
    pub detail: String,
}

impl KeytermsUpdateRejected {
    pub fn builder() -> KeytermsUpdateRejectedBuilder {
        <KeytermsUpdateRejectedBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct KeytermsUpdateRejectedBuilder {
    message_type: Option<String>,
    channel_index: Option<i64>,
    reason: Option<KeytermsUpdateRejectedReason>,
    detail: Option<String>,
}

impl KeytermsUpdateRejectedBuilder {
    pub fn message_type(mut self, value: impl Into<String>) -> Self {
        self.message_type = Some(value.into());
        self
    }

    pub fn channel_index(mut self, value: i64) -> Self {
        self.channel_index = Some(value);
        self
    }

    pub fn reason(mut self, value: KeytermsUpdateRejectedReason) -> Self {
        self.reason = Some(value);
        self
    }

    pub fn detail(mut self, value: impl Into<String>) -> Self {
        self.detail = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`KeytermsUpdateRejected`].
    /// This method will fail if any of the following fields are not set:
    /// - [`reason`](KeytermsUpdateRejectedBuilder::reason)
    /// - [`detail`](KeytermsUpdateRejectedBuilder::detail)
    pub fn build(self) -> Result<KeytermsUpdateRejected, BuildError> {
        Ok(KeytermsUpdateRejected {
            message_type: self.message_type,
            channel_index: self.channel_index,
            reason: self.reason.ok_or_else(|| BuildError::missing_field("reason"))?,
            detail: self.detail.ok_or_else(|| BuildError::missing_field("detail"))?,
        })
    }
}
