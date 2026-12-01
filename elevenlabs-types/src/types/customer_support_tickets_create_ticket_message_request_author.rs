pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum CreateTicketMessageRequestAuthor {
        #[serde(rename = "human_agent")]
        #[non_exhaustive]
        HumanAgent {
            #[serde(flatten)]
            data: TicketHumanAgentAuthorRequest,
        },

        #[serde(rename = "requester")]
        #[non_exhaustive]
        Requester {
            #[serde(flatten)]
            data: TicketRequesterAuthorRequest,
        },

        /// Catch-all variant for unrecognized discriminant values.
        /// If the server sends a discriminant not recognized by the current SDK
        /// version, the raw payload is captured here so callers can still inspect it.
        #[serde(untagged)]
        __Unknown(serde_json::Value),
}

impl CreateTicketMessageRequestAuthor {
    pub fn human_agent(data: TicketHumanAgentAuthorRequest) -> Self {
        Self::HumanAgent { data }
    }

    pub fn requester(data: TicketRequesterAuthorRequest) -> Self {
        Self::Requester { data }
    }

    pub fn unknown(value: serde_json::Value) -> Self {
        Self::__Unknown(value)
    }
}
