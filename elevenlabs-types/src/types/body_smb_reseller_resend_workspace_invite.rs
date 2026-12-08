pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BodySmbResellerResendWorkspaceInvite {
    /// Email address the invite was sent to.
    #[serde(default)]
    pub email: String,
}

impl BodySmbResellerResendWorkspaceInvite {
    pub fn builder() -> BodySmbResellerResendWorkspaceInviteBuilder {
        <BodySmbResellerResendWorkspaceInviteBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BodySmbResellerResendWorkspaceInviteBuilder {
    email: Option<String>,
}

impl BodySmbResellerResendWorkspaceInviteBuilder {
    pub fn email(mut self, value: impl Into<String>) -> Self {
        self.email = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`BodySmbResellerResendWorkspaceInvite`].
    /// This method will fail if any of the following fields are not set:
    /// - [`email`](BodySmbResellerResendWorkspaceInviteBuilder::email)
    pub fn build(self) -> Result<BodySmbResellerResendWorkspaceInvite, BuildError> {
        Ok(BodySmbResellerResendWorkspaceInvite {
            email: self.email.ok_or_else(|| BuildError::missing_field("email"))?,
        })
    }
}

