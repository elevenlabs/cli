pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BulkOperationCounts {
    #[serde(default)]
    pub total: i64,
    #[serde(default)]
    pub succeeded: i64,
    #[serde(default)]
    pub failed: i64,
    #[serde(default)]
    pub pending: i64,
}

impl BulkOperationCounts {
    pub fn builder() -> BulkOperationCountsBuilder {
        <BulkOperationCountsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BulkOperationCountsBuilder {
    total: Option<i64>,
    succeeded: Option<i64>,
    failed: Option<i64>,
    pending: Option<i64>,
}

impl BulkOperationCountsBuilder {
    pub fn total(mut self, value: i64) -> Self {
        self.total = Some(value);
        self
    }

    pub fn succeeded(mut self, value: i64) -> Self {
        self.succeeded = Some(value);
        self
    }

    pub fn failed(mut self, value: i64) -> Self {
        self.failed = Some(value);
        self
    }

    pub fn pending(mut self, value: i64) -> Self {
        self.pending = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BulkOperationCounts`].
    /// This method will fail if any of the following fields are not set:
    /// - [`total`](BulkOperationCountsBuilder::total)
    /// - [`succeeded`](BulkOperationCountsBuilder::succeeded)
    /// - [`failed`](BulkOperationCountsBuilder::failed)
    /// - [`pending`](BulkOperationCountsBuilder::pending)
    pub fn build(self) -> Result<BulkOperationCounts, BuildError> {
        Ok(BulkOperationCounts {
            total: self.total.ok_or_else(|| BuildError::missing_field("total"))?,
            succeeded: self.succeeded.ok_or_else(|| BuildError::missing_field("succeeded"))?,
            failed: self.failed.ok_or_else(|| BuildError::missing_field("failed"))?,
            pending: self.pending.ok_or_else(|| BuildError::missing_field("pending"))?,
        })
    }
}
