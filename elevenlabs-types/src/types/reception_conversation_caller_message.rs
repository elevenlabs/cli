pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ReceptionConversationCallerMessage {
    #[serde(default)]
    pub message_id: String,
    #[serde(default)]
    pub body: String,
    #[serde(default)]
    pub from_name: String,
    #[serde(default)]
    pub from_phone: String,
    #[serde(default)]
    pub phone_verified: bool,
    /// What kind of message this is, e.g. Job request.
    #[serde(default)]
    pub label: String,
    pub priority: PriorityIntent,
    #[serde(default)]
    pub created_at_unix: i64,
}

impl ReceptionConversationCallerMessage {
    pub fn builder() -> ReceptionConversationCallerMessageBuilder {
        <ReceptionConversationCallerMessageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ReceptionConversationCallerMessageBuilder {
    message_id: Option<String>,
    body: Option<String>,
    from_name: Option<String>,
    from_phone: Option<String>,
    phone_verified: Option<bool>,
    label: Option<String>,
    priority: Option<PriorityIntent>,
    created_at_unix: Option<i64>,
}

impl ReceptionConversationCallerMessageBuilder {
    pub fn message_id(mut self, value: impl Into<String>) -> Self {
        self.message_id = Some(value.into());
        self
    }

    pub fn body(mut self, value: impl Into<String>) -> Self {
        self.body = Some(value.into());
        self
    }

    pub fn from_name(mut self, value: impl Into<String>) -> Self {
        self.from_name = Some(value.into());
        self
    }

    pub fn from_phone(mut self, value: impl Into<String>) -> Self {
        self.from_phone = Some(value.into());
        self
    }

    pub fn phone_verified(mut self, value: bool) -> Self {
        self.phone_verified = Some(value);
        self
    }

    pub fn label(mut self, value: impl Into<String>) -> Self {
        self.label = Some(value.into());
        self
    }

    pub fn priority(mut self, value: PriorityIntent) -> Self {
        self.priority = Some(value);
        self
    }

    pub fn created_at_unix(mut self, value: i64) -> Self {
        self.created_at_unix = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ReceptionConversationCallerMessage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`message_id`](ReceptionConversationCallerMessageBuilder::message_id)
    /// - [`body`](ReceptionConversationCallerMessageBuilder::body)
    /// - [`from_name`](ReceptionConversationCallerMessageBuilder::from_name)
    /// - [`from_phone`](ReceptionConversationCallerMessageBuilder::from_phone)
    /// - [`phone_verified`](ReceptionConversationCallerMessageBuilder::phone_verified)
    /// - [`label`](ReceptionConversationCallerMessageBuilder::label)
    /// - [`priority`](ReceptionConversationCallerMessageBuilder::priority)
    /// - [`created_at_unix`](ReceptionConversationCallerMessageBuilder::created_at_unix)
    pub fn build(self) -> Result<ReceptionConversationCallerMessage, BuildError> {
        Ok(ReceptionConversationCallerMessage {
            message_id: self.message_id.ok_or_else(|| BuildError::missing_field("message_id"))?,
            body: self.body.ok_or_else(|| BuildError::missing_field("body"))?,
            from_name: self.from_name.ok_or_else(|| BuildError::missing_field("from_name"))?,
            from_phone: self.from_phone.ok_or_else(|| BuildError::missing_field("from_phone"))?,
            phone_verified: self.phone_verified.ok_or_else(|| BuildError::missing_field("phone_verified"))?,
            label: self.label.ok_or_else(|| BuildError::missing_field("label"))?,
            priority: self.priority.ok_or_else(|| BuildError::missing_field("priority"))?,
            created_at_unix: self.created_at_unix.ok_or_else(|| BuildError::missing_field("created_at_unix"))?,
        })
    }
}
