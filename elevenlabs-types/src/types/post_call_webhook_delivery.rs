pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct PostCallWebhookDelivery {
    pub status: PostCallWebhookDeliveryStatus,
    /// Why the webhook was skipped or its last attempt failed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<PostCallWebhookDeliveryReason>,
    /// The status code the endpoint answered with.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub http_status_code: Option<i64>,
    /// The webhook the event is sent to; unset when none is configured.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_id: Option<String>,
    /// Number of the latest delivery attempt, including a retry skipped or failed before sending; 0 when the first attempt was skipped or failed before sending.
    #[serde(default)]
    pub attempts: i64,
    /// When this status was recorded.
    #[serde(default)]
    pub updated_at_unix_secs: i64,
}

impl PostCallWebhookDelivery {
    pub fn builder() -> PostCallWebhookDeliveryBuilder {
        <PostCallWebhookDeliveryBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PostCallWebhookDeliveryBuilder {
    status: Option<PostCallWebhookDeliveryStatus>,
    reason: Option<PostCallWebhookDeliveryReason>,
    http_status_code: Option<i64>,
    webhook_id: Option<String>,
    attempts: Option<i64>,
    updated_at_unix_secs: Option<i64>,
}

impl PostCallWebhookDeliveryBuilder {
    pub fn status(mut self, value: PostCallWebhookDeliveryStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn reason(mut self, value: PostCallWebhookDeliveryReason) -> Self {
        self.reason = Some(value);
        self
    }

    pub fn http_status_code(mut self, value: i64) -> Self {
        self.http_status_code = Some(value);
        self
    }

    pub fn webhook_id(mut self, value: impl Into<String>) -> Self {
        self.webhook_id = Some(value.into());
        self
    }

    pub fn attempts(mut self, value: i64) -> Self {
        self.attempts = Some(value);
        self
    }

    pub fn updated_at_unix_secs(mut self, value: i64) -> Self {
        self.updated_at_unix_secs = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PostCallWebhookDelivery`].
    /// This method will fail if any of the following fields are not set:
    /// - [`status`](PostCallWebhookDeliveryBuilder::status)
    /// - [`attempts`](PostCallWebhookDeliveryBuilder::attempts)
    /// - [`updated_at_unix_secs`](PostCallWebhookDeliveryBuilder::updated_at_unix_secs)
    pub fn build(self) -> Result<PostCallWebhookDelivery, BuildError> {
        Ok(PostCallWebhookDelivery {
            status: self.status.ok_or_else(|| BuildError::missing_field("status"))?,
            reason: self.reason,
            http_status_code: self.http_status_code,
            webhook_id: self.webhook_id,
            attempts: self.attempts.ok_or_else(|| BuildError::missing_field("attempts"))?,
            updated_at_unix_secs: self.updated_at_unix_secs.ok_or_else(|| BuildError::missing_field("updated_at_unix_secs"))?,
        })
    }
}
