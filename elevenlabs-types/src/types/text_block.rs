pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TextBlock {
    #[serde(default)]
    pub value: String,
}

impl TextBlock {
    pub fn builder() -> TextBlockBuilder {
        <TextBlockBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TextBlockBuilder {
    value: Option<String>,
}

impl TextBlockBuilder {
    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TextBlock`].
    /// This method will fail if any of the following fields are not set:
    /// - [`value`](TextBlockBuilder::value)
    pub fn build(self) -> Result<TextBlock, BuildError> {
        Ok(TextBlock {
            value: self.value.ok_or_else(|| BuildError::missing_field("value"))?,
        })
    }
}
