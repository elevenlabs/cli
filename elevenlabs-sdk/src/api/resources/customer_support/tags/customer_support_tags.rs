use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct TagsClient2 {
    pub http_client: HttpClient,
}

impl TagsClient2 {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// List active ticket tags for the workspace, newest first. Requires support read permission.
    ///
    /// # Arguments
    ///
    /// * `ids` - Only return ticket tags with these IDs.
    /// * `include_archived` - Whether to include archived ticket tags.
    /// * `page_size` - Number of ticket tags to return.
    /// * `cursor` - Used for fetching next page. Cursor is returned in the response.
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
    ///         .tags
    ///         .list(
    ///             &CustomerSupportTagsListQueryRequest {
    ///                 ids: vec![Some("ids".to_string())],
    ///                 include_archived: Some(true),
    ///                 page_size: Some(1),
    ///                 cursor: Some("cursor".to_string()),
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn list(
        &self,
        request: &CustomerSupportTagsListQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<PaginatedResultTicketTagResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v1/support/tags",
                None,
                QueryBuilder::new()
                    .string_array("ids", request.ids.clone())
                    .bool("include_archived", request.include_archived.clone())
                    .int("page_size", request.page_size.clone())
                    .string("cursor", request.cursor.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Create a ticket tag for the workspace. Requires support write permission.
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
    ///         .tags
    ///         .create(
    ///             &CreateTicketTagRequest {
    ///                 name: "name".to_string(),
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn create(
        &self,
        request: &CreateTicketTagRequest,
        options: Option<RequestOptions>,
    ) -> Result<TicketTagResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v1/support/tags",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Update a ticket tag. Requires support write permission.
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
    ///         .tags
    ///         .update(
    ///             &"tag_id".to_string(),
    ///             &UpdateTicketTagRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn update(
        &self,
        tag_id: &str,
        request: &UpdateTicketTagRequest,
        options: Option<RequestOptions>,
    ) -> Result<TicketTagResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::PATCH,
                &format!("v1/support/tags/{}", tag_id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }
}
