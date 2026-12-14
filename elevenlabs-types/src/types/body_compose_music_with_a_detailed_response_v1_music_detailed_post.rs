pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct BodyComposeMusicWithADetailedResponseV1MusicDetailedPost {
    /// A simple text prompt to generate a song from. Cannot be used in conjunction with `composition_plan`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prompt: Option<String>,
    /// A detailed composition plan to guide music generation. Cannot be used in conjunction with `prompt`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub composition_plan: Option<BodyComposeMusicWithADetailedResponseV1MusicDetailedPostCompositionPlan>,
    /// The length of the song to generate in milliseconds. Used only in conjunction with `prompt`. Must be between 3000ms and 600000ms. Optional - if not provided, the model will choose a length based on the prompt.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub music_length_ms: Option<i64>,
    /// The model to use for the generation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model_id: Option<MusicModelId>,
    /// Random seed to initialize the music generation process. Providing the same seed with the same parameters can help achieve more consistent results, but exact reproducibility is not guaranteed and outputs may change across system updates. Cannot be used in conjunction with prompt.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seed: Option<i64>,
    /// If true, guarantees that the generated song will be instrumental. If false, the song may or may not be instrumental depending on the `prompt`. Can only be used with `prompt`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub force_instrumental: Option<bool>,
    /// The ID of the finetune to use for the generation
    #[serde(skip_serializing_if = "Option::is_none")]
    pub finetune_id: Option<String>,
    /// How strongly the finetune influences the generation. Defaults to 1.0 (full strength). Lower values soften the influence of the finetune, leaving more room for prompt-level steering. Only meaningful when `finetune_id` is also provided.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub finetune_strength: Option<f64>,
    /// Controls how strictly section durations in the `composition_plan` are enforced. Only used with `composition_plan` and only applies to `music_v1`; for `music_v2` and `music_v2_5` section durations are always enforced and this is ignored. When false for `music_v1`, the model may adjust individual section durations for better quality and latency, while preserving the total song duration from the plan.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub respect_sections_durations: Option<bool>,
    /// Whether to store the generated song for inpainting.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub store_for_inpainting: Option<bool>,
    /// Whether to return the timestamps of the words in the generated song.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub with_timestamps: Option<bool>,
    /// Whether to return the visual waveform of the generated song.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub with_waveform_visual: Option<bool>,
    /// Whether to sign the generated song with C2PA. Applicable only for mp3 files.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sign_with_c2pa: Option<bool>,
    /// Output format of the generated audio. Formatted as codec_sample_rate_bitrate. Use "auto" (the default) to let the API pick the best format for the selected model: mp3_44100_128 for v1 models and mp3_48000_192 for v2 models.
    #[serde(skip)]
    pub output_format: Option<MusicComposeDetailedRequestOutputFormat>,
    /// When enable_logging is set to false zero retention mode will be used for the request. Zero retention mode may only be used by enterprise customers.
    #[serde(skip)]
    pub enable_logging: Option<bool>,
}

impl BodyComposeMusicWithADetailedResponseV1MusicDetailedPost {
    pub fn builder() -> BodyComposeMusicWithADetailedResponseV1MusicDetailedPostBuilder {
        <BodyComposeMusicWithADetailedResponseV1MusicDetailedPostBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BodyComposeMusicWithADetailedResponseV1MusicDetailedPostBuilder {
    prompt: Option<String>,
    composition_plan: Option<BodyComposeMusicWithADetailedResponseV1MusicDetailedPostCompositionPlan>,
    music_length_ms: Option<i64>,
    model_id: Option<MusicModelId>,
    seed: Option<i64>,
    force_instrumental: Option<bool>,
    finetune_id: Option<String>,
    finetune_strength: Option<f64>,
    respect_sections_durations: Option<bool>,
    store_for_inpainting: Option<bool>,
    with_timestamps: Option<bool>,
    with_waveform_visual: Option<bool>,
    sign_with_c2pa: Option<bool>,
    output_format: Option<MusicComposeDetailedRequestOutputFormat>,
    enable_logging: Option<bool>,
}

impl BodyComposeMusicWithADetailedResponseV1MusicDetailedPostBuilder {
    pub fn prompt(mut self, value: impl Into<String>) -> Self {
        self.prompt = Some(value.into());
        self
    }

    pub fn composition_plan(mut self, value: BodyComposeMusicWithADetailedResponseV1MusicDetailedPostCompositionPlan) -> Self {
        self.composition_plan = Some(value);
        self
    }

    pub fn music_length_ms(mut self, value: i64) -> Self {
        self.music_length_ms = Some(value);
        self
    }

    pub fn model_id(mut self, value: MusicModelId) -> Self {
        self.model_id = Some(value);
        self
    }

    pub fn seed(mut self, value: i64) -> Self {
        self.seed = Some(value);
        self
    }

    pub fn force_instrumental(mut self, value: bool) -> Self {
        self.force_instrumental = Some(value);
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

    pub fn respect_sections_durations(mut self, value: bool) -> Self {
        self.respect_sections_durations = Some(value);
        self
    }

    pub fn store_for_inpainting(mut self, value: bool) -> Self {
        self.store_for_inpainting = Some(value);
        self
    }

    pub fn with_timestamps(mut self, value: bool) -> Self {
        self.with_timestamps = Some(value);
        self
    }

    pub fn with_waveform_visual(mut self, value: bool) -> Self {
        self.with_waveform_visual = Some(value);
        self
    }

    pub fn sign_with_c2pa(mut self, value: bool) -> Self {
        self.sign_with_c2pa = Some(value);
        self
    }

    pub fn output_format(mut self, value: MusicComposeDetailedRequestOutputFormat) -> Self {
        self.output_format = Some(value);
        self
    }

    pub fn enable_logging(mut self, value: bool) -> Self {
        self.enable_logging = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BodyComposeMusicWithADetailedResponseV1MusicDetailedPost`].
    pub fn build(self) -> Result<BodyComposeMusicWithADetailedResponseV1MusicDetailedPost, BuildError> {
        Ok(BodyComposeMusicWithADetailedResponseV1MusicDetailedPost {
            prompt: self.prompt,
            composition_plan: self.composition_plan,
            music_length_ms: self.music_length_ms,
            model_id: self.model_id,
            seed: self.seed,
            force_instrumental: self.force_instrumental,
            finetune_id: self.finetune_id,
            finetune_strength: self.finetune_strength,
            respect_sections_durations: self.respect_sections_durations,
            store_for_inpainting: self.store_for_inpainting,
            with_timestamps: self.with_timestamps,
            with_waveform_visual: self.with_waveform_visual,
            sign_with_c2pa: self.sign_with_c2pa,
            output_format: self.output_format,
            enable_logging: self.enable_logging,
        })
    }
}

