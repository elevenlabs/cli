pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PaginatedResultTicketTagResponse {
    #[serde(default)]
    pub results: Vec<TicketTagResponse>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_cursor: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_more: Option<bool>,
}

impl PaginatedResultTicketTagResponse {
    pub fn builder() -> PaginatedResultTicketTagResponseBuilder {
        <PaginatedResultTicketTagResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PaginatedResultTicketTagResponseBuilder {
    results: Option<Vec<TicketTagResponse>>,
    next_cursor: Option<String>,
    has_more: Option<bool>,
}

impl PaginatedResultTicketTagResponseBuilder {
    pub fn results(mut self, value: Vec<TicketTagResponse>) -> Self {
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

    /// Consumes the builder and constructs a [`PaginatedResultTicketTagResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`results`](PaginatedResultTicketTagResponseBuilder::results)
    pub fn build(self) -> Result<PaginatedResultTicketTagResponse, BuildError> {
        Ok(PaginatedResultTicketTagResponse {
            results: self.results.ok_or_else(|| BuildError::missing_field("results"))?,
            next_cursor: self.next_cursor,
            has_more: self.has_more,
        })
    }
}
