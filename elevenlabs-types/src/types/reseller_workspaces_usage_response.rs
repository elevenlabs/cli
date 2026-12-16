pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ResellerWorkspacesUsageResponse {
    #[serde(default)]
    pub start_unix: i64,
    #[serde(default)]
    pub end_unix: i64,
    #[serde(default)]
    pub workspaces: Vec<ResellerWorkspaceUsage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_cursor: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_more: Option<bool>,
}

impl ResellerWorkspacesUsageResponse {
    pub fn builder() -> ResellerWorkspacesUsageResponseBuilder {
        <ResellerWorkspacesUsageResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ResellerWorkspacesUsageResponseBuilder {
    start_unix: Option<i64>,
    end_unix: Option<i64>,
    workspaces: Option<Vec<ResellerWorkspaceUsage>>,
    next_cursor: Option<String>,
    has_more: Option<bool>,
}

impl ResellerWorkspacesUsageResponseBuilder {
    pub fn start_unix(mut self, value: i64) -> Self {
        self.start_unix = Some(value);
        self
    }

    pub fn end_unix(mut self, value: i64) -> Self {
        self.end_unix = Some(value);
        self
    }

    pub fn workspaces(mut self, value: Vec<ResellerWorkspaceUsage>) -> Self {
        self.workspaces = Some(value);
        self
    }

    pub fn next_cursor(mut self, value: impl Into<String>) -> Self {
        self.next_cursor = Some(value.into());
        self
    }

    pub fn has_more(mut self, value: bool) -> Self {
        self.has_more = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ResellerWorkspacesUsageResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`start_unix`](ResellerWorkspacesUsageResponseBuilder::start_unix)
    /// - [`end_unix`](ResellerWorkspacesUsageResponseBuilder::end_unix)
    /// - [`workspaces`](ResellerWorkspacesUsageResponseBuilder::workspaces)
    pub fn build(self) -> Result<ResellerWorkspacesUsageResponse, BuildError> {
        Ok(ResellerWorkspacesUsageResponse {
            start_unix: self.start_unix.ok_or_else(|| BuildError::missing_field("start_unix"))?,
            end_unix: self.end_unix.ok_or_else(|| BuildError::missing_field("end_unix"))?,
            workspaces: self.workspaces.ok_or_else(|| BuildError::missing_field("workspaces"))?,
            next_cursor: self.next_cursor,
            has_more: self.has_more,
        })
    }
}
