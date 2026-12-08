pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BulkOperationRowResponse {
    #[serde(default)]
    pub row: i64,
    pub status: BulkRowStatus,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub workspace_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<BulkOperationError>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<HashMap<String, serde_json::Value>>,
}

impl BulkOperationRowResponse {
    pub fn builder() -> BulkOperationRowResponseBuilder {
        <BulkOperationRowResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BulkOperationRowResponseBuilder {
    row: Option<i64>,
    status: Option<BulkRowStatus>,
    workspace_id: Option<String>,
    error: Option<BulkOperationError>,
    result: Option<HashMap<String, serde_json::Value>>,
}

impl BulkOperationRowResponseBuilder {
    pub fn row(mut self, value: i64) -> Self {
        self.row = Some(value);
        self
    }

    pub fn status(mut self, value: BulkRowStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn workspace_id(mut self, value: impl Into<String>) -> Self {
        self.workspace_id = Some(value.into());
        self
    }

    pub fn error(mut self, value: BulkOperationError) -> Self {
        self.error = Some(value);
        self
    }

    pub fn result(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.result = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BulkOperationRowResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`row`](BulkOperationRowResponseBuilder::row)
    /// - [`status`](BulkOperationRowResponseBuilder::status)
    pub fn build(self) -> Result<BulkOperationRowResponse, BuildError> {
        Ok(BulkOperationRowResponse {
            row: self.row.ok_or_else(|| BuildError::missing_field("row"))?,
            status: self.status.ok_or_else(|| BuildError::missing_field("status"))?,
            workspace_id: self.workspace_id,
            error: self.error,
            result: self.result,
        })
    }
}
