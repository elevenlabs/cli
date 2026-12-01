pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum IdentityVerificationMethod {
    Unverified,
    WorkspaceAsserted,
    ProviderAsserted,
    ChallengeVerified,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for IdentityVerificationMethod {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Unverified => serializer.serialize_str("unverified"),
            Self::WorkspaceAsserted => serializer.serialize_str("workspace_asserted"),
            Self::ProviderAsserted => serializer.serialize_str("provider_asserted"),
            Self::ChallengeVerified => serializer.serialize_str("challenge_verified"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for IdentityVerificationMethod {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "unverified" => Ok(Self::Unverified),
            "workspace_asserted" => Ok(Self::WorkspaceAsserted),
            "provider_asserted" => Ok(Self::ProviderAsserted),
            "challenge_verified" => Ok(Self::ChallengeVerified),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for IdentityVerificationMethod {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unverified => write!(f, "unverified"),
            Self::WorkspaceAsserted => write!(f, "workspace_asserted"),
            Self::ProviderAsserted => write!(f, "provider_asserted"),
            Self::ChallengeVerified => write!(f, "challenge_verified"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
