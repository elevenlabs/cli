pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct UpdateWorkspaceGroupUsageLimitRequestModel {
    /// Monthly credit usage limit shared by the billing group. Use `unlimited` to remove the limit.
    pub usage_limit: UpdateWorkspaceGroupUsageLimitRequestModelUsageLimit,
}

impl UpdateWorkspaceGroupUsageLimitRequestModel {
    pub fn builder() -> UpdateWorkspaceGroupUsageLimitRequestModelBuilder {
        <UpdateWorkspaceGroupUsageLimitRequestModelBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateWorkspaceGroupUsageLimitRequestModelBuilder {
    usage_limit: Option<UpdateWorkspaceGroupUsageLimitRequestModelUsageLimit>,
}

impl UpdateWorkspaceGroupUsageLimitRequestModelBuilder {
    pub fn usage_limit(mut self, value: UpdateWorkspaceGroupUsageLimitRequestModelUsageLimit) -> Self {
        self.usage_limit = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateWorkspaceGroupUsageLimitRequestModel`].
    /// This method will fail if any of the following fields are not set:
    /// - [`usage_limit`](UpdateWorkspaceGroupUsageLimitRequestModelBuilder::usage_limit)
    pub fn build(self) -> Result<UpdateWorkspaceGroupUsageLimitRequestModel, BuildError> {
        Ok(UpdateWorkspaceGroupUsageLimitRequestModel {
            usage_limit: self.usage_limit.ok_or_else(|| BuildError::missing_field("usage_limit"))?,
        })
    }
}

