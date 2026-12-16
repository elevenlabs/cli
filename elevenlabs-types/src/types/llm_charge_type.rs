pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum LlmChargeType {
    LlmInputTokens,
    LlmOutputTokens,
    LlmInputCacheReadTokens,
    LlmInputCacheWriteTokens,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for LlmChargeType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::LlmInputTokens => serializer.serialize_str("llm_input_tokens"),
            Self::LlmOutputTokens => serializer.serialize_str("llm_output_tokens"),
            Self::LlmInputCacheReadTokens => serializer.serialize_str("llm_input_cache_read_tokens"),
            Self::LlmInputCacheWriteTokens => serializer.serialize_str("llm_input_cache_write_tokens"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for LlmChargeType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "llm_input_tokens" => Ok(Self::LlmInputTokens),
            "llm_output_tokens" => Ok(Self::LlmOutputTokens),
            "llm_input_cache_read_tokens" => Ok(Self::LlmInputCacheReadTokens),
            "llm_input_cache_write_tokens" => Ok(Self::LlmInputCacheWriteTokens),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for LlmChargeType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LlmInputTokens => write!(f, "llm_input_tokens"),
            Self::LlmOutputTokens => write!(f, "llm_output_tokens"),
            Self::LlmInputCacheReadTokens => write!(f, "llm_input_cache_read_tokens"),
            Self::LlmInputCacheWriteTokens => write!(f, "llm_input_cache_write_tokens"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
