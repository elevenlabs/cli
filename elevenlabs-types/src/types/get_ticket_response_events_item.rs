pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum GetTicketResponseEventsItem {
        #[serde(rename = "assignee_changed")]
        #[non_exhaustive]
        AssigneeChanged {
            #[serde(default)]
            id: String,
            visibility: TicketEventVisibility,
            author: TicketAssigneeChangedEventResponseAuthor,
            #[serde(default)]
            created_at_unix_secs: i64,
            #[serde(skip_serializing_if = "Option::is_none")]
            before: Option<TicketAssigneeChangedEventResponseBefore>,
            #[serde(skip_serializing_if = "Option::is_none")]
            after: Option<TicketAssigneeChangedEventResponseAfter>,
        },

        #[serde(rename = "deadline_changed")]
        #[non_exhaustive]
        DeadlineChanged {
            #[serde(default)]
            id: String,
            visibility: TicketEventVisibility,
            author: TicketDeadlineChangedEventResponseAuthor,
            #[serde(default)]
            created_at_unix_secs: i64,
            #[serde(skip_serializing_if = "Option::is_none")]
            before: Option<i64>,
            #[serde(skip_serializing_if = "Option::is_none")]
            after: Option<i64>,
        },

        #[serde(rename = "message")]
        #[non_exhaustive]
        Message {
            #[serde(flatten)]
            data: TicketMessageEventResponse,
        },

        #[serde(rename = "priority_changed")]
        #[non_exhaustive]
        PriorityChanged {
            #[serde(default)]
            id: String,
            visibility: TicketEventVisibility,
            author: TicketPriorityChangedEventResponseAuthor,
            #[serde(default)]
            created_at_unix_secs: i64,
            #[serde(skip_serializing_if = "Option::is_none")]
            before: Option<TicketPriority>,
            #[serde(skip_serializing_if = "Option::is_none")]
            after: Option<TicketPriority>,
        },

        #[serde(rename = "secondary_assignee_changed")]
        #[non_exhaustive]
        SecondaryAssigneeChanged {
            #[serde(default)]
            id: String,
            visibility: TicketEventVisibility,
            author: TicketSecondaryAssigneeChangedEventResponseAuthor,
            #[serde(default)]
            created_at_unix_secs: i64,
            #[serde(skip_serializing_if = "Option::is_none")]
            before: Option<TicketSecondaryAssigneeChangedEventResponseBefore>,
            #[serde(skip_serializing_if = "Option::is_none")]
            after: Option<TicketSecondaryAssigneeChangedEventResponseAfter>,
        },

        #[serde(rename = "status_changed")]
        #[non_exhaustive]
        StatusChanged {
            #[serde(default)]
            id: String,
            visibility: TicketEventVisibility,
            author: TicketStatusChangedEventResponseAuthor,
            #[serde(default)]
            created_at_unix_secs: i64,
            before: TicketStatus,
            after: TicketStatus,
        },

        #[serde(rename = "subject_changed")]
        #[non_exhaustive]
        SubjectChanged {
            #[serde(default)]
            id: String,
            visibility: TicketEventVisibility,
            author: TicketSubjectChangedEventResponseAuthor,
            #[serde(default)]
            created_at_unix_secs: i64,
            #[serde(default)]
            before: String,
            #[serde(default)]
            after: String,
        },

        #[serde(rename = "subscribers_changed")]
        #[non_exhaustive]
        SubscribersChanged {
            #[serde(default)]
            id: String,
            visibility: TicketEventVisibility,
            author: TicketSubscribersChangedEventResponseAuthor,
            #[serde(default)]
            created_at_unix_secs: i64,
            #[serde(default)]
            before: Vec<TicketSubscriberResponse>,
            #[serde(default)]
            after: Vec<TicketSubscriberResponse>,
        },

        #[serde(rename = "tag_ids_changed")]
        #[non_exhaustive]
        TagIdsChanged {
            #[serde(default)]
            id: String,
            visibility: TicketEventVisibility,
            author: TicketTagIdsChangedEventResponseAuthor,
            #[serde(default)]
            created_at_unix_secs: i64,
            #[serde(default)]
            before: Vec<String>,
            #[serde(default)]
            after: Vec<String>,
        },

        #[serde(rename = "ticket_archived")]
        #[non_exhaustive]
        TicketArchived {
            #[serde(default)]
            id: String,
            visibility: TicketEventVisibility,
            author: TicketArchivedEventResponseAuthor,
            #[serde(default)]
            created_at_unix_secs: i64,
        },

        #[serde(rename = "ticket_created")]
        #[non_exhaustive]
        TicketCreated {
            #[serde(default)]
            id: String,
            visibility: TicketEventVisibility,
            author: TicketCreatedEventResponseAuthor,
            #[serde(default)]
            created_at_unix_secs: i64,
            #[serde(skip_serializing_if = "Option::is_none")]
            priority: Option<TicketPriority>,
        },

        #[serde(rename = "ticket_deleted")]
        #[non_exhaustive]
        TicketDeleted {
            #[serde(default)]
            id: String,
            visibility: TicketEventVisibility,
            author: TicketDeletedEventResponseAuthor,
            #[serde(default)]
            created_at_unix_secs: i64,
        },

        /// Catch-all variant for unrecognized discriminant values.
        /// If the server sends a discriminant not recognized by the current SDK
        /// version, the raw payload is captured here so callers can still inspect it.
        #[serde(untagged)]
        __Unknown(serde_json::Value),
}

