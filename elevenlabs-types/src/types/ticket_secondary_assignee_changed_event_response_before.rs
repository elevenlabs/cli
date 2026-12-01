pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum TicketSecondaryAssigneeChangedEventResponseBefore {
        #[serde(rename = "ai_agent")]
        #[non_exhaustive]
        AiAgent {
            #[serde(flatten)]
            data: TicketAiAgentAssigneeResponse,
        },

        #[serde(rename = "human_agent")]
        #[non_exhaustive]
        HumanAgent {
            #[serde(flatten)]
            data: TicketHumanAgentAssigneeResponse,
        },

        /// Catch-all variant for unrecognized discriminant values.
        /// If the server sends a discriminant not recognized by the current SDK
        /// version, the raw payload is captured here so callers can still inspect it.
        #[serde(untagged)]
        __Unknown(serde_json::Value),
}

impl TicketSecondaryAssigneeChangedEventResponseBefore {
    pub fn ai_agent(data: TicketAiAgentAssigneeResponse) -> Self {
        Self::AiAgent { data }
    }

    pub fn human_agent(data: TicketHumanAgentAssigneeResponse) -> Self {
        Self::HumanAgent { data }
    }

    pub fn unknown(value: serde_json::Value) -> Self {
        Self::__Unknown(value)
    }
}
