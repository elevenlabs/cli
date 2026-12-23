pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SpeechToSpeechStreamRequestTargetAccent {
    American,
    British,
    Australian,
    Canadian,
    Indian,
    Nigerian,
    Scottish,
    SouthAfrican,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for SpeechToSpeechStreamRequestTargetAccent {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::American => serializer.serialize_str("american"),
            Self::British => serializer.serialize_str("british"),
            Self::Australian => serializer.serialize_str("australian"),
            Self::Canadian => serializer.serialize_str("canadian"),
            Self::Indian => serializer.serialize_str("indian"),
            Self::Nigerian => serializer.serialize_str("nigerian"),
            Self::Scottish => serializer.serialize_str("scottish"),
            Self::SouthAfrican => serializer.serialize_str("south_african"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for SpeechToSpeechStreamRequestTargetAccent {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "american" => Ok(Self::American),
            "british" => Ok(Self::British),
            "australian" => Ok(Self::Australian),
            "canadian" => Ok(Self::Canadian),
            "indian" => Ok(Self::Indian),
            "nigerian" => Ok(Self::Nigerian),
            "scottish" => Ok(Self::Scottish),
            "south_african" => Ok(Self::SouthAfrican),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for SpeechToSpeechStreamRequestTargetAccent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::American => write!(f, "american"),
            Self::British => write!(f, "british"),
            Self::Australian => write!(f, "australian"),
            Self::Canadian => write!(f, "canadian"),
            Self::Indian => write!(f, "indian"),
            Self::Nigerian => write!(f, "nigerian"),
            Self::Scottish => write!(f, "scottish"),
            Self::SouthAfrican => write!(f, "south_african"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
