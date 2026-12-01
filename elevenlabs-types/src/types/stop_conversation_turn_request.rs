pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct StopConversationTurnRequest {
    /// The turn to stop. If you omit it, the endpoint stops the latest turn of the conversation. Send it so that a late stop cannot stop a newer turn.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub turn_id: Option<String>,
}

impl StopConversationTurnRequest {
    pub fn builder() -> StopConversationTurnRequestBuilder {
        <StopConversationTurnRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct StopConversationTurnRequestBuilder {
    turn_id: Option<String>,
}

impl StopConversationTurnRequestBuilder {
    pub fn turn_id(mut self, value: impl Into<String>) -> Self {
        self.turn_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`StopConversationTurnRequest`].
    pub fn build(self) -> Result<StopConversationTurnRequest, BuildError> {
        Ok(StopConversationTurnRequest {
            turn_id: self.turn_id,
        })
    }
}
