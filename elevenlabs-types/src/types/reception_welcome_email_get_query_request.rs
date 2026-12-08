pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Query parameters for get
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ReceptionWelcomeEmailGetQueryRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<WelcomeEmailGetRequestLanguage>,
}

impl ReceptionWelcomeEmailGetQueryRequest {
    pub fn builder() -> ReceptionWelcomeEmailGetQueryRequestBuilder {
        <ReceptionWelcomeEmailGetQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ReceptionWelcomeEmailGetQueryRequestBuilder {
    language: Option<WelcomeEmailGetRequestLanguage>,
}

impl ReceptionWelcomeEmailGetQueryRequestBuilder {
    pub fn language(mut self, value: WelcomeEmailGetRequestLanguage) -> Self {
        self.language = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ReceptionWelcomeEmailGetQueryRequest`].
    pub fn build(self) -> Result<ReceptionWelcomeEmailGetQueryRequest, BuildError> {
        Ok(ReceptionWelcomeEmailGetQueryRequest {
            language: self.language,
        })
    }
}

