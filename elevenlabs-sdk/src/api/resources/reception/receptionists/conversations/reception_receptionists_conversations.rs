use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct ConversationsClient3 {
    pub http_client: HttpClient,
}

impl ConversationsClient3 {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Page through one receptionist's conversations, newest first.
    ///
    /// # Arguments
    ///
    /// * `agent_id` - ID of the receptionist. List them with `GET /v1/reception/customer-facing-agents`.
    /// * `cursor` - Pagination cursor from previous response
    /// * `page_size` - Number of conversations per page
    /// * `call_start_after_unix` - Only conversations that started after this Unix time
    /// * `call_start_before_unix` - Only conversations that started before this Unix time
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
    ///         .receptionists
    ///         .conversations
    ///         .list(
    ///             &"agent_4801jx8k3m5n7p9q2r4s6t8v0w2y".to_string(),
    ///             &ReceptionReceptionistsConversationsListQueryRequest {
    ///                 cursor: Some("cursor".to_string()),
    ///                 page_size: Some(1),
    ///                 call_start_after_unix: Some(1),
    ///                 call_start_before_unix: Some(1),
    ///                 ..Default::default()
    ///             },
    ///             Some(RequestOptions::new().additional_header("xi-workspace-id", "xi-workspace-id")),
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn list(
        &self,
        agent_id: &str,
        request: &ReceptionReceptionistsConversationsListQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<ReceptionConversationsPage, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!(
                    "v1/reception/customer-facing-agents/{}/conversations",
                    agent_id
                ),
                None,
                QueryBuilder::new()
                    .string("cursor", request.cursor.clone())
                    .int("page_size", request.page_size.clone())
                    .int(
                        "call_start_after_unix",
                        request.call_start_after_unix.clone(),
                    )
                    .int(
                        "call_start_before_unix",
                        request.call_start_before_unix.clone(),
                    )
                    .build(),
                options,
            )
            .await
    }
}
