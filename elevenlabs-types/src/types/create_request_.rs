pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CreateRequest4 {
    #[serde(default)]
    #[serde(with = "crate::core::base64_bytes")]
    pub file: Vec<u8>,
    #[serde(default)]
    pub text: String,
}
impl CreateRequest4 {
    pub fn to_multipart(self) -> reqwest::multipart::Form {
    let mut form = reqwest::multipart::Form::new();

    form = form.part(
        "file",
        reqwest::multipart::Part::bytes(self.file.clone())
            .file_name("file")
            .mime_str("application/octet-stream").unwrap()
    );

    form = form.text("text", self.text.clone());

    form
}
}

impl CreateRequest4 {
    pub fn builder() -> CreateRequest4Builder {
        <CreateRequest4Builder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateRequest4Builder {
    file: Option<Vec<u8>>,
    text: Option<String>,
}

impl CreateRequest4Builder {
    pub fn file(mut self, value: Vec<u8>) -> Self {
        self.file = Some(value);
        self
    }

    pub fn text(mut self, value: impl Into<String>) -> Self {
        self.text = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateRequest4`].
    /// This method will fail if any of the following fields are not set:
    /// - [`file`](CreateRequest4Builder::file)
    /// - [`text`](CreateRequest4Builder::text)
    pub fn build(self) -> Result<CreateRequest4, BuildError> {
        Ok(CreateRequest4 {
            file: self.file.ok_or_else(|| BuildError::missing_field("file"))?,
            text: self.text.ok_or_else(|| BuildError::missing_field("text"))?,
        })
    }
}
