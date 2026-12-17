pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct LargeResultHandling {
    #[serde(default)]
    pub enabled: bool,
    /// Results longer than this many characters reach the agent in text conversations as a preview it can read from; if not set, the default for the model is used.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_text_result_length: Option<i64>,
    /// Results longer than this many characters reach the agent in voice conversations as a preview it can read from; if not set, the default for the model is used.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_voice_result_length: Option<i64>,
}

impl LargeResultHandling {
    pub fn builder() -> LargeResultHandlingBuilder {
        <LargeResultHandlingBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct LargeResultHandlingBuilder {
    enabled: Option<bool>,
    max_text_result_length: Option<i64>,
    max_voice_result_length: Option<i64>,
}

impl LargeResultHandlingBuilder {
    pub fn enabled(mut self, value: bool) -> Self {
        self.enabled = Some(value);
        self
    }

    pub fn max_text_result_length(mut self, value: i64) -> Self {
        self.max_text_result_length = Some(value);
        self
    }

    pub fn max_voice_result_length(mut self, value: i64) -> Self {
        self.max_voice_result_length = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`LargeResultHandling`].
    /// This method will fail if any of the following fields are not set:
    /// - [`enabled`](LargeResultHandlingBuilder::enabled)
    pub fn build(self) -> Result<LargeResultHandling, BuildError> {
        Ok(LargeResultHandling {
            enabled: self.enabled.ok_or_else(|| BuildError::missing_field("enabled"))?,
            max_text_result_length: self.max_text_result_length,
            max_voice_result_length: self.max_voice_result_length,
        })
    }
}
