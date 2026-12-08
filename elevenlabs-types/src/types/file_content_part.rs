pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct FileContentPart {
    pub r#type: String,
    pub source: FileContentPartSource,
}

impl FileContentPart {
    pub fn builder() -> FileContentPartBuilder {
        <FileContentPartBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct FileContentPartBuilder {
    r#type: Option<String>,
    source: Option<FileContentPartSource>,
}

impl FileContentPartBuilder {
    pub fn r#type(mut self, value: impl Into<String>) -> Self {
        self.r#type = Some(value.into());
        self
    }

    pub fn source(mut self, value: FileContentPartSource) -> Self {
        self.source = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`FileContentPart`].
    /// This method will fail if any of the following fields are not set:
    /// - [`r#type`](FileContentPartBuilder::r#type)
    /// - [`source`](FileContentPartBuilder::source)
    pub fn build(self) -> Result<FileContentPart, BuildError> {
        Ok(FileContentPart {
            r#type: self.r#type.ok_or_else(|| BuildError::missing_field("r#type"))?,
            source: self.source.ok_or_else(|| BuildError::missing_field("source"))?,
        })
    }
}
