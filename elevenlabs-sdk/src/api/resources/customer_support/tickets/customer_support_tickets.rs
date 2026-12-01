use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct TicketsClient {
    pub http_client: HttpClient,
}

impl TicketsClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// List tickets
    ///
    /// # Arguments
    ///
    /// * `cursor` - Used for fetching next page. Cursor is returned in the response.
    /// * `tag_ids` - Only return tickets with any of these tag IDs.
    /// * `sort_by` - The field to sort the results by
    /// * `sort_direction` - The direction to sort the results
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use elevenlabs_sdk::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         ..Default::default()
    ///     };
    ///     let client = ElevenlabsClient::new(config).expect("Failed to build client");
    ///     client
    ///         .customer_support
    ///         .tickets
    ///         .list(
    ///             &CustomerSupportTicketsListQueryRequest {
    ///                 page_size: Some(1),
    ///                 cursor: Some("cursor".to_string()),
    ///                 search: Some("search".to_string()),
    ///                 status: vec![Some(TicketStatus::Open)],
    ///                 priority: vec![Some(TicketPriority::Low)],
    ///                 sla_status: vec![Some(TicketSlaStatus::Overdue)],
    ///                 deadline_status: vec![Some(TicketDeadlineStatus::Overdue)],
    ///                 requester_user_id: vec![Some("requester_user_id".to_string())],
    ///                 assignee_id: vec![Some("assignee_id".to_string())],
    ///                 tag_ids: vec![Some("tag_ids".to_string())],
    ///                 unassigned: Some(true),
    ///                 sort_by: Some(TicketSortBy("updated_at".to_string())),
    ///                 sort_direction: Some(SortDirection::Asc),
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn list(
        &self,
        request: &CustomerSupportTicketsListQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<PaginatedResultTicketListItemResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v1/support/tickets",
                None,
                QueryBuilder::new()
                    .int("page_size", request.page_size.clone())
                    .string("cursor", request.cursor.clone())
                    .string("search", request.search.clone())
                    .serialize_array("status", request.status.clone())
                    .serialize_array("priority", request.priority.clone())
                    .serialize_array("sla_status", request.sla_status.clone())
                    .serialize_array("deadline_status", request.deadline_status.clone())
                    .string_array("requester_user_id", request.requester_user_id.clone())
                    .string_array("assignee_id", request.assignee_id.clone())
                    .string_array("tag_ids", request.tag_ids.clone())
                    .bool("unassigned", request.unassigned.clone())
                    .serialize("sort_by", request.sort_by.clone())
                    .serialize("sort_direction", request.sort_direction.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Create ticket
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use elevenlabs_sdk::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         ..Default::default()
    ///     };
    ///     let client = ElevenlabsClient::new(config).expect("Failed to build client");
    ///     client
    ///         .customer_support
    ///         .tickets
    ///         .create(
    ///             &CreateTicketRequest {
    ///                 requester: CreateTicketRequestRequester::Email {
    ///                     data: TicketRequesterByEmailRequest {
    ///                         value: "value".to_string(),
    ///                         ..Default::default()
    ///                     },
    ///                 },
    ///                 author: CreateTicketRequestAuthor::human_agent(),
    ///                 subject: "subject".to_string(),
    ///                 description: None,
    ///                 priority: None,
    ///                 deadline_at_unix_secs: None,
    ///                 tag_ids: None,
    ///                 assignee: None,
    ///                 secondary_assignee: None,
    ///                 subscribers: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn create(
        &self,
        request: &CreateTicketRequest,
        options: Option<RequestOptions>,
    ) -> Result<GetTicketResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v1/support/tickets",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Create ticket message
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use elevenlabs_sdk::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         ..Default::default()
    ///     };
    ///     let client = ElevenlabsClient::new(config).expect("Failed to build client");
    ///     client
    ///         .customer_support
    ///         .tickets
    ///         .create_message(
    ///             &"ticket_id".to_string(),
    ///             &CreateTicketMessageRequest {
    ///                 author: CreateTicketMessageRequestAuthor::human_agent(),
    ///                 body: "body".to_string(),
    ///                 visibility: TicketEventVisibility::Public,
    ///                 status: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn create_message(
        &self,
        ticket_id: &str,
        request: &CreateTicketMessageRequest,
        options: Option<RequestOptions>,
    ) -> Result<CreateTicketMessageResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("v1/support/tickets/{}/messages", ticket_id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Get ticket
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use elevenlabs_sdk::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         ..Default::default()
    ///     };
    ///     let client = ElevenlabsClient::new(config).expect("Failed to build client");
    ///     client
    ///         .customer_support
    ///         .tickets
    ///         .get(&"ticket_id".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn get(
        &self,
        ticket_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<GetTicketResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v1/support/tickets/{}", ticket_id),
                None,
                None,
                options,
            )
            .await
    }

    /// Delete ticket
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// Empty response
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use elevenlabs_sdk::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         ..Default::default()
    ///     };
    ///     let client = ElevenlabsClient::new(config).expect("Failed to build client");
    ///     client
    ///         .customer_support
    ///         .tickets
    ///         .delete(&"ticket_id".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn delete(
        &self,
        ticket_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<(), ApiError> {
        self.http_client
            .execute_request(
                Method::DELETE,
                &format!("v1/support/tickets/{}", ticket_id),
                None,
                None,
                options,
            )
            .await
    }

    /// Update ticket
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use elevenlabs_sdk::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         ..Default::default()
    ///     };
    ///     let client = ElevenlabsClient::new(config).expect("Failed to build client");
    ///     client
    ///         .customer_support
    ///         .tickets
    ///         .update(
    ///             &"ticket_id".to_string(),
    ///             &UpdateTicketRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn update(
        &self,
        ticket_id: &str,
        request: &UpdateTicketRequest,
        options: Option<RequestOptions>,
    ) -> Result<GetTicketResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::PATCH,
                &format!("v1/support/tickets/{}", ticket_id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }
}
