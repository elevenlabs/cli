pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum EndProcedureCompletionBehavior {
    Continue,
    EndTurn,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for EndProcedureCompletionBehavior {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Continue => serializer.serialize_str("continue"),
            Self::EndTurn => serializer.serialize_str("end_turn"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for EndProcedureCompletionBehavior {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "continue" => Ok(Self::Continue),
            "end_turn" => Ok(Self::EndTurn),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for EndProcedureCompletionBehavior {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Continue => write!(f, "continue"),
            Self::EndTurn => write!(f, "end_turn"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
