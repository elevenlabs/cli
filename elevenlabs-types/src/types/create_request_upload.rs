pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateRequest2 {
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::base64_bytes::option")]
    pub video_file: Option<Vec<u8>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub video_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::base64_bytes::option")]
    pub audio_file: Option<Vec<u8>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reference: Option<String>,
}
impl CreateRequest2 {
    pub fn to_multipart(self) -> reqwest::multipart::Form {
    let mut form = reqwest::multipart::Form::new();

    if let Some(ref file_data) = self.video_file {
        form = form.part(
            "video_file",
            reqwest::multipart::Part::bytes(file_data.clone())
                .file_name("video_file")
                .mime_str("application/octet-stream").unwrap()
        );
    }

    if let Some(ref file_data) = self.audio_file {
        form = form.part(
            "audio_file",
            reqwest::multipart::Part::bytes(file_data.clone())
                .file_name("audio_file")
                .mime_str("application/octet-stream").unwrap()
        );
    }

    if let Some(ref value) = self.video_url {
        form = form.text("video_url", value.clone());
    }

    if let Some(ref value) = self.audio_url {
        form = form.text("audio_url", value.clone());
    }

    if let Some(ref value) = self.model_id {
        form = form.text("model_id", value.clone());
    }

    if let Some(ref value) = self.reference {
        form = form.text("reference", value.clone());
    }

    form
}
}

impl CreateRequest2 {
    pub fn builder() -> CreateRequest2Builder {
        <CreateRequest2Builder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateRequest2Builder {
    video_file: Option<Vec<u8>>,
    video_url: Option<String>,
    audio_file: Option<Vec<u8>>,
    audio_url: Option<String>,
    model_id: Option<String>,
    reference: Option<String>,
}

impl CreateRequest2Builder {
    pub fn video_file(mut self, value: Vec<u8>) -> Self {
        self.video_file = Some(value);
        self
    }

    pub fn video_url(mut self, value: impl Into<String>) -> Self {
        self.video_url = Some(value.into());
        self
    }

    pub fn audio_file(mut self, value: Vec<u8>) -> Self {
        self.audio_file = Some(value);
        self
    }

    pub fn audio_url(mut self, value: impl Into<String>) -> Self {
        self.audio_url = Some(value.into());
        self
    }

    pub fn model_id(mut self, value: impl Into<String>) -> Self {
        self.model_id = Some(value.into());
        self
    }

    pub fn reference(mut self, value: impl Into<String>) -> Self {
        self.reference = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateRequest2`].
    pub fn build(self) -> Result<CreateRequest2, BuildError> {
        Ok(CreateRequest2 {
            video_file: self.video_file,
            video_url: self.video_url,
            audio_file: self.audio_file,
            audio_url: self.audio_url,
            model_id: self.model_id,
            reference: self.reference,
        })
    }
}
