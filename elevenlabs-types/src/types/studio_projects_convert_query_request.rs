pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Query parameters for convert
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct StudioProjectsConvertQueryRequest {
    /// Whether to also regenerate the converted paragraphs whose audio no longer matches the current settings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub regenerate_outdated: Option<bool>,
}

impl StudioProjectsConvertQueryRequest {
    pub fn builder() -> StudioProjectsConvertQueryRequestBuilder {
        <StudioProjectsConvertQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct StudioProjectsConvertQueryRequestBuilder {
    regenerate_outdated: Option<bool>,
}

impl StudioProjectsConvertQueryRequestBuilder {
    pub fn regenerate_outdated(mut self, value: bool) -> Self {
        self.regenerate_outdated = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`StudioProjectsConvertQueryRequest`].
    pub fn build(self) -> Result<StudioProjectsConvertQueryRequest, BuildError> {
        Ok(StudioProjectsConvertQueryRequest {
            regenerate_outdated: self.regenerate_outdated,
        })
    }
}

