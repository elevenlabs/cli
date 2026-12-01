pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct FindAgentsUserByIdentityResponseModel {
    /// ID of the end user the identity belongs to.
    #[serde(default)]
    pub user_id: String,
    /// ID of the identity.
    #[serde(default)]
    pub identity_id: String,
}

impl FindAgentsUserByIdentityResponseModel {
    pub fn builder() -> FindAgentsUserByIdentityResponseModelBuilder {
        <FindAgentsUserByIdentityResponseModelBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct FindAgentsUserByIdentityResponseModelBuilder {
    user_id: Option<String>,
    identity_id: Option<String>,
}

impl FindAgentsUserByIdentityResponseModelBuilder {
    pub fn user_id(mut self, value: impl Into<String>) -> Self {
        self.user_id = Some(value.into());
        self
    }

    pub fn identity_id(mut self, value: impl Into<String>) -> Self {
        self.identity_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`FindAgentsUserByIdentityResponseModel`].
    /// This method will fail if any of the following fields are not set:
    /// - [`user_id`](FindAgentsUserByIdentityResponseModelBuilder::user_id)
    /// - [`identity_id`](FindAgentsUserByIdentityResponseModelBuilder::identity_id)
    pub fn build(self) -> Result<FindAgentsUserByIdentityResponseModel, BuildError> {
        Ok(FindAgentsUserByIdentityResponseModel {
            user_id: self.user_id.ok_or_else(|| BuildError::missing_field("user_id"))?,
            identity_id: self.identity_id.ok_or_else(|| BuildError::missing_field("identity_id"))?,
        })
    }
}
