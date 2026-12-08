pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// What the dashboard preview needs besides the copy, worked out as the send would.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct WelcomeEmailPreview {
    #[serde(default)]
    pub brand_values: HashMap<String, String>,
    #[serde(default)]
    pub from_line: String,
    #[serde(default)]
    pub product_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logo_url: Option<String>,
    #[serde(default)]
    pub brand_color: String,
    #[serde(default)]
    pub button_text_color: String,
}

impl WelcomeEmailPreview {
    pub fn builder() -> WelcomeEmailPreviewBuilder {
        <WelcomeEmailPreviewBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WelcomeEmailPreviewBuilder {
    brand_values: Option<HashMap<String, String>>,
    from_line: Option<String>,
    product_name: Option<String>,
    logo_url: Option<String>,
    brand_color: Option<String>,
    button_text_color: Option<String>,
}

impl WelcomeEmailPreviewBuilder {
    pub fn brand_values(mut self, value: HashMap<String, String>) -> Self {
        self.brand_values = Some(value);
        self
    }

    pub fn from_line(mut self, value: impl Into<String>) -> Self {
        self.from_line = Some(value.into());
        self
    }

    pub fn product_name(mut self, value: impl Into<String>) -> Self {
        self.product_name = Some(value.into());
        self
    }

    pub fn logo_url(mut self, value: impl Into<String>) -> Self {
        self.logo_url = Some(value.into());
        self
    }

    pub fn brand_color(mut self, value: impl Into<String>) -> Self {
        self.brand_color = Some(value.into());
        self
    }

    pub fn button_text_color(mut self, value: impl Into<String>) -> Self {
        self.button_text_color = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WelcomeEmailPreview`].
    /// This method will fail if any of the following fields are not set:
    /// - [`brand_values`](WelcomeEmailPreviewBuilder::brand_values)
    /// - [`from_line`](WelcomeEmailPreviewBuilder::from_line)
    /// - [`product_name`](WelcomeEmailPreviewBuilder::product_name)
    /// - [`brand_color`](WelcomeEmailPreviewBuilder::brand_color)
    /// - [`button_text_color`](WelcomeEmailPreviewBuilder::button_text_color)
    pub fn build(self) -> Result<WelcomeEmailPreview, BuildError> {
        Ok(WelcomeEmailPreview {
            brand_values: self.brand_values.ok_or_else(|| BuildError::missing_field("brand_values"))?,
            from_line: self.from_line.ok_or_else(|| BuildError::missing_field("from_line"))?,
            product_name: self.product_name.ok_or_else(|| BuildError::missing_field("product_name"))?,
            logo_url: self.logo_url,
            brand_color: self.brand_color.ok_or_else(|| BuildError::missing_field("brand_color"))?,
            button_text_color: self.button_text_color.ok_or_else(|| BuildError::missing_field("button_text_color"))?,
        })
    }
}
