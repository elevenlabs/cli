pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct InitAck {
    pub r#type: String,
    /// Authentication scheme the Speech Engine server used to verify the inbound WebSocket upgrade ('ml-dsa-44', 'hs256', or 'none').
    pub auth_scheme: InitAckAuthScheme,
    /// Optional name of the SDK or integration hosting the Speech Engine server.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sdk_name: Option<String>,
    /// Optional version of the SDK hosting the Speech Engine server.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sdk_version: Option<String>,
}

impl InitAck {
    pub fn builder() -> InitAckBuilder {
        <InitAckBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct InitAckBuilder {
    r#type: Option<String>,
    auth_scheme: Option<InitAckAuthScheme>,
    sdk_name: Option<String>,
    sdk_version: Option<String>,
}

impl InitAckBuilder {
    pub fn r#type(mut self, value: impl Into<String>) -> Self {
        self.r#type = Some(value.into());
        self
    }

    pub fn auth_scheme(mut self, value: InitAckAuthScheme) -> Self {
        self.auth_scheme = Some(value);
        self
    }

    pub fn sdk_name(mut self, value: impl Into<String>) -> Self {
        self.sdk_name = Some(value.into());
        self
    }

    pub fn sdk_version(mut self, value: impl Into<String>) -> Self {
        self.sdk_version = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`InitAck`].
    /// This method will fail if any of the following fields are not set:
    /// - [`r#type`](InitAckBuilder::r#type)
    /// - [`auth_scheme`](InitAckBuilder::auth_scheme)
    pub fn build(self) -> Result<InitAck, BuildError> {
        Ok(InitAck {
            r#type: self.r#type.ok_or_else(|| BuildError::missing_field("r#type"))?,
            auth_scheme: self.auth_scheme.ok_or_else(|| BuildError::missing_field("auth_scheme"))?,
            sdk_name: self.sdk_name,
            sdk_version: self.sdk_version,
        })
    }
}
