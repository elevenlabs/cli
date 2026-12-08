pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Query parameters for reset
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ResetQueryRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<WelcomeEmailResetRequestLanguage>,
}

impl ResetQueryRequest {
    pub fn builder() -> ResetQueryRequestBuilder {
        <ResetQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ResetQueryRequestBuilder {
    language: Option<WelcomeEmailResetRequestLanguage>,
}

impl ResetQueryRequestBuilder {
    pub fn language(mut self, value: WelcomeEmailResetRequestLanguage) -> Self {
        self.language = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ResetQueryRequest`].
    pub fn build(self) -> Result<ResetQueryRequest, BuildError> {
        Ok(ResetQueryRequest {
            language: self.language,
        })
    }
}

