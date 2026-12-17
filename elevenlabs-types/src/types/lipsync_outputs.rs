pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Signed, time-limited download URLs for a lipsync job's outputs.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct LipsyncOutputs {
    /// Signed URL for the lipsynced video, in MP4. The link is valid for at least one hour after it is issued; re-read the job for a fresh one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub synced_video: Option<String>,
}

impl LipsyncOutputs {
    pub fn builder() -> LipsyncOutputsBuilder {
        <LipsyncOutputsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct LipsyncOutputsBuilder {
    synced_video: Option<String>,
}

impl LipsyncOutputsBuilder {
    pub fn synced_video(mut self, value: impl Into<String>) -> Self {
        self.synced_video = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`LipsyncOutputs`].
    pub fn build(self) -> Result<LipsyncOutputs, BuildError> {
        Ok(LipsyncOutputs {
            synced_video: self.synced_video,
        })
    }
}
