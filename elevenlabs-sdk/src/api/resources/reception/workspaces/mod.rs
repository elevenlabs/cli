use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub mod usage;
pub use usage::UsageClient2;
pub mod billing_periods;
pub use billing_periods::BillingPeriodsClient;
pub mod team;
pub use team::TeamClient2;
pub struct WorkspacesClient {
    pub http_client: HttpClient,
    pub usage: UsageClient2,
    pub billing_periods: BillingPeriodsClient,
    pub team: TeamClient2,
}

impl WorkspacesClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
            usage: UsageClient2::new(config.clone())?,
            billing_periods: BillingPeriodsClient::new(config.clone())?,
            team: TeamClient2::new(config.clone())?,
        })
    }

    /// List workspaces attributed to the caller's reseller, with cursor-based pagination
    ///
    /// # Arguments
    ///
    /// * `cursor` - Pagination cursor from previous response
    /// * `page_size` - Number of workspaces per page
    /// * `search` - Case-insensitive substring of the business name
    /// * `sort` - Order of the workspaces, newest first by default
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
    ///         .list(
    ///             &ReceptionWorkspacesListQueryRequest {
    ///                 cursor: Some("cursor".to_string()),
    ///                 page_size: Some(1),
    ///                 search: Some("search".to_string()),
    ///                 sort: Some(ResellerWorkspaceSort::Newest),
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn list(
        &self,
        request: &ReceptionWorkspacesListQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<ResellerWorkspacesResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v1/reception/reseller/workspaces",
                None,
                QueryBuilder::new()
                    .string("cursor", request.cursor.clone())
                    .int("page_size", request.page_size.clone())
                    .string("search", request.search.clone())
                    .serialize("sort", request.sort.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Create a workspace for one of your customers, optionally with a tier, a phone number and team invites.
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
    ///         .reception
    ///         .workspaces
    ///         .create(
    ///             &ReceptionProvisionResellerWorkspaceRequest {
    ///                 business_name: "business_name".to_string(),
    ///                 vertical: None,
    ///                 business_country: None,
    ///                 language: None,
    ///                 template_id: None,
    ///                 charge_customer: None,
    ///                 subscription: None,
    ///                 phone_number: None,
    ///                 members: None,
    ///                 complete_onboarding: None,
    ///                 metadata: None,
    ///                 idempotency_key: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn create(
        &self,
        request: &ReceptionProvisionResellerWorkspaceRequest,
        options: Option<RequestOptions>,
    ) -> Result<ProvisionResellerWorkspaceResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v1/reception/reseller/workspaces",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Delete the workspace's Reception data, unassign its phone numbers, remove it from the reseller's workspace list, and block its members from Reception. Keeps its workspace identity records. Standard billing requires the workspace's subscription to end first.
    ///
    /// # Arguments
    ///
    /// * `workspace_id` - ID of the customer workspace. Returned when you provision one; list them with `GET /v1/reception/reseller/workspaces`.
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
    ///         .delete(&"3f2c9a7e1b4d4c8e9a6f0b2d5e7c1a93".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn delete(
        &self,
        workspace_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<ResellerWorkspaceSoftDeleteResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::DELETE,
                &format!("v1/reception/reseller/workspaces/{}", workspace_id),
                None,
                None,
                options,
            )
            .await
    }

    /// Update a customer workspace. Only the fields sent are changed.
    ///
    /// # Arguments
    ///
    /// * `workspace_id` - ID of the customer workspace. Returned when you provision one; list them with `GET /v1/reception/reseller/workspaces`.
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
    ///         .update(
    ///             &"3f2c9a7e1b4d4c8e9a6f0b2d5e7c1a93".to_string(),
    ///             &UpdateResellerWorkspaceRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn update(
        &self,
        workspace_id: &str,
        request: &UpdateResellerWorkspaceRequest,
        options: Option<RequestOptions>,
    ) -> Result<ResellerWorkspaceSummary, ApiError> {
        self.http_client
            .execute_request(
                Method::PATCH,
                &format!("v1/reception/reseller/workspaces/{}", workspace_id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Finish setting up the workspace: create its receptionist and assistant from the business profile, reusing a receptionist from a setup already started, and connect your phone number, if you supply one. Safe to retry.
    ///
    /// # Arguments
    ///
    /// * `workspace_id` - ID of the customer workspace. Returned when you provision one; list them with `GET /v1/reception/reseller/workspaces`.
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
    ///         .complete_onboarding(&"3f2c9a7e1b4d4c8e9a6f0b2d5e7c1a93".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn complete_onboarding(
        &self,
        workspace_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<ResellerWorkspaceOnboardingResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!(
                    "v1/reception/reseller/workspaces/{}/complete-onboarding",
                    workspace_id
                ),
                None,
                None,
                options,
            )
            .await
    }
}
