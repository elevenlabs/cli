pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Query parameters for list
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CustomerSupportTagsListQueryRequest {
    /// Only return ticket tags with these IDs.
    #[serde(default)]
    pub ids: Vec<Option<String>>,
    /// Whether to include archived ticket tags.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_archived: Option<bool>,
    /// Number of ticket tags to return.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
    /// Used for fetching next page. Cursor is returned in the response.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
}

impl CustomerSupportTagsListQueryRequest {
    pub fn builder() -> CustomerSupportTagsListQueryRequestBuilder {
        <CustomerSupportTagsListQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CustomerSupportTagsListQueryRequestBuilder {
    ids: Option<Vec<Option<String>>>,
    include_archived: Option<bool>,
    page_size: Option<i64>,
    cursor: Option<String>,
}

impl CustomerSupportTagsListQueryRequestBuilder {
    pub fn ids(mut self, value: Vec<Option<String>>) -> Self {
        self.ids = Some(value);
        self
    }

    pub fn include_archived(mut self, value: bool) -> Self {
        self.include_archived = Some(value);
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

    /// Consumes the builder and constructs a [`CustomerSupportTagsListQueryRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`ids`](CustomerSupportTagsListQueryRequestBuilder::ids)
    pub fn build(self) -> Result<CustomerSupportTagsListQueryRequest, BuildError> {
        Ok(CustomerSupportTagsListQueryRequest {
            ids: self.ids.ok_or_else(|| BuildError::missing_field("ids"))?,
            include_archived: self.include_archived,
            page_size: self.page_size,
            cursor: self.cursor,
        })
    }
}

