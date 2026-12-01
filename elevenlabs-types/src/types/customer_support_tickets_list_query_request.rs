pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Query parameters for list
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CustomerSupportTicketsListQueryRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
    /// Used for fetching next page. Cursor is returned in the response.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub search: Option<String>,
    #[serde(default)]
    pub status: Vec<Option<TicketStatus>>,
    #[serde(default)]
    pub priority: Vec<Option<TicketPriority>>,
    #[serde(default)]
    pub sla_status: Vec<Option<TicketSlaStatus>>,
    #[serde(default)]
    pub deadline_status: Vec<Option<TicketDeadlineStatus>>,
    #[serde(default)]
    pub requester_user_id: Vec<Option<String>>,
    #[serde(default)]
    pub assignee_id: Vec<Option<String>>,
    /// Only return tickets with any of these tag IDs.
    #[serde(default)]
    pub tag_ids: Vec<Option<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unassigned: Option<bool>,
    /// The field to sort the results by
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort_by: Option<TicketSortBy>,
    /// The direction to sort the results
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort_direction: Option<SortDirection>,
}

impl CustomerSupportTicketsListQueryRequest {
    pub fn builder() -> CustomerSupportTicketsListQueryRequestBuilder {
        <CustomerSupportTicketsListQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CustomerSupportTicketsListQueryRequestBuilder {
    page_size: Option<i64>,
    cursor: Option<String>,
    search: Option<String>,
    status: Option<Vec<Option<TicketStatus>>>,
    priority: Option<Vec<Option<TicketPriority>>>,
    sla_status: Option<Vec<Option<TicketSlaStatus>>>,
    deadline_status: Option<Vec<Option<TicketDeadlineStatus>>>,
    requester_user_id: Option<Vec<Option<String>>>,
    assignee_id: Option<Vec<Option<String>>>,
    tag_ids: Option<Vec<Option<String>>>,
    unassigned: Option<bool>,
    sort_by: Option<TicketSortBy>,
    sort_direction: Option<SortDirection>,
}

impl CustomerSupportTicketsListQueryRequestBuilder {
    pub fn page_size(mut self, value: i64) -> Self {
        self.page_size = Some(value);
        self
    }

    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }

    pub fn search(mut self, value: impl Into<String>) -> Self {
        self.search = Some(value.into());
        self
    }

    pub fn status(mut self, value: Vec<Option<TicketStatus>>) -> Self {
        self.status = Some(value);
        self
    }

    pub fn priority(mut self, value: Vec<Option<TicketPriority>>) -> Self {
        self.priority = Some(value);
        self
    }

    pub fn sla_status(mut self, value: Vec<Option<TicketSlaStatus>>) -> Self {
        self.sla_status = Some(value);
        self
    }

    pub fn deadline_status(mut self, value: Vec<Option<TicketDeadlineStatus>>) -> Self {
        self.deadline_status = Some(value);
        self
    }

    pub fn requester_user_id(mut self, value: Vec<Option<String>>) -> Self {
        self.requester_user_id = Some(value);
        self
    }

    pub fn assignee_id(mut self, value: Vec<Option<String>>) -> Self {
        self.assignee_id = Some(value);
        self
    }

    pub fn tag_ids(mut self, value: Vec<Option<String>>) -> Self {
        self.tag_ids = Some(value);
        self
    }

    pub fn unassigned(mut self, value: bool) -> Self {
        self.unassigned = Some(value);
        self
    }

    pub fn sort_by(mut self, value: TicketSortBy) -> Self {
        self.sort_by = Some(value);
        self
    }

    pub fn sort_direction(mut self, value: SortDirection) -> Self {
        self.sort_direction = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CustomerSupportTicketsListQueryRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`status`](CustomerSupportTicketsListQueryRequestBuilder::status)
    /// - [`priority`](CustomerSupportTicketsListQueryRequestBuilder::priority)
    /// - [`sla_status`](CustomerSupportTicketsListQueryRequestBuilder::sla_status)
    /// - [`deadline_status`](CustomerSupportTicketsListQueryRequestBuilder::deadline_status)
    /// - [`requester_user_id`](CustomerSupportTicketsListQueryRequestBuilder::requester_user_id)
    /// - [`assignee_id`](CustomerSupportTicketsListQueryRequestBuilder::assignee_id)
    /// - [`tag_ids`](CustomerSupportTicketsListQueryRequestBuilder::tag_ids)
    pub fn build(self) -> Result<CustomerSupportTicketsListQueryRequest, BuildError> {
        Ok(CustomerSupportTicketsListQueryRequest {
            page_size: self.page_size,
            cursor: self.cursor,
            search: self.search,
            status: self.status.ok_or_else(|| BuildError::missing_field("status"))?,
            priority: self.priority.ok_or_else(|| BuildError::missing_field("priority"))?,
            sla_status: self.sla_status.ok_or_else(|| BuildError::missing_field("sla_status"))?,
            deadline_status: self.deadline_status.ok_or_else(|| BuildError::missing_field("deadline_status"))?,
            requester_user_id: self.requester_user_id.ok_or_else(|| BuildError::missing_field("requester_user_id"))?,
            assignee_id: self.assignee_id.ok_or_else(|| BuildError::missing_field("assignee_id"))?,
            tag_ids: self.tag_ids.ok_or_else(|| BuildError::missing_field("tag_ids"))?,
            unassigned: self.unassigned,
            sort_by: self.sort_by,
            sort_direction: self.sort_direction,
        })
    }
}

