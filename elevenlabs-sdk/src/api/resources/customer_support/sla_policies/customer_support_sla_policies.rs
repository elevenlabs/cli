use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct SlaPoliciesClient {
    pub http_client: HttpClient,
}

impl SlaPoliciesClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// List ticket SLA policies for the workspace, newest first.
    ///
    /// # Arguments
    ///
    /// * `include_archived` - Whether to include archived SLA policies.
    /// * `page_size` - Number of ticket SLA policies to return.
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
    ///         .sla_policies
    ///         .list(
    ///             &CustomerSupportSlaPoliciesListQueryRequest {
    ///                 include_archived: Some(true),
    ///                 page_size: Some(1),
    ///                 cursor: Some("cursor".to_string()),
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn list(
        &self,
        request: &CustomerSupportSlaPoliciesListQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<PaginatedResultTicketSlaPolicyResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v1/support/sla-policies",
                None,
                QueryBuilder::new()
                    .bool("include_archived", request.include_archived.clone())
                    .int("page_size", request.page_size.clone())
                    .string("cursor", request.cursor.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Create a ticket SLA policy for the workspace. Requires support write permission.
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
    ///         .sla_policies
    ///         .create(
    ///             &CreateTicketSlaPolicyRequest {
    ///                 name: "name".to_string(),
    ///                 targets: vec![TicketSlaPolicyTargetInput {
    ///                     metric: SlaMetric::FirstResponse,
    ///                     priority: None,
    ///                     duration_secs: 1,
    ///                 }],
    ///                 description: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn create(
        &self,
        request: &CreateTicketSlaPolicyRequest,
        options: Option<RequestOptions>,
    ) -> Result<TicketSlaPolicyResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v1/support/sla-policies",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Get a ticket SLA policy for the workspace.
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
    ///         .sla_policies
    ///         .get(&"policy_id".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn get(
        &self,
        policy_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<TicketSlaPolicyResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v1/support/sla-policies/{}", policy_id),
                None,
                None,
                options,
            )
            .await
    }

    /// Update a ticket SLA policy, including archiving or restoring it. Requires support write permission.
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
    ///         .sla_policies
    ///         .update(
    ///             &"policy_id".to_string(),
    ///             &UpdateTicketSlaPolicyRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn update(
        &self,
        policy_id: &str,
        request: &UpdateTicketSlaPolicyRequest,
        options: Option<RequestOptions>,
    ) -> Result<TicketSlaPolicyResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::PATCH,
                &format!("v1/support/sla-policies/{}", policy_id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }
}
