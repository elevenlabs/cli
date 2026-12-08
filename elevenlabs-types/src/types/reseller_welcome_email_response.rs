pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ResellerWelcomeEmailResponse {
    #[serde(default)]
    pub copy: ResellerWelcomeCopy,
    #[serde(default)]
    pub is_default: bool,
    pub language: ResellerWelcomeEmailResponseLanguage,
    #[serde(default)]
    pub allowed_placeholders: Vec<String>,
    #[serde(default)]
    pub preview: WelcomeEmailPreview,
}

impl ResellerWelcomeEmailResponse {
    pub fn builder() -> ResellerWelcomeEmailResponseBuilder {
        <ResellerWelcomeEmailResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ResellerWelcomeEmailResponseBuilder {
    copy: Option<ResellerWelcomeCopy>,
    is_default: Option<bool>,
    language: Option<ResellerWelcomeEmailResponseLanguage>,
    allowed_placeholders: Option<Vec<String>>,
    preview: Option<WelcomeEmailPreview>,
}

impl ResellerWelcomeEmailResponseBuilder {
    pub fn copy(mut self, value: ResellerWelcomeCopy) -> Self {
        self.copy = Some(value);
        self
    }

    pub fn is_default(mut self, value: bool) -> Self {
        self.is_default = Some(value);
        self
    }

    pub fn language(mut self, value: ResellerWelcomeEmailResponseLanguage) -> Self {
        self.language = Some(value);
        self
    }

    pub fn allowed_placeholders(mut self, value: Vec<String>) -> Self {
        self.allowed_placeholders = Some(value);
        self
    }

    pub fn preview(mut self, value: WelcomeEmailPreview) -> Self {
        self.preview = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ResellerWelcomeEmailResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`copy`](ResellerWelcomeEmailResponseBuilder::copy)
    /// - [`is_default`](ResellerWelcomeEmailResponseBuilder::is_default)
    /// - [`language`](ResellerWelcomeEmailResponseBuilder::language)
    /// - [`allowed_placeholders`](ResellerWelcomeEmailResponseBuilder::allowed_placeholders)
    /// - [`preview`](ResellerWelcomeEmailResponseBuilder::preview)
    pub fn build(self) -> Result<ResellerWelcomeEmailResponse, BuildError> {
        Ok(ResellerWelcomeEmailResponse {
            copy: self.copy.ok_or_else(|| BuildError::missing_field("copy"))?,
            is_default: self.is_default.ok_or_else(|| BuildError::missing_field("is_default"))?,
            language: self.language.ok_or_else(|| BuildError::missing_field("language"))?,
            allowed_placeholders: self.allowed_placeholders.ok_or_else(|| BuildError::missing_field("allowed_placeholders"))?,
            preview: self.preview.ok_or_else(|| BuildError::missing_field("preview"))?,
        })
    }
}
