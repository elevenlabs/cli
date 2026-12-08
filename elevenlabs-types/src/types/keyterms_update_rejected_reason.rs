pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum KeytermsUpdateRejectedReason {
    TooManyTerms,
    TooManyCharacters,
    InvalidKeyterm,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for KeytermsUpdateRejectedReason {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::TooManyTerms => serializer.serialize_str("too_many_terms"),
            Self::TooManyCharacters => serializer.serialize_str("too_many_characters"),
            Self::InvalidKeyterm => serializer.serialize_str("invalid_keyterm"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for KeytermsUpdateRejectedReason {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "too_many_terms" => Ok(Self::TooManyTerms),
            "too_many_characters" => Ok(Self::TooManyCharacters),
            "invalid_keyterm" => Ok(Self::InvalidKeyterm),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for KeytermsUpdateRejectedReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooManyTerms => write!(f, "too_many_terms"),
            Self::TooManyCharacters => write!(f, "too_many_characters"),
            Self::InvalidKeyterm => write!(f, "invalid_keyterm"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
