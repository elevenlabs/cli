pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BulkOperationResponse {
    #[serde(default)]
    pub batch_id: String,
    #[serde(default)]
    pub operation: String,
    pub status: BulkOperationStatus,
    /// Why the whole batch failed, if it did.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<BulkOperationError>,
    #[serde(default)]
    pub counts: BulkOperationCounts,
    #[serde(default)]
    pub created_at_unix: i64,
    #[serde(default)]
    pub updated_at_unix: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub completed_at_unix: Option<i64>,
    #[serde(default)]
    pub rows: Vec<BulkOperationRowResponse>,
}

impl BulkOperationResponse {
    pub fn builder() -> BulkOperationResponseBuilder {
        <BulkOperationResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BulkOperationResponseBuilder {
    batch_id: Option<String>,
    operation: Option<String>,
    status: Option<BulkOperationStatus>,
    error: Option<BulkOperationError>,
    counts: Option<BulkOperationCounts>,
    created_at_unix: Option<i64>,
    updated_at_unix: Option<i64>,
    completed_at_unix: Option<i64>,
    rows: Option<Vec<BulkOperationRowResponse>>,
}

impl BulkOperationResponseBuilder {
    pub fn batch_id(mut self, value: impl Into<String>) -> Self {
        self.batch_id = Some(value.into());
        self
    }

    pub fn operation(mut self, value: impl Into<String>) -> Self {
        self.operation = Some(value.into());
        self
    }

    pub fn status(mut self, value: BulkOperationStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn error(mut self, value: BulkOperationError) -> Self {
        self.error = Some(value);
        self
    }

    pub fn counts(mut self, value: BulkOperationCounts) -> Self {
        self.counts = Some(value);
        self
    }

    pub fn created_at_unix(mut self, value: i64) -> Self {
        self.created_at_unix = Some(value);
        self
    }

    pub fn updated_at_unix(mut self, value: i64) -> Self {
        self.updated_at_unix = Some(value);
        self
    }

    pub fn completed_at_unix(mut self, value: i64) -> Self {
        self.completed_at_unix = Some(value);
        self
    }

    pub fn rows(mut self, value: Vec<BulkOperationRowResponse>) -> Self {
        self.rows = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BulkOperationResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`batch_id`](BulkOperationResponseBuilder::batch_id)
    /// - [`operation`](BulkOperationResponseBuilder::operation)
    /// - [`status`](BulkOperationResponseBuilder::status)
    /// - [`counts`](BulkOperationResponseBuilder::counts)
    /// - [`created_at_unix`](BulkOperationResponseBuilder::created_at_unix)
    /// - [`updated_at_unix`](BulkOperationResponseBuilder::updated_at_unix)
    /// - [`rows`](BulkOperationResponseBuilder::rows)
    pub fn build(self) -> Result<BulkOperationResponse, BuildError> {
        Ok(BulkOperationResponse {
            batch_id: self.batch_id.ok_or_else(|| BuildError::missing_field("batch_id"))?,
            operation: self.operation.ok_or_else(|| BuildError::missing_field("operation"))?,
            status: self.status.ok_or_else(|| BuildError::missing_field("status"))?,
            error: self.error,
            counts: self.counts.ok_or_else(|| BuildError::missing_field("counts"))?,
            created_at_unix: self.created_at_unix.ok_or_else(|| BuildError::missing_field("created_at_unix"))?,
            updated_at_unix: self.updated_at_unix.ok_or_else(|| BuildError::missing_field("updated_at_unix"))?,
            completed_at_unix: self.completed_at_unix,
            rows: self.rows.ok_or_else(|| BuildError::missing_field("rows"))?,
        })
    }
}
