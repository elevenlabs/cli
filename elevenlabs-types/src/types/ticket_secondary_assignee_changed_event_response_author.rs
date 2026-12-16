pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum TicketSecondaryAssigneeChangedEventResponseAuthor {
        #[serde(rename = "ai_agent")]
        #[non_exhaustive]
        AiAgent {
            #[serde(flatten)]
            data: TicketEventAiAgentAuthorResponse,
        },

        #[serde(rename = "human_agent")]
        #[non_exhaustive]
        HumanAgent {
            #[serde(flatten)]
            data: TicketEventHumanAgentAuthorResponse,
        },

        #[serde(rename = "requester")]
        #[non_exhaustive]
        Requester {
            #[serde(flatten)]
            data: TicketEventRequesterAuthorResponse,
        },

        #[serde(rename = "third_party")]
        #[non_exhaustive]
        ThirdParty {
            #[serde(flatten)]
            data: TicketEventThirdPartyAuthorResponse,
        },

        /// Catch-all variant for unrecognized discriminant values.
        /// If the server sends a discriminant not recognized by the current SDK
        /// version, the raw payload is captured here so callers can still inspect it.
        #[serde(untagged)]
        __Unknown(serde_json::Value),
}

impl TicketSecondaryAssigneeChangedEventResponseAuthor {
    pub fn ai_agent(data: TicketEventAiAgentAuthorResponse) -> Self {
        Self::AiAgent { data }
    }

    pub fn human_agent(data: TicketEventHumanAgentAuthorResponse) -> Self {
        Self::HumanAgent { data }
    }

    pub fn requester(data: TicketEventRequesterAuthorResponse) -> Self {
        Self::Requester { data }
    }

    pub fn third_party(data: TicketEventThirdPartyAuthorResponse) -> Self {
        Self::ThirdParty { data }
    }

    pub fn unknown(value: serde_json::Value) -> Self {
        Self::__Unknown(value)
    }
}
