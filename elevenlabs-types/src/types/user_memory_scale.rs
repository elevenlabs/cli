pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// How much of a user's history an agent carries into the prompt.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum UserMemoryScale {
    Minimal,
    Balanced,
    Maximum,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for UserMemoryScale {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Minimal => serializer.serialize_str("minimal"),
            Self::Balanced => serializer.serialize_str("balanced"),
            Self::Maximum => serializer.serialize_str("maximum"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for UserMemoryScale {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "minimal" => Ok(Self::Minimal),
            "balanced" => Ok(Self::Balanced),
            "maximum" => Ok(Self::Maximum),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for UserMemoryScale {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Minimal => write!(f, "minimal"),
            Self::Balanced => write!(f, "balanced"),
            Self::Maximum => write!(f, "maximum"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
