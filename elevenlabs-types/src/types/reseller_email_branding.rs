pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Per-reseller email settings. Not on the branding or experience requests: dedicated routes write it.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ResellerEmailBranding {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub brand_color: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub button_text_color: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<ResellerEmailBrandingLanguage>,
}

impl ResellerEmailBranding {
    pub fn builder() -> ResellerEmailBrandingBuilder {
        <ResellerEmailBrandingBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ResellerEmailBrandingBuilder {
    brand_color: Option<String>,
    button_text_color: Option<String>,
    language: Option<ResellerEmailBrandingLanguage>,
}

impl ResellerEmailBrandingBuilder {
    pub fn brand_color(mut self, value: impl Into<String>) -> Self {
        self.brand_color = Some(value.into());
        self
    }

    pub fn button_text_color(mut self, value: impl Into<String>) -> Self {
        self.button_text_color = Some(value.into());
        self
    }

    pub fn language(mut self, value: ResellerEmailBrandingLanguage) -> Self {
        self.language = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ResellerEmailBranding`].
    pub fn build(self) -> Result<ResellerEmailBranding, BuildError> {
        Ok(ResellerEmailBranding {
            brand_color: self.brand_color,
            button_text_color: self.button_text_color,
            language: self.language,
        })
    }
}
