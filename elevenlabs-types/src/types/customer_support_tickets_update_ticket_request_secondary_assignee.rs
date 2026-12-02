pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum UpdateTicketRequestSecondaryAssignee {
        #[serde(rename = "ai_agent")]
        #[non_exhaustive]
        AiAgent {
            #[serde(flatten)]
            data: TicketAiAgentAssigneeRequest,
        },

        #[serde(rename = "human_agent")]
        #[non_exhaustive]
        HumanAgent {
            #[serde(flatten)]
            data: TicketHumanAgentAssigneeRequest,
        },

        /// Catch-all variant for unrecognized discriminant values.
        /// If the server sends a discriminant not recognized by the current SDK
        /// version, the raw payload is captured here so callers can still inspect it.
        #[serde(untagged)]
        __Unknown(serde_json::Value),
}

impl UpdateTicketRequestSecondaryAssignee {
    pub fn ai_agent(data: TicketAiAgentAssigneeRequest) -> Self {
        Self::AiAgent { data }
    }

    pub fn human_agent(data: TicketHumanAgentAssigneeRequest) -> Self {
        Self::HumanAgent { data }
    }

    pub fn unknown(value: serde_json::Value) -> Self {
        Self::__Unknown(value)
    }
}
