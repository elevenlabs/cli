use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, RequestOptions};
use reqwest::Method;

pub struct TeamClient2 {
    pub http_client: HttpClient,
}

impl TeamClient2 {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// The workspace's members, pending invites and team cap.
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
    ///         .team
    ///         .get(&"3f2c9a7e1b4d4c8e9a6f0b2d5e7c1a93".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn get(
        &self,
        workspace_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<ReceptionResellerWorkspaceTeamResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v1/reception/reseller/workspaces/{}/team", workspace_id),
                None,
                None,
                options,
            )
            .await
    }

    /// Email an invite to join the workspace, within the plan's team limit. Returns the updated team.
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
    ///         .team
    ///         .invite(
    ///             &"3f2c9a7e1b4d4c8e9a6f0b2d5e7c1a93".to_string(),
    ///             &CreateTeamInviteRequest {
    ///                 email: "sam@example.com".to_string(),
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn invite(
        &self,
        workspace_id: &str,
        request: &CreateTeamInviteRequest,
        options: Option<RequestOptions>,
    ) -> Result<ReceptionResellerWorkspaceTeamResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!(
                    "v1/reception/reseller/workspaces/{}/team/invites",
                    workspace_id
                ),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Email a pending invite again. Returns the updated team.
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
    ///         .team
    ///         .resend_invite(
    ///             &"3f2c9a7e1b4d4c8e9a6f0b2d5e7c1a93".to_string(),
    ///             &BodySmbResellerResendWorkspaceInvite {
    ///                 email: "email".to_string(),
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn resend_invite(
        &self,
        workspace_id: &str,
        request: &BodySmbResellerResendWorkspaceInvite,
        options: Option<RequestOptions>,
    ) -> Result<ReceptionResellerWorkspaceTeamResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!(
                    "v1/reception/reseller/workspaces/{}/team/invites/resend",
                    workspace_id
                ),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Cancel a pending invite, freeing its seat. Returns the updated team.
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
    ///         .team
    ///         .revoke_invite(
    ///             &"3f2c9a7e1b4d4c8e9a6f0b2d5e7c1a93".to_string(),
    ///             &BodySmbResellerRevokeWorkspaceInvite {
    ///                 email: "email".to_string(),
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn revoke_invite(
        &self,
        workspace_id: &str,
        request: &BodySmbResellerRevokeWorkspaceInvite,
        options: Option<RequestOptions>,
    ) -> Result<ReceptionResellerWorkspaceTeamResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!(
                    "v1/reception/reseller/workspaces/{}/team/invites/revoke",
                    workspace_id
                ),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Remove a member from the workspace. Their seat goes to a suspended member, if any. Returns the updated team.
    ///
    /// # Arguments
    ///
    /// * `workspace_id` - ID of the customer workspace. Returned when you provision one; list them with `GET /v1/reception/reseller/workspaces`.
    /// * `user_id` - User ID of the member to remove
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
    ///         .team
    ///         .remove_member(
    ///             &"3f2c9a7e1b4d4c8e9a6f0b2d5e7c1a93".to_string(),
    ///             &"user_id".to_string(),
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn remove_member(
        &self,
        workspace_id: &str,
        user_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<ReceptionResellerWorkspaceTeamResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::DELETE,
                &format!(
                    "v1/reception/reseller/workspaces/{}/team/members/{}",
                    workspace_id, user_id
                ),
                None,
                None,
                options,
            )
            .await
    }
}
