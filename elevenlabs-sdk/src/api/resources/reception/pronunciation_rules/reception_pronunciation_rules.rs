use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, RequestOptions};
use reqwest::Method;

pub struct PronunciationRulesClient {
    pub http_client: HttpClient,
}

impl PronunciationRulesClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Get how the receptionists say this business's words on calls.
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
    ///         .pronunciation_rules
    ///         .get(Some(
    ///             RequestOptions::new().additional_header("xi-workspace-id", "xi-workspace-id"),
    ///         ))
    ///         .await;
    /// }
    /// ```
    pub async fn get(
        &self,
        options: Option<RequestOptions>,
    ) -> Result<ReceptionPronunciationRulesResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v1/reception/pronunciation-rules",
                None,
                None,
                options,
            )
            .await
    }

    /// Replace how the receptionists say this business's words on calls. Send the full list; an empty list clears the rules.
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
    ///         .pronunciation_rules
    ///         .set(
    ///             &ReceptionSetPronunciationRulesRequest {
    ///                 rules: vec![ReceptionPronunciationRule {
    ///                     word: StrippedStr("word".to_string()),
    ///                     pronunciation: StrippedStr("pronunciation".to_string()),
    ///                     ..Default::default()
    ///                 }],
    ///             },
    ///             Some(RequestOptions::new().additional_header("xi-workspace-id", "xi-workspace-id")),
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn set(
        &self,
        request: &ReceptionSetPronunciationRulesRequest,
        options: Option<RequestOptions>,
    ) -> Result<ReceptionPronunciationRulesResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::PUT,
                "v1/reception/pronunciation-rules",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }
}
