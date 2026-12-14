pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Flags caller audio as human. There is no configurable trigger action.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct HumanVoiceGuardrail {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_enabled: Option<bool>,
}

impl HumanVoiceGuardrail {
    pub fn builder() -> HumanVoiceGuardrailBuilder {
        <HumanVoiceGuardrailBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct HumanVoiceGuardrailBuilder {
    is_enabled: Option<bool>,
}

impl HumanVoiceGuardrailBuilder {
    pub fn is_enabled(mut self, value: bool) -> Self {
        self.is_enabled = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`HumanVoiceGuardrail`].
    pub fn build(self) -> Result<HumanVoiceGuardrail, BuildError> {
        Ok(HumanVoiceGuardrail {
            is_enabled: self.is_enabled,
        })
    }
}
