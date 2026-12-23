pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Query parameters for list
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ReceptionConversationsListQueryRequest {
    /// Only this receptionist's conversations
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agent_id: Option<String>,
    /// Pagination cursor from previous response
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// Number of conversations per page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
    /// Only conversations that started after this Unix time
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_start_after_unix: Option<i64>,
    /// Only conversations that started before this Unix time
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_start_before_unix: Option<i64>,
}

impl ReceptionConversationsListQueryRequest {
    pub fn builder() -> ReceptionConversationsListQueryRequestBuilder {
        <ReceptionConversationsListQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ReceptionConversationsListQueryRequestBuilder {
    agent_id: Option<String>,
    cursor: Option<String>,
    page_size: Option<i64>,
    call_start_after_unix: Option<i64>,
    call_start_before_unix: Option<i64>,
}

impl ReceptionConversationsListQueryRequestBuilder {
    pub fn agent_id(mut self, value: impl Into<String>) -> Self {
        self.agent_id = Some(value.into());
        self
    }

    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }

    pub fn page_size(mut self, value: i64) -> Self {
        self.page_size = Some(value);
        self
    }

    pub fn call_start_after_unix(mut self, value: i64) -> Self {
        self.call_start_after_unix = Some(value);
        self
    }

    pub fn call_start_before_unix(mut self, value: i64) -> Self {
        self.call_start_before_unix = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ReceptionConversationsListQueryRequest`].
    pub fn build(self) -> Result<ReceptionConversationsListQueryRequest, BuildError> {
        Ok(ReceptionConversationsListQueryRequest {
            agent_id: self.agent_id,
            cursor: self.cursor,
            page_size: self.page_size,
            call_start_after_unix: self.call_start_after_unix,
            call_start_before_unix: self.call_start_before_unix,
        })
    }
}

