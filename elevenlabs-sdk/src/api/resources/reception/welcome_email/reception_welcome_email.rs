use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct WelcomeEmailClient {
    pub http_client: HttpClient,
}

impl WelcomeEmailClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// The welcome email sent to businesses you create for `language` (the current email language when left out), and whether it is the default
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
    ///         .welcome_email
    ///         .get(
    ///             &ReceptionWelcomeEmailGetQueryRequest {
    ///                 language: Some(WelcomeEmailGetRequestLanguage::En),
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn get(
        &self,
        request: &ReceptionWelcomeEmailGetQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<ResellerWelcomeEmailResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v1/reception/reseller/welcome-email",
                None,
                QueryBuilder::new()
                    .serialize("language", request.language.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Replace the welcome email sent to businesses you create, for `language` (the current email language when left out). Each language keeps its own text.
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
    ///         .welcome_email
    ///         .update(
    ///             &ResellerWelcomeCopyRequest {
    ///                 language: Some(WelcomeEmailUpdateRequestLanguage::En),
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn update(
        &self,
        request: &ResellerWelcomeCopyRequest,
        options: Option<RequestOptions>,
    ) -> Result<ResellerWelcomeEmailResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::PUT,
                "v1/reception/reseller/welcome-email",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                QueryBuilder::new()
                    .serialize("language", request.language.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Go back to the default welcome email for `language` (the current email language when left out)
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
    ///         .welcome_email
    ///         .reset(
    ///             &ResetQueryRequest {
    ///                 language: Some(WelcomeEmailResetRequestLanguage::En),
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn reset(
        &self,
        request: &ResetQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<ResellerWelcomeEmailResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v1/reception/reseller/welcome-email/reset",
                None,
                QueryBuilder::new()
                    .serialize("language", request.language.clone())
                    .build(),
                options,
            )
            .await
    }
}
