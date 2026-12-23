use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct UsageClient2 {
    pub http_client: HttpClient,
}

impl UsageClient2 {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Usage per channel over the window for each workspace attributed to the caller's reseller, with cursor-based pagination; a workspace with no usage has empty totals. On an enterprise contract usage counts by when it was recorded, the same windows ElevenLabs bills from; otherwise by when the conversation started
    ///
    /// # Arguments
    ///
    /// * `start_unix` - Start of the usage window, inclusive
    /// * `end_unix` - End of the usage window, exclusive
    /// * `cursor` - Pagination cursor from previous response
    /// * `page_size` - Number of workspaces per page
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
    ///         .reception
    ///         .workspaces
    ///         .usage
    ///         .list(
    ///             &ReceptionWorkspacesUsageListQueryRequest {
    ///                 start_unix: 1,
    ///                 end_unix: 1,
    ///                 cursor: Some("cursor".to_string()),
    ///                 page_size: Some(1),
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn list(
        &self,
        request: &ReceptionWorkspacesUsageListQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<ResellerWorkspacesUsageResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v1/reception/reseller/workspaces/usage",
                None,
                QueryBuilder::new()
                    .int("start_unix", request.start_unix.clone())
                    .int("end_unix", request.end_unix.clone())
                    .string("cursor", request.cursor.clone())
                    .int("page_size", request.page_size.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Usage per channel for one workspace over the window
    ///
    /// # Arguments
    ///
    /// * `workspace_id` - ID of the customer workspace. Returned when you provision one; list them with `GET /v1/reception/reseller/workspaces`.
    /// * `start_unix` - Start of the usage window, inclusive
    /// * `end_unix` - End of the usage window, exclusive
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
    ///         .reception
    ///         .workspaces
    ///         .usage
    ///         .get(
    ///             &"3f2c9a7e1b4d4c8e9a6f0b2d5e7c1a93".to_string(),
    ///             &ReceptionWorkspacesUsageGetQueryRequest {
    ///                 start_unix: 1,
    ///                 end_unix: 1,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn get(
        &self,
        workspace_id: &str,
        request: &ReceptionWorkspacesUsageGetQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<ResellerWorkspaceUsage, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v1/reception/reseller/workspaces/{}/usage", workspace_id),
                None,
                QueryBuilder::new()
                    .int("start_unix", request.start_unix.clone())
                    .int("end_unix", request.end_unix.clone())
                    .build(),
                options,
            )
            .await
    }
}
