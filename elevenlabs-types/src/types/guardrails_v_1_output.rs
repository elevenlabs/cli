pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct GuardrailsV1Output {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub focus: Option<FocusGuardrail>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prompt_injection: Option<PromptInjectionGuardrail>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub synthetic_voice: Option<SyntheticVoiceGuardrail>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub human_voice: Option<HumanVoiceGuardrail>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<ContentGuardrailOutput>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom: Option<CustomGuardrailOutput>,
}

impl GuardrailsV1Output {
    pub fn builder() -> GuardrailsV1OutputBuilder {
        <GuardrailsV1OutputBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GuardrailsV1OutputBuilder {
    version: Option<String>,
    focus: Option<FocusGuardrail>,
    prompt_injection: Option<PromptInjectionGuardrail>,
    synthetic_voice: Option<SyntheticVoiceGuardrail>,
    human_voice: Option<HumanVoiceGuardrail>,
    content: Option<ContentGuardrailOutput>,
    custom: Option<CustomGuardrailOutput>,
}

impl GuardrailsV1OutputBuilder {
    pub fn version(mut self, value: impl Into<String>) -> Self {
        self.version = Some(value.into());
        self
    }

    pub fn focus(mut self, value: FocusGuardrail) -> Self {
        self.focus = Some(value);
        self
    }

    pub fn prompt_injection(mut self, value: PromptInjectionGuardrail) -> Self {
        self.prompt_injection = Some(value);
        self
    }

    pub fn synthetic_voice(mut self, value: SyntheticVoiceGuardrail) -> Self {
        self.synthetic_voice = Some(value);
        self
    }

    pub fn human_voice(mut self, value: HumanVoiceGuardrail) -> Self {
        self.human_voice = Some(value);
        self
    }

    pub fn content(mut self, value: ContentGuardrailOutput) -> Self {
        self.content = Some(value);
        self
    }

    pub fn custom(mut self, value: CustomGuardrailOutput) -> Self {
        self.custom = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GuardrailsV1Output`].
    pub fn build(self) -> Result<GuardrailsV1Output, BuildError> {
        Ok(GuardrailsV1Output {
            version: self.version,
            focus: self.focus,
            prompt_injection: self.prompt_injection,
            synthetic_voice: self.synthetic_voice,
            human_voice: self.human_voice,
            content: self.content,
            custom: self.custom,
        })
    }
}
