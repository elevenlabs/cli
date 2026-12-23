pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Query parameters for get
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ReceptionWorkspacesUsageGetQueryRequest {
    /// Start of the usage window, inclusive
    #[serde(default)]
    pub start_unix: i64,
    /// End of the usage window, exclusive
    #[serde(default)]
    pub end_unix: i64,
}

impl ReceptionWorkspacesUsageGetQueryRequest {
    pub fn builder() -> ReceptionWorkspacesUsageGetQueryRequestBuilder {
        <ReceptionWorkspacesUsageGetQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ReceptionWorkspacesUsageGetQueryRequestBuilder {
    start_unix: Option<i64>,
    end_unix: Option<i64>,
}

impl ReceptionWorkspacesUsageGetQueryRequestBuilder {
    pub fn start_unix(mut self, value: i64) -> Self {
        self.start_unix = Some(value);
        self
    }

    pub fn end_unix(mut self, value: i64) -> Self {
        self.end_unix = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ReceptionWorkspacesUsageGetQueryRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`start_unix`](ReceptionWorkspacesUsageGetQueryRequestBuilder::start_unix)
    /// - [`end_unix`](ReceptionWorkspacesUsageGetQueryRequestBuilder::end_unix)
    pub fn build(self) -> Result<ReceptionWorkspacesUsageGetQueryRequest, BuildError> {
        Ok(ReceptionWorkspacesUsageGetQueryRequest {
            start_unix: self.start_unix.ok_or_else(|| BuildError::missing_field("start_unix"))?,
            end_unix: self.end_unix.ok_or_else(|| BuildError::missing_field("end_unix"))?,
        })
    }
}

