pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PriorityIntent {
    Emergency,
    Urgent,
    Normal,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for PriorityIntent {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Emergency => serializer.serialize_str("emergency"),
            Self::Urgent => serializer.serialize_str("urgent"),
            Self::Normal => serializer.serialize_str("normal"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for PriorityIntent {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "emergency" => Ok(Self::Emergency),
            "urgent" => Ok(Self::Urgent),
            "normal" => Ok(Self::Normal),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for PriorityIntent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Emergency => write!(f, "emergency"),
            Self::Urgent => write!(f, "urgent"),
            Self::Normal => write!(f, "normal"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
