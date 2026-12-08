pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Query parameters for get
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UserGetQueryRequest {
    /// Whether to include `picture`, the photo from the user's sign-in provider.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_picture: Option<bool>,
}

impl UserGetQueryRequest {
    pub fn builder() -> UserGetQueryRequestBuilder {
        <UserGetQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UserGetQueryRequestBuilder {
    include_picture: Option<bool>,
}

impl UserGetQueryRequestBuilder {
    pub fn include_picture(mut self, value: bool) -> Self {
        self.include_picture = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UserGetQueryRequest`].
    pub fn build(self) -> Result<UserGetQueryRequest, BuildError> {
        Ok(UserGetQueryRequest {
            include_picture: self.include_picture,
        })
    }
}

