pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ReceptionTranscriptTurn {
    pub role: ReceptionTranscriptRole,
    #[serde(default)]
    pub message: String,
    #[serde(default)]
    pub time_in_call_secs: i64,
}

impl ReceptionTranscriptTurn {
    pub fn builder() -> ReceptionTranscriptTurnBuilder {
        <ReceptionTranscriptTurnBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ReceptionTranscriptTurnBuilder {
    role: Option<ReceptionTranscriptRole>,
    message: Option<String>,
    time_in_call_secs: Option<i64>,
}

impl ReceptionTranscriptTurnBuilder {
    pub fn role(mut self, value: ReceptionTranscriptRole) -> Self {
        self.role = Some(value);
        self
    }

    pub fn message(mut self, value: impl Into<String>) -> Self {
        self.message = Some(value.into());
        self
    }

    pub fn time_in_call_secs(mut self, value: i64) -> Self {
        self.time_in_call_secs = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ReceptionTranscriptTurn`].
    /// This method will fail if any of the following fields are not set:
    /// - [`role`](ReceptionTranscriptTurnBuilder::role)
    /// - [`message`](ReceptionTranscriptTurnBuilder::message)
    /// - [`time_in_call_secs`](ReceptionTranscriptTurnBuilder::time_in_call_secs)
    pub fn build(self) -> Result<ReceptionTranscriptTurn, BuildError> {
        Ok(ReceptionTranscriptTurn {
            role: self.role.ok_or_else(|| BuildError::missing_field("role"))?,
            message: self.message.ok_or_else(|| BuildError::missing_field("message"))?,
            time_in_call_secs: self.time_in_call_secs.ok_or_else(|| BuildError::missing_field("time_in_call_secs"))?,
        })
    }
}
