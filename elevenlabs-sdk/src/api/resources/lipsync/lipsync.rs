use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, RequestOptions};
use reqwest::Method;

pub struct LipsyncClient {
    pub http_client: HttpClient,
}

impl LipsyncClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Create a lipsync job, which re-renders the speakers' lip movements in a video to match an audio track: the video's own audio, or separately supplied audio (`audio_file` or `audio_url`) that replaces it.
    ///
    /// Returns as soon as the job exists, before the media has been fetched. The job starts `preparing`, is `queued` until a lipsync worker picks it up, then `processing`; fetch it until it is `completed`, when `outputs.synced_video` holds the lipsynced video, `rejected` if the source can't be lipsynced, or `failed`.
    ///
    /// The video can be at most 60 minutes long. The lipsynced video keeps the source's resolution, up to 4K. Videos above 1080p can be at most 15 minutes long. A workspace can have at most 2 jobs in progress at once, or 5 on an enterprise plan.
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
    ///         .lipsync
    ///         .create(
    ///             &CreateRequest2 {
    ///                 video_file: b"test file content".to_vec(),
    ///                 audio_file: b"test file content".to_vec(),
    ///                 video_url: None,
    ///                 audio_url: None,
    ///                 model_id: None,
    ///                 reference: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn create(
        &self,
        request: &CreateRequest,
        options: Option<RequestOptions>,
    ) -> Result<LipsyncResponse, ApiError> {
        self.http_client
            .execute_multipart_request(
                Method::POST,
                "v1/lipsync",
                request.clone().to_multipart(),
                None,
                options,
            )
            .await
    }

    /// Get a lipsync job's status. Once it is `completed`, `outputs.synced_video` holds a signed download URL for the lipsynced video; if it `failed` or was `rejected`, `error` says why.
    ///
    /// # Arguments
    ///
    /// * `lipsync_id` - Identifier of the lipsync job to fetch.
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
    ///     client.lipsync.get(&"lipsync_id".to_string(), None).await;
    /// }
    /// ```
    pub async fn get(
        &self,
        lipsync_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<LipsyncResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v1/lipsync/{}", lipsync_id),
                None,
                None,
                options,
            )
            .await
    }

    /// Delete a lipsync job and all of its media, including the lipsynced video. The job can no longer be fetched.
    ///
    /// # Arguments
    ///
    /// * `lipsync_id` - Identifier of the lipsync job to delete.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// Empty response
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
    ///     client.lipsync.delete(&"lipsync_id".to_string(), None).await;
    /// }
    /// ```
    pub async fn delete(
        &self,
        lipsync_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<(), ApiError> {
        self.http_client
            .execute_request(
                Method::DELETE,
                &format!("v1/lipsync/{}", lipsync_id),
                None,
                None,
                options,
            )
            .await
    }
}
