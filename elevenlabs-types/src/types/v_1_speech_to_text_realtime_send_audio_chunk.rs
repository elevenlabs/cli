pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(untagged)]
pub enum SendAudioChunk {
        InputAudioChunkPayload(InputAudioChunkPayload),

        UpdateKeyterms(UpdateKeyterms),
}

impl SendAudioChunk {
    pub fn is_input_audio_chunk_payload(&self) -> bool {
        matches!(self, Self::InputAudioChunkPayload(_))
    }

    pub fn is_update_keyterms(&self) -> bool {
        matches!(self, Self::UpdateKeyterms(_))
    }


    pub fn as_input_audio_chunk_payload(&self) -> Option<&InputAudioChunkPayload> {
        match self {
                    Self::InputAudioChunkPayload(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_input_audio_chunk_payload(self) -> Option<InputAudioChunkPayload> {
        match self {
                    Self::InputAudioChunkPayload(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_update_keyterms(&self) -> Option<&UpdateKeyterms> {
        match self {
                    Self::UpdateKeyterms(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_update_keyterms(self) -> Option<UpdateKeyterms> {
        match self {
                    Self::UpdateKeyterms(value) => Some(value),
                    _ => None,
                }
    }
}

impl fmt::Display for SendAudioChunk {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InputAudioChunkPayload(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::UpdateKeyterms(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
        }
    }
}
