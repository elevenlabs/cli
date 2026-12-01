use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, RequestOptions};
use reqwest::Method;

pub mod facts;
pub use facts::FactsClient;
pub mod entities;
pub use entities::EntitiesClient;
pub struct UserMemoryClient {
    pub http_client: HttpClient,
    pub facts: FactsClient,
    pub entities: EntitiesClient,
}

impl UserMemoryClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
            facts: FactsClient::new(config.clone())?,
            entities: EntitiesClient::new(config.clone())?,
        })
    }

    /// Erase what this agent remembers about an end user: it stops drawing on their earlier conversations, and what it learned from them is deleted. With `opt_out`, it also stops remembering them in future ones. Other agents' memories of the user are kept. The conversations themselves are not deleted; use the Delete Conversation endpoint for that.
    ///
    /// # Arguments
    ///
    /// * `agent_id` - The id of an agent.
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
    ///         .agents
    ///         .user_memory
    ///         .erase(
    ///             &"agent_3701k3ttaq12ewp8b7qv5rfyszkz".to_string(),
    ///             &EraseUserMemoryRequestModel {
    ///                 user_id: "ausr_01k6m3w9xq4f2c8t7n5b0r1d2e".to_string(),
    ///                 opt_out: Some(true),
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn erase(
        &self,
        agent_id: &str,
        request: &EraseUserMemoryRequestModel,
        options: Option<RequestOptions>,
    ) -> Result<EraseUserMemoryResponseModel, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("v1/convai/agents/{}/user-memory/erase", agent_id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Get a copy of everything this agent remembers about an end user, to answer their request to access or take their data; each agent remembers its users separately. Conversations are not included; use the Get Conversation Details endpoint for those. Someone who reached you under identities that were never linked is a separate user for each.
    ///
    /// # Arguments
    ///
    /// * `agent_id` - The id of an agent.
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
    ///         .agents
    ///         .user_memory
    ///         .export(
    ///             &"agent_3701k3ttaq12ewp8b7qv5rfyszkz".to_string(),
    ///             &ExportUserMemoryRequestModel {
    ///                 user_id: "ausr_01k6m3w9xq4f2c8t7n5b0r1d2e".to_string(),
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn export(
        &self,
        agent_id: &str,
        request: &ExportUserMemoryRequestModel,
        options: Option<RequestOptions>,
    ) -> Result<ExportUserMemoryResponseModel, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("v1/convai/agents/{}/user-memory/export", agent_id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }
}
