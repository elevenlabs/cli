pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ResellerWorkspaceSoftDeleteResponse {
    #[serde(default)]
    pub workspace_id: String,
    /// Always true: the workspace no longer appears in the reseller's workspace list.
    #[serde(default)]
    pub is_deleted: bool,
}

impl ResellerWorkspaceSoftDeleteResponse {
    pub fn builder() -> ResellerWorkspaceSoftDeleteResponseBuilder {
        <ResellerWorkspaceSoftDeleteResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ResellerWorkspaceSoftDeleteResponseBuilder {
    workspace_id: Option<String>,
    is_deleted: Option<bool>,
}

impl ResellerWorkspaceSoftDeleteResponseBuilder {
    pub fn workspace_id(mut self, value: impl Into<String>) -> Self {
        self.workspace_id = Some(value.into());
        self
    }

    pub fn is_deleted(mut self, value: bool) -> Self {
        self.is_deleted = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ResellerWorkspaceSoftDeleteResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`workspace_id`](ResellerWorkspaceSoftDeleteResponseBuilder::workspace_id)
    /// - [`is_deleted`](ResellerWorkspaceSoftDeleteResponseBuilder::is_deleted)
    pub fn build(self) -> Result<ResellerWorkspaceSoftDeleteResponse, BuildError> {
        Ok(ResellerWorkspaceSoftDeleteResponse {
            workspace_id: self.workspace_id.ok_or_else(|| BuildError::missing_field("workspace_id"))?,
            is_deleted: self.is_deleted.ok_or_else(|| BuildError::missing_field("is_deleted"))?,
        })
    }
}
