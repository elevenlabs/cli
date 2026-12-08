pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BulkOperationError {
    #[serde(default)]
    pub code: String,
    #[serde(default)]
    pub message: String,
}

impl BulkOperationError {
    pub fn builder() -> BulkOperationErrorBuilder {
        <BulkOperationErrorBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BulkOperationErrorBuilder {
    code: Option<String>,
    message: Option<String>,
}

impl BulkOperationErrorBuilder {
    pub fn code(mut self, value: impl Into<String>) -> Self {
        self.code = Some(value.into());
        self
    }

    pub fn message(mut self, value: impl Into<String>) -> Self {
        self.message = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`BulkOperationError`].
    /// This method will fail if any of the following fields are not set:
    /// - [`code`](BulkOperationErrorBuilder::code)
    /// - [`message`](BulkOperationErrorBuilder::message)
    pub fn build(self) -> Result<BulkOperationError, BuildError> {
        Ok(BulkOperationError {
            code: self.code.ok_or_else(|| BuildError::missing_field("code"))?,
            message: self.message.ok_or_else(|| BuildError::missing_field("message"))?,
        })
    }
}
