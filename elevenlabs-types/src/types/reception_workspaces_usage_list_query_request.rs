pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Query parameters for list
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ReceptionWorkspacesUsageListQueryRequest {
    /// Start of the usage window, inclusive
    #[serde(default)]
    pub start_unix: i64,
    /// End of the usage window, exclusive
    #[serde(default)]
    pub end_unix: i64,
    /// Pagination cursor from previous response
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// Number of workspaces per page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
}

impl ReceptionWorkspacesUsageListQueryRequest {
    pub fn builder() -> ReceptionWorkspacesUsageListQueryRequestBuilder {
        <ReceptionWorkspacesUsageListQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ReceptionWorkspacesUsageListQueryRequestBuilder {
    start_unix: Option<i64>,
    end_unix: Option<i64>,
    cursor: Option<String>,
    page_size: Option<i64>,
}

impl ReceptionWorkspacesUsageListQueryRequestBuilder {
    pub fn start_unix(mut self, value: i64) -> Self {
        self.start_unix = Some(value);
        self
    }

    pub fn end_unix(mut self, value: i64) -> Self {
        self.end_unix = Some(value);
        self
    }

    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }

    pub fn page_size(mut self, value: i64) -> Self {
        self.page_size = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ReceptionWorkspacesUsageListQueryRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`start_unix`](ReceptionWorkspacesUsageListQueryRequestBuilder::start_unix)
    /// - [`end_unix`](ReceptionWorkspacesUsageListQueryRequestBuilder::end_unix)
    pub fn build(self) -> Result<ReceptionWorkspacesUsageListQueryRequest, BuildError> {
        Ok(ReceptionWorkspacesUsageListQueryRequest {
            start_unix: self.start_unix.ok_or_else(|| BuildError::missing_field("start_unix"))?,
            end_unix: self.end_unix.ok_or_else(|| BuildError::missing_field("end_unix"))?,
            cursor: self.cursor,
            page_size: self.page_size,
        })
    }
}

