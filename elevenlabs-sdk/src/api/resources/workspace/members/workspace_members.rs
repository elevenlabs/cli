use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, RequestOptions};
use reqwest::Method;

pub struct MembersClient2 {
    pub http_client: HttpClient,
}

impl MembersClient2 {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Gets a list of all members of the workspace, including locked members. Service accounts are excluded. Requires the workspace_members_read permission.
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
    ///     client.workspace.members.list(None).await;
    /// }
    /// ```
    pub async fn list(
        &self,
        options: Option<RequestOptions>,
    ) -> Result<Vec<WorkspaceMemberResponseModel>, ApiError> {
        self.http_client
            .execute_request(Method::GET, "v1/workspace/members", None, None, options)
            .await
    }

    /// Updates attributes of a workspace member. Apart from the email identifier, all parameters will remain unchanged unless specified. This endpoint may only be called by workspace administrators.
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
    ///         .workspace
    ///         .members
    ///         .update(
    ///             &UpdateMemberRequest {
    ///                 email: "email".to_string(),
    ///                 is_locked: None,
    ///                 workspace_role: None,
    ///                 workspace_seat_type: None,
    ///                 allow_downgrade_to_basic_seat: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn update(
        &self,
        request: &UpdateMemberRequest,
        options: Option<RequestOptions>,
    ) -> Result<UpdateWorkspaceMemberResponseModel, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v1/workspace/members",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Returns the monthly credit usage limit of a workspace member or service account. Limited to workspace administrators and to service accounts with the `usage_limits_manage` workspace permission.
    ///
    /// # Arguments
    ///
    /// * `user_id` - User ID of the target user.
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
    ///         .workspace
    ///         .members
    ///         .get_usage_limit(&"user_id".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn get_usage_limit(
        &self,
        user_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<GetMemberUsageLimitResponseModel, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v1/workspace/members/{}/usage-limit", user_id),
                None,
                None,
                options,
            )
            .await
    }

    /// Sets or clears the monthly credit usage limit of a workspace member or service account. Limited to workspace administrators and to service accounts with the `usage_limits_manage` workspace permission.
    ///
    /// # Arguments
    ///
    /// * `user_id` - User ID of the target user.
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
    ///         .workspace
    ///         .members
    ///         .update_usage_limit(
    ///             &"user_id".to_string(),
    ///             &UpdateMemberUsageLimitRequestModel {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn update_usage_limit(
        &self,
        user_id: &str,
        request: &UpdateMemberUsageLimitRequestModel,
        options: Option<RequestOptions>,
    ) -> Result<UpdateMemberUsageLimitResponseModel, ApiError> {
        self.http_client
            .execute_request(
                Method::PUT,
                &format!("v1/workspace/members/{}/usage-limit", user_id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }
}
