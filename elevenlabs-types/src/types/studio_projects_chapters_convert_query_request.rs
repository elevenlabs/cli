pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Query parameters for convert
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct StudioProjectsChaptersConvertQueryRequest {
    /// Whether to also regenerate the converted paragraphs whose audio no longer matches the current settings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub regenerate_outdated: Option<bool>,
}

impl StudioProjectsChaptersConvertQueryRequest {
    pub fn builder() -> StudioProjectsChaptersConvertQueryRequestBuilder {
        <StudioProjectsChaptersConvertQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct StudioProjectsChaptersConvertQueryRequestBuilder {
    regenerate_outdated: Option<bool>,
}

impl StudioProjectsChaptersConvertQueryRequestBuilder {
    pub fn regenerate_outdated(mut self, value: bool) -> Self {
        self.regenerate_outdated = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`StudioProjectsChaptersConvertQueryRequest`].
    pub fn build(self) -> Result<StudioProjectsChaptersConvertQueryRequest, BuildError> {
        Ok(StudioProjectsChaptersConvertQueryRequest {
            regenerate_outdated: self.regenerate_outdated,
        })
    }
}

