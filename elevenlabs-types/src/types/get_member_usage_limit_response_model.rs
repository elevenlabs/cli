pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetMemberUsageLimitResponseModel {
    /// Monthly credit usage limit of the member or service account. Null when no limit is set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usage_limit: Option<i64>,
}

impl GetMemberUsageLimitResponseModel {
    pub fn builder() -> GetMemberUsageLimitResponseModelBuilder {
        <GetMemberUsageLimitResponseModelBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetMemberUsageLimitResponseModelBuilder {
    usage_limit: Option<i64>,
}

impl GetMemberUsageLimitResponseModelBuilder {
    pub fn usage_limit(mut self, value: i64) -> Self {
        self.usage_limit = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GetMemberUsageLimitResponseModel`].
    pub fn build(self) -> Result<GetMemberUsageLimitResponseModel, BuildError> {
        Ok(GetMemberUsageLimitResponseModel {
            usage_limit: self.usage_limit,
        })
    }
}
