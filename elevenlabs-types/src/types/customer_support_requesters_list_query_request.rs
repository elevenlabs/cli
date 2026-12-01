pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Query parameters for list
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CustomerSupportRequestersListQueryRequest {
    /// Only return requesters with these IDs.
    #[serde(default)]
    pub ids: Vec<Option<String>>,
    /// Number of requesters to return.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
    /// Used for fetching next page. Cursor is returned in the response.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
}

impl CustomerSupportRequestersListQueryRequest {
    pub fn builder() -> CustomerSupportRequestersListQueryRequestBuilder {
        <CustomerSupportRequestersListQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CustomerSupportRequestersListQueryRequestBuilder {
    ids: Option<Vec<Option<String>>>,
    page_size: Option<i64>,
    cursor: Option<String>,
}

impl CustomerSupportRequestersListQueryRequestBuilder {
    pub fn ids(mut self, value: Vec<Option<String>>) -> Self {
        self.ids = Some(value);
        self
    }

    pub fn page_size(mut self, value: i64) -> Self {
        self.page_size = Some(value);
        self
    }

    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CustomerSupportRequestersListQueryRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`ids`](CustomerSupportRequestersListQueryRequestBuilder::ids)
    pub fn build(self) -> Result<CustomerSupportRequestersListQueryRequest, BuildError> {
        Ok(CustomerSupportRequestersListQueryRequest {
            ids: self.ids.ok_or_else(|| BuildError::missing_field("ids"))?,
            page_size: self.page_size,
            cursor: self.cursor,
        })
    }
}

