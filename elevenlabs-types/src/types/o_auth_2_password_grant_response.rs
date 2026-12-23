pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Response model for integration-managed OAuth2 password-grant auth connections
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct OAuth2PasswordGrantResponse {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub provider: String,
    #[serde(default)]
    pub token_url: String,
    #[serde(default)]
    pub username: String,
    /// The integration credential whose registered app is the OAuth client
    #[serde(default)]
    pub credential_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scopes: Option<Vec<String>>,
    #[serde(default)]
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub used_by: Option<AuthConnectionDependencies>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<AuthConnectionStatus>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status_detail: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status_updated_at: Option<String>,
}

impl OAuth2PasswordGrantResponse {
    pub fn builder() -> OAuth2PasswordGrantResponseBuilder {
        <OAuth2PasswordGrantResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct OAuth2PasswordGrantResponseBuilder {
    name: Option<String>,
    provider: Option<String>,
    token_url: Option<String>,
    username: Option<String>,
    credential_id: Option<String>,
    scopes: Option<Vec<String>>,
    id: Option<String>,
    used_by: Option<AuthConnectionDependencies>,
    status: Option<AuthConnectionStatus>,
    status_detail: Option<String>,
    status_updated_at: Option<String>,
}

impl OAuth2PasswordGrantResponseBuilder {
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn provider(mut self, value: impl Into<String>) -> Self {
        self.provider = Some(value.into());
        self
    }

    pub fn token_url(mut self, value: impl Into<String>) -> Self {
        self.token_url = Some(value.into());
        self
    }

    pub fn username(mut self, value: impl Into<String>) -> Self {
        self.username = Some(value.into());
        self
    }

    pub fn credential_id(mut self, value: impl Into<String>) -> Self {
        self.credential_id = Some(value.into());
        self
    }

    pub fn scopes(mut self, value: Vec<String>) -> Self {
        self.scopes = Some(value);
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn used_by(mut self, value: AuthConnectionDependencies) -> Self {
        self.used_by = Some(value);
        self
    }

    pub fn status(mut self, value: AuthConnectionStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn status_detail(mut self, value: impl Into<String>) -> Self {
        self.status_detail = Some(value.into());
        self
    }

    pub fn status_updated_at(mut self, value: impl Into<String>) -> Self {
        self.status_updated_at = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`OAuth2PasswordGrantResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`name`](OAuth2PasswordGrantResponseBuilder::name)
    /// - [`provider`](OAuth2PasswordGrantResponseBuilder::provider)
    /// - [`token_url`](OAuth2PasswordGrantResponseBuilder::token_url)
    /// - [`username`](OAuth2PasswordGrantResponseBuilder::username)
    /// - [`credential_id`](OAuth2PasswordGrantResponseBuilder::credential_id)
    /// - [`id`](OAuth2PasswordGrantResponseBuilder::id)
    pub fn build(self) -> Result<OAuth2PasswordGrantResponse, BuildError> {
        Ok(OAuth2PasswordGrantResponse {
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            provider: self.provider.ok_or_else(|| BuildError::missing_field("provider"))?,
            token_url: self.token_url.ok_or_else(|| BuildError::missing_field("token_url"))?,
            username: self.username.ok_or_else(|| BuildError::missing_field("username"))?,
            credential_id: self.credential_id.ok_or_else(|| BuildError::missing_field("credential_id"))?,
            scopes: self.scopes,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            used_by: self.used_by,
            status: self.status,
            status_detail: self.status_detail,
            status_updated_at: self.status_updated_at,
        })
    }
}
