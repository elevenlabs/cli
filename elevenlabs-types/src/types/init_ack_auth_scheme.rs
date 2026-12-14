pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Authentication scheme the Speech Engine server used to verify the inbound WebSocket upgrade ('ml-dsa-44', 'hs256', or 'none').
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum InitAckAuthScheme {
    MlDsa44,
    Hs256,
    None,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for InitAckAuthScheme {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::MlDsa44 => serializer.serialize_str("ml-dsa-44"),
            Self::Hs256 => serializer.serialize_str("hs256"),
            Self::None => serializer.serialize_str("none"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for InitAckAuthScheme {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "ml-dsa-44" => Ok(Self::MlDsa44),
            "hs256" => Ok(Self::Hs256),
            "none" => Ok(Self::None),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for InitAckAuthScheme {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MlDsa44 => write!(f, "ml-dsa-44"),
            Self::Hs256 => write!(f, "hs256"),
            Self::None => write!(f, "none"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