impl GetTicketResponseEventsItem {
    pub fn assignee_changed(id: String, visibility: TicketEventVisibility, author: TicketAssigneeChangedEventResponseAuthor, created_at_unix_secs: i64) -> Self {
        Self::AssigneeChanged { id, visibility, author, created_at_unix_secs, before: None, after: None }
    }

    pub fn deadline_changed(id: String, visibility: TicketEventVisibility, author: TicketDeadlineChangedEventResponseAuthor, created_at_unix_secs: i64) -> Self {
        Self::DeadlineChanged { id, visibility, author, created_at_unix_secs, before: None, after: None }
    }

    pub fn message(data: TicketMessageEventResponse) -> Self {
        Self::Message { data }
    }

    pub fn priority_changed(id: String, visibility: TicketEventVisibility, author: TicketPriorityChangedEventResponseAuthor, created_at_unix_secs: i64) -> Self {
        Self::PriorityChanged { id, visibility, author, created_at_unix_secs, before: None, after: None }
    }

    pub fn secondary_assignee_changed(id: String, visibility: TicketEventVisibility, author: TicketSecondaryAssigneeChangedEventResponseAuthor, created_at_unix_secs: i64) -> Self {
        Self::SecondaryAssigneeChanged { id, visibility, author, created_at_unix_secs, before: None, after: None }
    }

    pub fn status_changed(id: String, visibility: TicketEventVisibility, author: TicketStatusChangedEventResponseAuthor, created_at_unix_secs: i64, before: TicketStatus, after: TicketStatus) -> Self {
        Self::StatusChanged { id, visibility, author, created_at_unix_secs, before, after }
    }

    pub fn subject_changed(id: String, visibility: TicketEventVisibility, author: TicketSubjectChangedEventResponseAuthor, created_at_unix_secs: i64, before: String, after: String) -> Self {
        Self::SubjectChanged { id, visibility, author, created_at_unix_secs, before, after }
    }

    pub fn subscribers_changed(id: String, visibility: TicketEventVisibility, author: TicketSubscribersChangedEventResponseAuthor, created_at_unix_secs: i64, before: Vec<TicketSubscriberResponse>, after: Vec<TicketSubscriberResponse>) -> Self {
        Self::SubscribersChanged { id, visibility, author, created_at_unix_secs, before, after }
    }

    pub fn tag_ids_changed(id: String, visibility: TicketEventVisibility, author: TicketTagIdsChangedEventResponseAuthor, created_at_unix_secs: i64, before: Vec<String>, after: Vec<String>) -> Self {
        Self::TagIdsChanged { id, visibility, author, created_at_unix_secs, before, after }
    }

    pub fn ticket_archived(id: String, visibility: TicketEventVisibility, author: TicketArchivedEventResponseAuthor, created_at_unix_secs: i64) -> Self {
        Self::TicketArchived { id, visibility, author, created_at_unix_secs }
    }

