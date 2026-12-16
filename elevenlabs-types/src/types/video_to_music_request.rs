pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct VideoToMusicRequest {
    #[serde(default)]
    pub videos: Vec<Vec<u8>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model_id: Option<MusicModelId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub add_sfx: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub separate_tracks: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub use_audio_as_reference: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub finetune_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub finetune_strength: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sign_with_c2pa: Option<bool>,
    #[serde(skip)]
    pub output_format: Option<AllowedOutputFormats>,
    #[serde(skip)]
    pub enable_logging: Option<bool>,
}
impl VideoToMusicRequest {
    pub fn to_multipart(self) -> reqwest::multipart::Form {
    let mut form = reqwest::multipart::Form::new();

    for file_data in &self.videos {
        form = form.part(
            "videos",
            reqwest::multipart::Part::bytes(file_data.clone())
                .file_name("videos")
                .mime_str("application/octet-stream").unwrap()
        );
    }

    if let Some(ref value) = self.description {
        form = form.text("description", value.clone());
    }

    if let Some(ref value) = self.tags {
        if let Ok(json_str) = serde_json::to_string(value) {
            form = form.text("tags", json_str);
        }
    }

    if let Some(ref value) = self.model_id {
        if let Ok(json_str) = serde_json::to_string(value) {
            form = form.text("model_id", json_str);
        }
    }

    if let Some(ref value) = self.add_sfx {
        if let Ok(json_str) = serde_json::to_string(value) {
            form = form.text("add_sfx", json_str);
        }
    }

    if let Some(ref value) = self.separate_tracks {
        if let Ok(json_str) = serde_json::to_string(value) {
            form = form.text("separate_tracks", json_str);
        }
    }

    if let Some(ref value) = self.use_audio_as_reference {
        if let Ok(json_str) = serde_json::to_string(value) {
            form = form.text("use_audio_as_reference", json_str);
        }
    }

    if let Some(ref value) = self.finetune_id {
        form = form.text("finetune_id", value.clone());
    }

    if let Some(ref value) = self.finetune_strength {
        if let Ok(json_str) = serde_json::to_string(value) {
            form = form.text("finetune_strength", json_str);
        }
    }

    if let Some(ref value) = self.sign_with_c2pa {
        if let Ok(json_str) = serde_json::to_string(value) {
            form = form.text("sign_with_c2pa", json_str);
        }
    }

    form
}
}

impl VideoToMusicRequest {
    pub fn builder() -> VideoToMusicRequestBuilder {
        <VideoToMusicRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct VideoToMusicRequestBuilder {
    videos: Option<Vec<Vec<u8>>>,
    description: Option<String>,
    tags: Option<Vec<String>>,
    model_id: Option<MusicModelId>,
    add_sfx: Option<bool>,
    separate_tracks: Option<bool>,
    use_audio_as_reference: Option<bool>,
    finetune_id: Option<String>,
    finetune_strength: Option<f64>,
    sign_with_c2pa: Option<bool>,
    output_format: Option<AllowedOutputFormats>,
    enable_logging: Option<bool>,
}

impl VideoToMusicRequestBuilder {
    pub fn videos(mut self, value: Vec<Vec<u8>>) -> Self {
        self.videos = Some(value);
        self
    }

    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    pub fn tags(mut self, value: Vec<String>) -> Self {
        self.tags = Some(value);
        self
    }

    pub fn model_id(mut self, value: MusicModelId) -> Self {
        self.model_id = Some(value);
        self
    }

    pub fn add_sfx(mut self, value: bool) -> Self {
        self.add_sfx = Some(value);
        self
    }

    pub fn separate_tracks(mut self, value: bool) -> Self {
        self.separate_tracks = Some(value);
        self
    }

    pub fn use_audio_as_reference(mut self, value: bool) -> Self {
        self.use_audio_as_reference = Some(value);
        self
    }

    pub fn finetune_id(mut self, value: impl Into<String>) -> Self {
        self.finetune_id = Some(value.into());
        self
    }

    pub fn finetune_strength(mut self, value: f64) -> Self {
        self.finetune_strength = Some(value);
        self
    }

    pub fn sign_with_c2pa(mut self, value: bool) -> Self {
        self.sign_with_c2pa = Some(value);
        self
    }

    pub fn output_format(mut self, value: AllowedOutputFormats) -> Self {
        self.output_format = Some(value);
        self
    }

    pub fn enable_logging(mut self, value: bool) -> Self {
        self.enable_logging = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`VideoToMusicRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`videos`](VideoToMusicRequestBuilder::videos)
    pub fn build(self) -> Result<VideoToMusicRequest, BuildError> {
        Ok(VideoToMusicRequest {
            videos: self.videos.ok_or_else(|| BuildError::missing_field("videos"))?,
            description: self.description,
            tags: self.tags,
            model_id: self.model_id,
            add_sfx: self.add_sfx,
            separate_tracks: self.separate_tracks,
            use_audio_as_reference: self.use_audio_as_reference,
            finetune_id: self.finetune_id,
            finetune_strength: self.finetune_strength,
            sign_with_c2pa: self.sign_with_c2pa,
            output_format: self.output_format,
            enable_logging: self.enable_logging,
        })
    }
}
