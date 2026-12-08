pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PlaceholderBlock {
    #[serde(default)]
    pub key: String,
}

impl PlaceholderBlock {
    pub fn builder() -> PlaceholderBlockBuilder {
        <PlaceholderBlockBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PlaceholderBlockBuilder {
    key: Option<String>,
}

impl PlaceholderBlockBuilder {
    pub fn key(mut self, value: impl Into<String>) -> Self {
        self.key = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`PlaceholderBlock`].
    /// This method will fail if any of the following fields are not set:
    /// - [`key`](PlaceholderBlockBuilder::key)
    pub fn build(self) -> Result<PlaceholderBlock, BuildError> {
        Ok(PlaceholderBlock {
            key: self.key.ok_or_else(|| BuildError::missing_field("key"))?,
        })
    }
}
