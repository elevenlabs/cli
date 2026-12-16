pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PostCallWebhookDeliveryReason {
    NotConfigured,
    WebhookDisabled,
    WebhookAutoDisabled,
    WebhookNotFound,
    ConfigurationError,
    RedactionFailed,
    PersistentSession,
    NoAudio,
    InternalError,
    Timeout,
    ConnectionError,
    HttpError,
    RetryQueueFull,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for PostCallWebhookDeliveryReason {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::NotConfigured => serializer.serialize_str("not_configured"),
            Self::WebhookDisabled => serializer.serialize_str("webhook_disabled"),
            Self::WebhookAutoDisabled => serializer.serialize_str("webhook_auto_disabled"),
            Self::WebhookNotFound => serializer.serialize_str("webhook_not_found"),
            Self::ConfigurationError => serializer.serialize_str("configuration_error"),
            Self::RedactionFailed => serializer.serialize_str("redaction_failed"),
            Self::PersistentSession => serializer.serialize_str("persistent_session"),
            Self::NoAudio => serializer.serialize_str("no_audio"),
            Self::InternalError => serializer.serialize_str("internal_error"),
            Self::Timeout => serializer.serialize_str("timeout"),
            Self::ConnectionError => serializer.serialize_str("connection_error"),
            Self::HttpError => serializer.serialize_str("http_error"),
            Self::RetryQueueFull => serializer.serialize_str("retry_queue_full"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for PostCallWebhookDeliveryReason {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "not_configured" => Ok(Self::NotConfigured),
            "webhook_disabled" => Ok(Self::WebhookDisabled),
            "webhook_auto_disabled" => Ok(Self::WebhookAutoDisabled),
            "webhook_not_found" => Ok(Self::WebhookNotFound),
            "configuration_error" => Ok(Self::ConfigurationError),
            "redaction_failed" => Ok(Self::RedactionFailed),
            "persistent_session" => Ok(Self::PersistentSession),
            "no_audio" => Ok(Self::NoAudio),
            "internal_error" => Ok(Self::InternalError),
            "timeout" => Ok(Self::Timeout),
            "connection_error" => Ok(Self::ConnectionError),
            "http_error" => Ok(Self::HttpError),
            "retry_queue_full" => Ok(Self::RetryQueueFull),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for PostCallWebhookDeliveryReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotConfigured => write!(f, "not_configured"),
            Self::WebhookDisabled => write!(f, "webhook_disabled"),
            Self::WebhookAutoDisabled => write!(f, "webhook_auto_disabled"),
            Self::WebhookNotFound => write!(f, "webhook_not_found"),
            Self::ConfigurationError => write!(f, "configuration_error"),
            Self::RedactionFailed => write!(f, "redaction_failed"),
            Self::PersistentSession => write!(f, "persistent_session"),
            Self::NoAudio => write!(f, "no_audio"),
            Self::InternalError => write!(f, "internal_error"),
            Self::Timeout => write!(f, "timeout"),
            Self::ConnectionError => write!(f, "connection_error"),
            Self::HttpError => write!(f, "http_error"),
            Self::RetryQueueFull => write!(f, "retry_queue_full"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
