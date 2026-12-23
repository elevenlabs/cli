use crate::api::*;
use crate::{ApiError, ByteStream, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct ConversationsClient2 {
    pub http_client: HttpClient,
}

impl ConversationsClient2 {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Page through the workspace's receptionist conversations, newest first.
    ///
    /// # Arguments
    ///
    /// * `agent_id` - Only this receptionist's conversations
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
    ///         .conversations
    ///         .list(
    ///             &ReceptionConversationsListQueryRequest {
    ///                 agent_id: Some("agent_id".to_string()),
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
        request: &ReceptionConversationsListQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<ReceptionConversationsPage, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v1/reception/conversations",
                None,
                QueryBuilder::new()
                    .string("agent_id", request.agent_id.clone())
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

    /// Read one conversation with its transcript, and the messages and knowledge gaps it left.
    ///
    /// # Arguments
    ///
    /// * `conversation_id` - ID of the conversation.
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
    ///         .conversations
    ///         .get(
    ///             &"conversation_id".to_string(),
    ///             Some(RequestOptions::new().additional_header("xi-workspace-id", "xi-workspace-id")),
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn get(
        &self,
        conversation_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<ReceptionConversationDetail, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v1/reception/conversations/{}", conversation_id),
                None,
                None,
                options,
            )
            .await
    }

    /// Stream the conversation's recording.
    ///
    /// # Arguments
    ///
    /// * `conversation_id` - ID of the conversation.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// Streaming file download (use .into_bytes() to collect or stream chunks)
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
    ///         .conversations
    ///         .get_recording(
    ///             &"conversation_id".to_string(),
    ///             Some(RequestOptions::new().additional_header("xi-workspace-id", "xiWorkspaceId")),
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn get_recording(
        &self,
        conversation_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<ByteStream, ApiError> {
        self.http_client
            .execute_stream_request(
                Method::GET,
                &format!("v1/reception/conversations/{}/recording", conversation_id),
                None,
                None,
                options,
            )
            .await
    }
}
