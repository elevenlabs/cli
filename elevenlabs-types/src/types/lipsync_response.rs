pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct LipsyncResponse {
    /// Unique identifier of the lipsync job.
    #[serde(default)]
    pub lipsync_id: String,
    /// `preparing` while the media is fetched and prepared, `queued` while it waits for a lipsync worker, `processing` while it is lipsynced, `completed` once the lipsynced video is ready, `rejected` when the source can't be lipsynced (too long, no audio, unreadable), or `failed`.
    pub status: LipsyncResponseStatus,
    /// Identifier of the lipsync model used for the job.
    #[serde(default)]
    pub model_id: String,
    /// The `reference` passed at creation, echoed verbatim.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reference: Option<String>,
    /// Duration of the source video, in seconds; `null` until the video has been processed.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub duration_s: Option<f64>,
    /// Signed output URLs; `null` unless `status` is `completed`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outputs: Option<LipsyncOutputs>,
    /// Why the job failed; `null` unless `status` is `failed` or `rejected`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<DubbingError>,
    /// When the job was created.
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub created_at: DateTime<FixedOffset>,
    /// When the job completed or failed; `null` while it is in progress.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub completed_at: Option<DateTime<FixedOffset>>,
    /// When the job and its output are scheduled for deletion; from then on the job can no longer be fetched. `null` while it is in progress.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub expires_at: Option<DateTime<FixedOffset>>,
}

impl LipsyncResponse {
    pub fn builder() -> LipsyncResponseBuilder {
        <LipsyncResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct LipsyncResponseBuilder {
    lipsync_id: Option<String>,
    status: Option<LipsyncResponseStatus>,
    model_id: Option<String>,
    reference: Option<String>,
    duration_s: Option<f64>,
    outputs: Option<LipsyncOutputs>,
    error: Option<DubbingError>,
    created_at: Option<DateTime<FixedOffset>>,
    completed_at: Option<DateTime<FixedOffset>>,
    expires_at: Option<DateTime<FixedOffset>>,
}

impl LipsyncResponseBuilder {
    pub fn lipsync_id(mut self, value: impl Into<String>) -> Self {
        self.lipsync_id = Some(value.into());
        self
    }

    pub fn status(mut self, value: LipsyncResponseStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn model_id(mut self, value: impl Into<String>) -> Self {
        self.model_id = Some(value.into());
        self
    }

    pub fn reference(mut self, value: impl Into<String>) -> Self {
        self.reference = Some(value.into());
        self
    }

    pub fn duration_s(mut self, value: f64) -> Self {
        self.duration_s = Some(value);
        self
    }

    pub fn outputs(mut self, value: LipsyncOutputs) -> Self {
        self.outputs = Some(value);
        self
    }

    pub fn error(mut self, value: DubbingError) -> Self {
        self.error = Some(value);
        self
    }

    pub fn created_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.created_at = Some(value);
        self
    }

    pub fn completed_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.completed_at = Some(value);
        self
    }

    pub fn expires_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.expires_at = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`LipsyncResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`lipsync_id`](LipsyncResponseBuilder::lipsync_id)
    /// - [`status`](LipsyncResponseBuilder::status)
    /// - [`model_id`](LipsyncResponseBuilder::model_id)
    /// - [`created_at`](LipsyncResponseBuilder::created_at)
    pub fn build(self) -> Result<LipsyncResponse, BuildError> {
        Ok(LipsyncResponse {
            lipsync_id: self.lipsync_id.ok_or_else(|| BuildError::missing_field("lipsync_id"))?,
            status: self.status.ok_or_else(|| BuildError::missing_field("status"))?,
            model_id: self.model_id.ok_or_else(|| BuildError::missing_field("model_id"))?,
            reference: self.reference,
            duration_s: self.duration_s,
            outputs: self.outputs,
            error: self.error,
            created_at: self.created_at.ok_or_else(|| BuildError::missing_field("created_at"))?,
            completed_at: self.completed_at,
            expires_at: self.expires_at,
        })
    }
}
