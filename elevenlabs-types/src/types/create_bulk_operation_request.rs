pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct CreateBulkOperationRequest {
    /// Which bulk operation each row runs.
    #[serde(default)]
    pub operation: String,
    /// Client-generated key for this batch. Submitting the same key and rows again returns the batch already started; the same key with other rows gets 400 `idempotency_key_reused`.
    #[serde(default)]
    pub idempotency_key: String,
    /// Every row is checked before any runs: one invalid row refuses the batch with a 400 listing each row's problem.
    #[serde(default)]
    pub rows: Vec<HashMap<String, serde_json::Value>>,
}

impl CreateBulkOperationRequest {
    pub fn builder() -> CreateBulkOperationRequestBuilder {
        <CreateBulkOperationRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateBulkOperationRequestBuilder {
    operation: Option<String>,
    idempotency_key: Option<String>,
    rows: Option<Vec<HashMap<String, serde_json::Value>>>,
}

impl CreateBulkOperationRequestBuilder {
    pub fn operation(mut self, value: impl Into<String>) -> Self {
        self.operation = Some(value.into());
        self
    }

    pub fn idempotency_key(mut self, value: impl Into<String>) -> Self {
        self.idempotency_key = Some(value.into());
        self
    }

    pub fn rows(mut self, value: Vec<HashMap<String, serde_json::Value>>) -> Self {
        self.rows = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateBulkOperationRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`operation`](CreateBulkOperationRequestBuilder::operation)
    /// - [`idempotency_key`](CreateBulkOperationRequestBuilder::idempotency_key)
    /// - [`rows`](CreateBulkOperationRequestBuilder::rows)
    pub fn build(self) -> Result<CreateBulkOperationRequest, BuildError> {
        Ok(CreateBulkOperationRequest {
            operation: self.operation.ok_or_else(|| BuildError::missing_field("operation"))?,
            idempotency_key: self.idempotency_key.ok_or_else(|| BuildError::missing_field("idempotency_key"))?,
            rows: self.rows.ok_or_else(|| BuildError::missing_field("rows"))?,
        })
    }
}

