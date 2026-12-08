pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateWorkspaceGroupUsageLimitResponseModel {
    /// The status of the workspace group usage limit update request. If the request was successful, the status will be 'ok'. Otherwise an error message with status 500 will be returned.
    #[serde(default)]
    pub status: String,
}

impl UpdateWorkspaceGroupUsageLimitResponseModel {
    pub fn builder() -> UpdateWorkspaceGroupUsageLimitResponseModelBuilder {
        <UpdateWorkspaceGroupUsageLimitResponseModelBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateWorkspaceGroupUsageLimitResponseModelBuilder {
    status: Option<String>,
}

impl UpdateWorkspaceGroupUsageLimitResponseModelBuilder {
    pub fn status(mut self, value: impl Into<String>) -> Self {
        self.status = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UpdateWorkspaceGroupUsageLimitResponseModel`].
    /// This method will fail if any of the following fields are not set:
    /// - [`status`](UpdateWorkspaceGroupUsageLimitResponseModelBuilder::status)
    pub fn build(self) -> Result<UpdateWorkspaceGroupUsageLimitResponseModel, BuildError> {
        Ok(UpdateWorkspaceGroupUsageLimitResponseModel {
            status: self.status.ok_or_else(|| BuildError::missing_field("status"))?,
        })
    }
}
