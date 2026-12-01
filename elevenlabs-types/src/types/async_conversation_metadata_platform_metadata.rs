pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "conversation_initiation_source")]
#[non_exhaustive]
pub enum AsyncConversationMetadataPlatformMetadata {
        #[serde(rename = "plain_integration")]
        #[non_exhaustive]
        PlainIntegration {
            #[serde(default)]
            thread_id: String,
            #[serde(default)]
            workspace_id: String,
        },

        #[serde(rename = "slack_integration")]
        #[non_exhaustive]
        SlackIntegration {
            #[serde(default)]
            channel_id: String,
            #[serde(default)]
            thread_ts: String,
            #[serde(default)]
            slack_user_id: String,
            #[serde(default)]
            team_id: String,
            #[serde(default)]
            trigger_message_ts: String,
            #[serde(skip_serializing_if = "Option::is_none")]
            channel_type: Option<String>,
        },

        #[serde(rename = "zendesk_integration")]
        #[non_exhaustive]
        ZendeskIntegration {
            #[serde(default)]
            ticket_id: String,
        },

        /// Catch-all variant for unrecognized discriminant values.
        /// If the server sends a discriminant not recognized by the current SDK
        /// version, the raw payload is captured here so callers can still inspect it.
        #[serde(untagged)]
        __Unknown(serde_json::Value),
}

impl AsyncConversationMetadataPlatformMetadata {
    pub fn plain_integration(thread_id: String, workspace_id: String) -> Self {
        Self::PlainIntegration { thread_id, workspace_id }
    }

    pub fn slack_integration(channel_id: String, thread_ts: String, slack_user_id: String, team_id: String, trigger_message_ts: String) -> Self {
        Self::SlackIntegration { channel_id, thread_ts, slack_user_id, team_id, trigger_message_ts, channel_type: None }
    }

    pub fn zendesk_integration(ticket_id: String) -> Self {
        Self::ZendeskIntegration { ticket_id }
    }

    pub fn slack_integration_with_channel_type(channel_id: String, thread_ts: String, slack_user_id: String, team_id: String, trigger_message_ts: String, channel_type: String) -> Self {
        Self::SlackIntegration { channel_id, thread_ts, slack_user_id, team_id, trigger_message_ts, channel_type: Some(channel_type) }
    }

    pub fn unknown(value: serde_json::Value) -> Self {
        Self::__Unknown(value)
    }
}
