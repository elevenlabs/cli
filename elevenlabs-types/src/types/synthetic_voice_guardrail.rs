pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Flags caller audio as synthetic. There is no configurable trigger action.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SyntheticVoiceGuardrail {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_enabled: Option<bool>,
}

impl SyntheticVoiceGuardrail {
    pub fn builder() -> SyntheticVoiceGuardrailBuilder {
        <SyntheticVoiceGuardrailBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SyntheticVoiceGuardrailBuilder {
    is_enabled: Option<bool>,
}

impl SyntheticVoiceGuardrailBuilder {
    pub fn is_enabled(mut self, value: bool) -> Self {
        self.is_enabled = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SyntheticVoiceGuardrail`].
    pub fn build(self) -> Result<SyntheticVoiceGuardrail, BuildError> {
        Ok(SyntheticVoiceGuardrail {
            is_enabled: self.is_enabled,
        })
    }
}
