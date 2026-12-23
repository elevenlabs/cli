pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum UsageChannel {
    Phone,
    WebVoice,
    HumanFirst,
    ChatMessage,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for UsageChannel {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Phone => serializer.serialize_str("phone"),
            Self::WebVoice => serializer.serialize_str("web_voice"),
            Self::HumanFirst => serializer.serialize_str("human_first"),
            Self::ChatMessage => serializer.serialize_str("chat_message"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for UsageChannel {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "phone" => Ok(Self::Phone),
            "web_voice" => Ok(Self::WebVoice),
            "human_first" => Ok(Self::HumanFirst),
            "chat_message" => Ok(Self::ChatMessage),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for UsageChannel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Phone => write!(f, "phone"),
            Self::WebVoice => write!(f, "web_voice"),
            Self::HumanFirst => write!(f, "human_first"),
            Self::ChatMessage => write!(f, "chat_message"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
