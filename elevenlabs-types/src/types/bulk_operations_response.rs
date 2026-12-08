pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BulkOperationsResponse {
    #[serde(default)]
    pub bulk_operations: Vec<BulkOperationSummary>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_cursor: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_more: Option<bool>,
}

impl BulkOperationsResponse {
    pub fn builder() -> BulkOperationsResponseBuilder {
        <BulkOperationsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BulkOperationsResponseBuilder {
    bulk_operations: Option<Vec<BulkOperationSummary>>,
    next_cursor: Option<String>,
    has_more: Option<bool>,
}

impl BulkOperationsResponseBuilder {
    pub fn bulk_operations(mut self, value: Vec<BulkOperationSummary>) -> Self {
        self.bulk_operations = Some(value);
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

    /// Consumes the builder and constructs a [`BulkOperationsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`bulk_operations`](BulkOperationsResponseBuilder::bulk_operations)
    pub fn build(self) -> Result<BulkOperationsResponse, BuildError> {
        Ok(BulkOperationsResponse {
            bulk_operations: self.bulk_operations.ok_or_else(|| BuildError::missing_field("bulk_operations"))?,
            next_cursor: self.next_cursor,
            has_more: self.has_more,
        })
    }
}
