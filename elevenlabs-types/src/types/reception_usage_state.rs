pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Where a conversation's usage last stood against its allowance.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ReceptionUsageState {
    WithinAllowance,
    Overage,
    Stopped,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for ReceptionUsageState {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::WithinAllowance => serializer.serialize_str("within_allowance"),
            Self::Overage => serializer.serialize_str("overage"),
            Self::Stopped => serializer.serialize_str("stopped"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for ReceptionUsageState {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "within_allowance" => Ok(Self::WithinAllowance),
            "overage" => Ok(Self::Overage),
            "stopped" => Ok(Self::Stopped),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for ReceptionUsageState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::WithinAllowance => write!(f, "within_allowance"),
            Self::Overage => write!(f, "overage"),
            Self::Stopped => write!(f, "stopped"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
