use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct RequestersClient {
    pub http_client: HttpClient,
}

impl RequestersClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// List active Agents Users for the workspace as support requesters. Requires support read permission.
    ///
    /// # Arguments
    ///
    /// * `ids` - Only return requesters with these IDs.
    /// * `page_size` - Number of requesters to return.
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
    ///         .requesters
    ///         .list(
    ///             &CustomerSupportRequestersListQueryRequest {
    ///                 ids: vec![Some("ids".to_string())],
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
        request: &CustomerSupportRequestersListQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<PaginatedResultTicketRequesterResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v1/support/requesters",
                None,
                QueryBuilder::new()
                    .string_array("ids", request.ids.clone())
                    .int("page_size", request.page_size.clone())
                    .string("cursor", request.cursor.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Import the members of a connected Slack workspace as support requesters. Requires support write permission.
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
    ///         .requesters
    ///         .sync_slack(
    ///             &SyncSlackRequestersRequest {
    ///                 integration_connection_id: "integration_connection_id".to_string(),
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn sync_slack(
        &self,
        request: &SyncSlackRequestersRequest,
        options: Option<RequestOptions>,
    ) -> Result<SyncSlackRequestersResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v1/support/requesters/sync/slack",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }
}
