pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BodySmbResellerRevokeWorkspaceInvite {
    /// Email address the invite was sent to.
    #[serde(default)]
    pub email: String,
}

impl BodySmbResellerRevokeWorkspaceInvite {
    pub fn builder() -> BodySmbResellerRevokeWorkspaceInviteBuilder {
        <BodySmbResellerRevokeWorkspaceInviteBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BodySmbResellerRevokeWorkspaceInviteBuilder {
    email: Option<String>,
}

impl BodySmbResellerRevokeWorkspaceInviteBuilder {
    pub fn email(mut self, value: impl Into<String>) -> Self {
        self.email = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`BodySmbResellerRevokeWorkspaceInvite`].
    /// This method will fail if any of the following fields are not set:
    /// - [`email`](BodySmbResellerRevokeWorkspaceInviteBuilder::email)
    pub fn build(self) -> Result<BodySmbResellerRevokeWorkspaceInvite, BuildError> {
        Ok(BodySmbResellerRevokeWorkspaceInvite {
            email: self.email.ok_or_else(|| BuildError::missing_field("email"))?,
        })
    }
}

