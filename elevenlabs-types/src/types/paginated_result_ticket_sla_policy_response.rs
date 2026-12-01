pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PaginatedResultTicketSlaPolicyResponse {
    #[serde(default)]
    pub results: Vec<TicketSlaPolicyResponse>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_cursor: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_more: Option<bool>,
}

impl PaginatedResultTicketSlaPolicyResponse {
    pub fn builder() -> PaginatedResultTicketSlaPolicyResponseBuilder {
        <PaginatedResultTicketSlaPolicyResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PaginatedResultTicketSlaPolicyResponseBuilder {
    results: Option<Vec<TicketSlaPolicyResponse>>,
    next_cursor: Option<String>,
    has_more: Option<bool>,
}

impl PaginatedResultTicketSlaPolicyResponseBuilder {
    pub fn results(mut self, value: Vec<TicketSlaPolicyResponse>) -> Self {
        self.results = Some(value);
        self
    }

    pub fn next_cursor(mut self, value: impl Into<String>) -> Self {
        self.next_cursor = Some(value.into());
        self
    }

    pub fn has_more(mut self, value: bool) -> Self {
        self.has_more = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PaginatedResultTicketSlaPolicyResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`results`](PaginatedResultTicketSlaPolicyResponseBuilder::results)
    pub fn build(self) -> Result<PaginatedResultTicketSlaPolicyResponse, BuildError> {
        Ok(PaginatedResultTicketSlaPolicyResponse {
            results: self.results.ok_or_else(|| BuildError::missing_field("results"))?,
            next_cursor: self.next_cursor,
            has_more: self.has_more,
        })
    }
}
