pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct FindAgentsUserByIdentityRequestModel {
    /// Namespace of the identity, e.g. `external` for the `user_id` a conversation initiation webhook or API request gave, or `email`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub namespace: Option<String>,
    /// Value of the identity.
    #[serde(default)]
    pub value: String,
}

impl FindAgentsUserByIdentityRequestModel {
    pub fn builder() -> FindAgentsUserByIdentityRequestModelBuilder {
        <FindAgentsUserByIdentityRequestModelBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct FindAgentsUserByIdentityRequestModelBuilder {
    namespace: Option<String>,
    value: Option<String>,
}

impl FindAgentsUserByIdentityRequestModelBuilder {
    pub fn namespace(mut self, value: impl Into<String>) -> Self {
        self.namespace = Some(value.into());
        self
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`FindAgentsUserByIdentityRequestModel`].
    /// This method will fail if any of the following fields are not set:
    /// - [`value`](FindAgentsUserByIdentityRequestModelBuilder::value)
    pub fn build(self) -> Result<FindAgentsUserByIdentityRequestModel, BuildError> {
        Ok(FindAgentsUserByIdentityRequestModel {
            namespace: self.namespace,
            value: self.value.ok_or_else(|| BuildError::missing_field("value"))?,
        })
    }
}