    pub fn ticket_created(id: String, visibility: TicketEventVisibility, author: TicketCreatedEventResponseAuthor, created_at_unix_secs: i64) -> Self {
        Self::TicketCreated { id, visibility, author, created_at_unix_secs, priority: None }
    }

    pub fn ticket_deleted(id: String, visibility: TicketEventVisibility, author: TicketDeletedEventResponseAuthor, created_at_unix_secs: i64) -> Self {
        Self::TicketDeleted { id, visibility, author, created_at_unix_secs }
    }

    pub fn assignee_changed_with_before(id: String, visibility: TicketEventVisibility, author: TicketAssigneeChangedEventResponseAuthor, created_at_unix_secs: i64, before: TicketAssigneeChangedEventResponseBefore, after: Option<TicketAssigneeChangedEventResponseAfter>) -> Self {
        Self::AssigneeChanged { id, visibility, author, created_at_unix_secs, before: Some(before), after }
    }

    pub fn assignee_changed_with_after(id: String, visibility: TicketEventVisibility, author: TicketAssigneeChangedEventResponseAuthor, created_at_unix_secs: i64, before: Option<TicketAssigneeChangedEventResponseBefore>, after: TicketAssigneeChangedEventResponseAfter) -> Self {
        Self::AssigneeChanged { id, visibility, author, created_at_unix_secs, before, after: Some(after) }
    }

    pub fn deadline_changed_with_before(id: String, visibility: TicketEventVisibility, author: TicketDeadlineChangedEventResponseAuthor, created_at_unix_secs: i64, before: i64, after: Option<i64>) -> Self {
        Self::DeadlineChanged { id, visibility, author, created_at_unix_secs, before: Some(before), after }
    }

    pub fn deadline_changed_with_after(id: String, visibility: TicketEventVisibility, author: TicketDeadlineChangedEventResponseAuthor, created_at_unix_secs: i64, before: Option<i64>, after: i64) -> Self {
        Self::DeadlineChanged { id, visibility, author, created_at_unix_secs, before, after: Some(after) }
    }

    pub fn priority_changed_with_before(id: String, visibility: TicketEventVisibility, author: TicketPriorityChangedEventResponseAuthor, created_at_unix_secs: i64, before: TicketPriority, after: Option<TicketPriority>) -> Self {
        Self::PriorityChanged { id, visibility, author, created_at_unix_secs, before: Some(before), after }
    }

    pub fn priority_changed_with_after(id: String, visibility: TicketEventVisibility, author: TicketPriorityChangedEventResponseAuthor, created_at_unix_secs: i64, before: Option<TicketPriority>, after: TicketPriority) -> Self {
        Self::PriorityChanged { id, visibility, author, created_at_unix_secs, before, after: Some(after) }
    }

    pub fn secondary_assignee_changed_with_before(id: String, visibility: TicketEventVisibility, author: TicketSecondaryAssigneeChangedEventResponseAuthor, created_at_unix_secs: i64, before: TicketSecondaryAssigneeChangedEventResponseBefore, after: Option<TicketSecondaryAssigneeChangedEventResponseAfter>) -> Self {
        Self::SecondaryAssigneeChanged { id, visibility, author, created_at_unix_secs, before: Some(before), after }
    }

    pub fn secondary_assignee_changed_with_after(id: String, visibility: TicketEventVisibility, author: TicketSecondaryAssigneeChangedEventResponseAuthor, created_at_unix_secs: i64, before: Option<TicketSecondaryAssigneeChangedEventResponseBefore>, after: TicketSecondaryAssigneeChangedEventResponseAfter) -> Self {
        Self::SecondaryAssigneeChanged { id, visibility, author, created_at_unix_secs, before, after: Some(after) }
    }

    pub fn ticket_created_with_priority(id: String, visibility: TicketEventVisibility, author: TicketCreatedEventResponseAuthor, created_at_unix_secs: i64, priority: TicketPriority) -> Self {
        Self::TicketCreated { id, visibility, author, created_at_unix_secs, priority: Some(priority) }
    }

    pub fn unknown(value: serde_json::Value) -> Self {
        Self::__Unknown(value)
    }
}
