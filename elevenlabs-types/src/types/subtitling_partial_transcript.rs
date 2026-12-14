pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct SubtitlingPartialTranscript {
    pub message_type: String,
    #[serde(default)]
    pub text: String,
    /// The language of the speech so far in the current segment. Null until the text is long enough to tell and the same language has been seen on consecutive partials. The final transcript's language_code is authoritative.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language_code: Option<String>,
}

impl SubtitlingPartialTranscript {
    pub fn builder() -> SubtitlingPartialTranscriptBuilder {
        <SubtitlingPartialTranscriptBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SubtitlingPartialTranscriptBuilder {
    message_type: Option<String>,
    text: Option<String>,
    language_code: Option<String>,
}

impl SubtitlingPartialTranscriptBuilder {
    pub fn message_type(mut self, value: impl Into<String>) -> Self {
        self.message_type = Some(value.into());
        self
    }

    pub fn text(mut self, value: impl Into<String>) -> Self {
        self.text = Some(value.into());
        self
    }

    pub fn language_code(mut self, value: impl Into<String>) -> Self {
        self.language_code = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SubtitlingPartialTranscript`].
    /// This method will fail if any of the following fields are not set:
    /// - [`message_type`](SubtitlingPartialTranscriptBuilder::message_type)
    /// - [`text`](SubtitlingPartialTranscriptBuilder::text)
    pub fn build(self) -> Result<SubtitlingPartialTranscript, BuildError> {
        Ok(SubtitlingPartialTranscript {
            message_type: self.message_type.ok_or_else(|| BuildError::missing_field("message_type"))?,
            text: self.text.ok_or_else(|| BuildError::missing_field("text"))?,
            language_code: self.language_code,
        })
    }
}
