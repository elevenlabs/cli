pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ResellerEmailBrandingUpdate {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub brand_color: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub button_text_color: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<ResellerEmailBrandingUpdateLanguage>,
}

impl ResellerEmailBrandingUpdate {
    pub fn builder() -> ResellerEmailBrandingUpdateBuilder {
        <ResellerEmailBrandingUpdateBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ResellerEmailBrandingUpdateBuilder {
    brand_color: Option<String>,
    button_text_color: Option<String>,
    language: Option<ResellerEmailBrandingUpdateLanguage>,
}

impl ResellerEmailBrandingUpdateBuilder {
    pub fn brand_color(mut self, value: impl Into<String>) -> Self {
        self.brand_color = Some(value.into());
        self
    }

    pub fn button_text_color(mut self, value: impl Into<String>) -> Self {
        self.button_text_color = Some(value.into());
        self
    }

    pub fn language(mut self, value: ResellerEmailBrandingUpdateLanguage) -> Self {
        self.language = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ResellerEmailBrandingUpdate`].
    pub fn build(self) -> Result<ResellerEmailBrandingUpdate, BuildError> {
        Ok(ResellerEmailBrandingUpdate {
            brand_color: self.brand_color,
            button_text_color: self.button_text_color,
            language: self.language,
        })
    }
}

