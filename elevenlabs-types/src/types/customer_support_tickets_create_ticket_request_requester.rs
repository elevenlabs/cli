pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum CreateTicketRequestRequester {
        #[serde(rename = "email")]
        #[non_exhaustive]
        Email {
            #[serde(default)]
            value: String,
            #[serde(skip_serializing_if = "Option::is_none")]
            full_name: Option<String>,
        },

        #[serde(rename = "slack")]
        #[non_exhaustive]
        Slack {
            #[serde(default)]
            team_id: String,
            #[serde(default)]
            user_id: String,
            #[serde(skip_serializing_if = "Option::is_none")]
            full_name: Option<String>,
        },

        #[serde(rename = "user_id")]
        #[non_exhaustive]
        UserId {
            #[serde(default)]
            value: String,
        },

        /// Catch-all variant for unrecognized discriminant values.
        /// If the server sends a discriminant not recognized by the current SDK
        /// version, the raw payload is captured here so callers can still inspect it.
        #[serde(untagged)]
        __Unknown(serde_json::Value),
}

impl CreateTicketRequestRequester {
    pub fn email(value: String) -> Self {
        Self::Email { value, full_name: None }
    }

    pub fn slack(team_id: String, user_id: String) -> Self {
        Self::Slack { team_id, user_id, full_name: None }
    }

    pub fn user_id(value: String) -> Self {
        Self::UserId { value }
    }

    pub fn email_with_full_name(value: String, full_name: String) -> Self {
        Self::Email { value, full_name: Some(full_name) }
    }

    pub fn slack_with_full_name(team_id: String, user_id: String, full_name: String) -> Self {
        Self::Slack { team_id, user_id, full_name: Some(full_name) }
    }

    pub fn unknown(value: serde_json::Value) -> Self {
        Self::__Unknown(value)
    }
}
