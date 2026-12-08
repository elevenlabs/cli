pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ConvAiWebhooks {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub post_call_webhook_id: Option<String>,
    /// List of event types to send via webhook. Options: transcript, audio, call_initiation_failure, answering_machine_detection, unredacted_transcript, unredacted_audio.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub events: Option<Vec<WebhookEventType>>,
    /// Format for transcript webhooks.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transcript_format: Option<WebhookTranscriptFormat>,
    /// When the transcript format is OpenTelemetry, send the webhook envelope around the OTLP export. Set false to POST the export itself. Stored as true for every other transcript format.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_envelope: Option<bool>,
    /// When true, JSON post-call transcription webhooks omit the turn-by-turn transcript. Analysis, metadata, and other conversation fields are still sent. Ignored for OpenTelemetry transcript format.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exclude_transcript: Option<bool>,
    /// DEPRECATED: Use 'events' field instead. Whether to send audio data with post-call webhooks for ConvAI conversations
    #[serde(skip_serializing_if = "Option::is_none")]
    pub send_audio: Option<bool>,
}

impl ConvAiWebhooks {
    pub fn builder() -> ConvAiWebhooksBuilder {
        <ConvAiWebhooksBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ConvAiWebhooksBuilder {
    post_call_webhook_id: Option<String>,
    events: Option<Vec<WebhookEventType>>,
    transcript_format: Option<WebhookTranscriptFormat>,
    include_envelope: Option<bool>,
    exclude_transcript: Option<bool>,
    send_audio: Option<bool>,
}

impl ConvAiWebhooksBuilder {
    pub fn post_call_webhook_id(mut self, value: impl Into<String>) -> Self {
        self.post_call_webhook_id = Some(value.into());
        self
    }

    pub fn events(mut self, value: Vec<WebhookEventType>) -> Self {
        self.events = Some(value);
        self
    }

    pub fn transcript_format(mut self, value: WebhookTranscriptFormat) -> Self {
        self.transcript_format = Some(value);
        self
    }

    pub fn include_envelope(mut self, value: bool) -> Self {
        self.include_envelope = Some(value);
        self
    }

    pub fn exclude_transcript(mut self, value: bool) -> Self {
        self.exclude_transcript = Some(value);
        self
    }

    pub fn send_audio(mut self, value: bool) -> Self {
        self.send_audio = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ConvAiWebhooks`].
    pub fn build(self) -> Result<ConvAiWebhooks, BuildError> {
        Ok(ConvAiWebhooks {
            post_call_webhook_id: self.post_call_webhook_id,
            events: self.events,
            transcript_format: self.transcript_format,
            include_envelope: self.include_envelope,
            exclude_transcript: self.exclude_transcript,
            send_audio: self.send_audio,
        })
    }
}
