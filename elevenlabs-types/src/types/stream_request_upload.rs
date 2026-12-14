pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct StreamRequest2 {
    #[serde(default)]
    #[serde(with = "crate::core::base64_bytes")]
    pub audio: Vec<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voice_settings: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seed: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remove_background_noise: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_format: Option<SpeechToSpeechStreamRequestFileFormat>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voice_changer_mode: Option<SpeechToSpeechStreamRequestVoiceChangerMode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub pitch_shift_semitones: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub accent_strength: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub melody_strength: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub cadence_strength: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_accent: Option<SpeechToSpeechStreamRequestTargetAccent>,
    #[serde(skip)]
    pub enable_logging: Option<bool>,
    #[serde(skip)]
    pub optimize_streaming_latency: Option<i64>,
    #[serde(skip)]
    pub output_format: Option<SpeechToSpeechStreamRequestOutputFormat>,
}
impl StreamRequest2 {
    pub fn to_multipart(self) -> reqwest::multipart::Form {
    let mut form = reqwest::multipart::Form::new();

    form = form.part(
        "audio",
        reqwest::multipart::Part::bytes(self.audio.clone())
            .file_name("audio")
            .mime_str("application/octet-stream").unwrap()
    );

    if let Some(ref value) = self.model_id {
        form = form.text("model_id", value.clone());
    }

    if let Some(ref value) = self.voice_settings {
        form = form.text("voice_settings", value.clone());
    }

    if let Some(ref value) = self.seed {
        if let Ok(json_str) = serde_json::to_string(value) {
            form = form.text("seed", json_str);
        }
    }

    if let Some(ref value) = self.remove_background_noise {
        if let Ok(json_str) = serde_json::to_string(value) {
            form = form.text("remove_background_noise", json_str);
        }
    }

    if let Some(ref value) = self.file_format {
        if let Ok(json_str) = serde_json::to_string(value) {
            form = form.text("file_format", json_str);
        }
    }

    if let Some(ref value) = self.voice_changer_mode {
        if let Ok(json_str) = serde_json::to_string(value) {
            form = form.text("voice_changer_mode", json_str);
        }
    }

    if let Some(ref value) = self.pitch_shift_semitones {
        if let Ok(json_str) = serde_json::to_string(value) {
            form = form.text("pitch_shift_semitones", json_str);
        }
    }

    if let Some(ref value) = self.accent_strength {
        if let Ok(json_str) = serde_json::to_string(value) {
            form = form.text("accent_strength", json_str);
        }
    }

    if let Some(ref value) = self.melody_strength {
        if let Ok(json_str) = serde_json::to_string(value) {
            form = form.text("melody_strength", json_str);
        }
    }

    if let Some(ref value) = self.cadence_strength {
        if let Ok(json_str) = serde_json::to_string(value) {
            form = form.text("cadence_strength", json_str);
        }
    }

    if let Some(ref value) = self.target_accent {
        if let Ok(json_str) = serde_json::to_string(value) {
            form = form.text("target_accent", json_str);
        }
    }

    form
}
}

impl StreamRequest2 {
    pub fn builder() -> StreamRequest2Builder {
        <StreamRequest2Builder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct StreamRequest2Builder {
    audio: Option<Vec<u8>>,
    model_id: Option<String>,
    voice_settings: Option<String>,
    seed: Option<i64>,
    remove_background_noise: Option<bool>,
    file_format: Option<SpeechToSpeechStreamRequestFileFormat>,
    voice_changer_mode: Option<SpeechToSpeechStreamRequestVoiceChangerMode>,
    pitch_shift_semitones: Option<f64>,
    accent_strength: Option<f64>,
    melody_strength: Option<f64>,
    cadence_strength: Option<f64>,
    target_accent: Option<SpeechToSpeechStreamRequestTargetAccent>,
    enable_logging: Option<bool>,
    optimize_streaming_latency: Option<i64>,
    output_format: Option<SpeechToSpeechStreamRequestOutputFormat>,
}

impl StreamRequest2Builder {
    pub fn audio(mut self, value: Vec<u8>) -> Self {
        self.audio = Some(value);
        self
    }

    pub fn model_id(mut self, value: impl Into<String>) -> Self {
        self.model_id = Some(value.into());
        self
    }

    pub fn voice_settings(mut self, value: impl Into<String>) -> Self {
        self.voice_settings = Some(value.into());
        self
    }

    pub fn seed(mut self, value: i64) -> Self {
        self.seed = Some(value);
        self
    }

    pub fn remove_background_noise(mut self, value: bool) -> Self {
        self.remove_background_noise = Some(value);
        self
    }

    pub fn file_format(mut self, value: SpeechToSpeechStreamRequestFileFormat) -> Self {
        self.file_format = Some(value);
        self
    }

    pub fn voice_changer_mode(mut self, value: SpeechToSpeechStreamRequestVoiceChangerMode) -> Self {
        self.voice_changer_mode = Some(value);
        self
    }

    pub fn pitch_shift_semitones(mut self, value: f64) -> Self {
        self.pitch_shift_semitones = Some(value);
        self
    }

    pub fn accent_strength(mut self, value: f64) -> Self {
        self.accent_strength = Some(value);
        self
    }

    pub fn melody_strength(mut self, value: f64) -> Self {
        self.melody_strength = Some(value);
        self
    }

    pub fn cadence_strength(mut self, value: f64) -> Self {
        self.cadence_strength = Some(value);
        self
    }

    pub fn target_accent(mut self, value: SpeechToSpeechStreamRequestTargetAccent) -> Self {
        self.target_accent = Some(value);
        self
    }

    pub fn enable_logging(mut self, value: bool) -> Self {
        self.enable_logging = Some(value);
        self
    }

    pub fn optimize_streaming_latency(mut self, value: i64) -> Self {
        self.optimize_streaming_latency = Some(value);
        self
    }

    pub fn output_format(mut self, value: SpeechToSpeechStreamRequestOutputFormat) -> Self {
        self.output_format = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`StreamRequest2`].
    /// This method will fail if any of the following fields are not set:
    /// - [`audio`](StreamRequest2Builder::audio)
    pub fn build(self) -> Result<StreamRequest2, BuildError> {
        Ok(StreamRequest2 {
            audio: self.audio.ok_or_else(|| BuildError::missing_field("audio"))?,
            model_id: self.model_id,
            voice_settings: self.voice_settings,
            seed: self.seed,
            remove_background_noise: self.remove_background_noise,
            file_format: self.file_format,
            voice_changer_mode: self.voice_changer_mode,
            pitch_shift_semitones: self.pitch_shift_semitones,
            accent_strength: self.accent_strength,
            melody_strength: self.melody_strength,
            cadence_strength: self.cadence_strength,
            target_accent: self.target_accent,
            enable_logging: self.enable_logging,
            optimize_streaming_latency: self.optimize_streaming_latency,
            output_format: self.output_format,
        })
    }
}
