pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Why a period ended. Stripe values map from ``invoice.billing_reason``.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ReceptionGrantReason {
    NewSubscription,
    Renewal,
    TierChange,
    AnnualRefresh,
    Trial,
    Admin,
    SubscriptionEnded,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for ReceptionGrantReason {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::NewSubscription => serializer.serialize_str("new_subscription"),
            Self::Renewal => serializer.serialize_str("renewal"),
            Self::TierChange => serializer.serialize_str("tier_change"),
            Self::AnnualRefresh => serializer.serialize_str("annual_refresh"),
            Self::Trial => serializer.serialize_str("trial"),
            Self::Admin => serializer.serialize_str("admin"),
            Self::SubscriptionEnded => serializer.serialize_str("subscription_ended"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for ReceptionGrantReason {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "new_subscription" => Ok(Self::NewSubscription),
            "renewal" => Ok(Self::Renewal),
            "tier_change" => Ok(Self::TierChange),
            "annual_refresh" => Ok(Self::AnnualRefresh),
            "trial" => Ok(Self::Trial),
            "admin" => Ok(Self::Admin),
            "subscription_ended" => Ok(Self::SubscriptionEnded),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for ReceptionGrantReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NewSubscription => write!(f, "new_subscription"),
            Self::Renewal => write!(f, "renewal"),
            Self::TierChange => write!(f, "tier_change"),
            Self::AnnualRefresh => write!(f, "annual_refresh"),
            Self::Trial => write!(f, "trial"),
            Self::Admin => write!(f, "admin"),
            Self::SubscriptionEnded => write!(f, "subscription_ended"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
