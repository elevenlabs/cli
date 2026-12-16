use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct BillingPeriodsClient {
    pub http_client: HttpClient,
}

impl BillingPeriodsClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Closed billing periods for each workspace attributed to the caller's reseller: the tier's allowance and what was used against it, as of the close. With cursor-based pagination over workspaces
    ///
    /// # Arguments
    ///
    /// * `periods` - The latest N closed periods per workspace. Give this or `ended_after_unix`
    /// * `ended_after_unix` - Closed periods that ended at or after this time, at most 366 days ago. Give this or `periods`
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
    ///         .billing_periods
    ///         .list(
    ///             &ReceptionWorkspacesBillingPeriodsListQueryRequest {
    ///                 periods: Some(1),
    ///                 ended_after_unix: Some(1),
    ///                 cursor: Some("cursor".to_string()),
    ///                 page_size: Some(1),
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn list(
        &self,
        request: &ReceptionWorkspacesBillingPeriodsListQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<ReceptionResellerWorkspacesBillingPeriodsResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v1/reception/reseller/workspaces/billing-periods",
                None,
                QueryBuilder::new()
                    .int("periods", request.periods.clone())
                    .int("ended_after_unix", request.ended_after_unix.clone())
                    .string("cursor", request.cursor.clone())
                    .int("page_size", request.page_size.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Closed billing periods for one workspace
    ///
    /// # Arguments
    ///
    /// * `workspace_id` - ID of the customer workspace. Returned when you provision one; list them with `GET /v1/reception/reseller/workspaces`.
    /// * `periods` - The latest N closed periods per workspace. Give this or `ended_after_unix`
    /// * `ended_after_unix` - Closed periods that ended at or after this time, at most 366 days ago. Give this or `periods`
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
    ///         .billing_periods
    ///         .get(
    ///             &"3f2c9a7e1b4d4c8e9a6f0b2d5e7c1a93".to_string(),
    ///             &ReceptionWorkspacesBillingPeriodsGetQueryRequest {
    ///                 periods: Some(1),
    ///                 ended_after_unix: Some(1),
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn get(
        &self,
        workspace_id: &str,
        request: &ReceptionWorkspacesBillingPeriodsGetQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<ReceptionResellerWorkspaceBillingPeriods, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!(
                    "v1/reception/reseller/workspaces/{}/billing-periods",
                    workspace_id
                ),
                None,
                QueryBuilder::new()
                    .int("periods", request.periods.clone())
                    .int("ended_after_unix", request.ended_after_unix.clone())
                    .build(),
                options,
            )
            .await
    }
}
