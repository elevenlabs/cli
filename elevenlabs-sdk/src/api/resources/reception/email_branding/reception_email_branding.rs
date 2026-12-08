use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, RequestOptions};
use reqwest::Method;

pub struct EmailBrandingClient {
    pub http_client: HttpClient,
}

impl EmailBrandingClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// The language and colors of the emails sent for you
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
    ///     client.reception.email_branding.get(None).await;
    /// }
    /// ```
    pub async fn get(
        &self,
        options: Option<RequestOptions>,
    ) -> Result<ResellerEmailBranding, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v1/reception/reseller/email-branding",
                None,
                None,
                options,
            )
            .await
    }

    /// Update the language and colors of the emails sent for you. Fields left out keep their stored values; send null to clear a color. The support email has its own route (PUT /reseller/support-email). Refused while branding is off, when every email is Reception's, in English.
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
    ///         .email_branding
    ///         .update(
    ///             &ResellerEmailBrandingUpdate {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn update(
        &self,
        request: &ResellerEmailBrandingUpdate,
        options: Option<RequestOptions>,
    ) -> Result<ResellerEmailBranding, ApiError> {
        self.http_client
            .execute_request(
                Method::PUT,
                "v1/reception/reseller/email-branding",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }
}
