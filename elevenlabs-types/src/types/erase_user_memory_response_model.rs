pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct EraseUserMemoryResponseModel {
    /// The agent remembers nothing about the user from before this time.
    #[serde(default)]
    pub erased_at_unix_secs: i64,
    /// Whether the agent's memory is off for this user in future conversations.
    #[serde(default)]
    pub opted_out: bool,
}

impl EraseUserMemoryResponseModel {
    pub fn builder() -> EraseUserMemoryResponseModelBuilder {
        <EraseUserMemoryResponseModelBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EraseUserMemoryResponseModelBuilder {
    erased_at_unix_secs: Option<i64>,
    opted_out: Option<bool>,
}

impl EraseUserMemoryResponseModelBuilder {
    pub fn erased_at_unix_secs(mut self, value: i64) -> Self {
        self.erased_at_unix_secs = Some(value);
        self
    }

    pub fn opted_out(mut self, value: bool) -> Self {
        self.opted_out = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`EraseUserMemoryResponseModel`].
    /// This method will fail if any of the following fields are not set:
    /// - [`erased_at_unix_secs`](EraseUserMemoryResponseModelBuilder::erased_at_unix_secs)
    /// - [`opted_out`](EraseUserMemoryResponseModelBuilder::opted_out)
    pub fn build(self) -> Result<EraseUserMemoryResponseModel, BuildError> {
        Ok(EraseUserMemoryResponseModel {
            erased_at_unix_secs: self.erased_at_unix_secs.ok_or_else(|| BuildError::missing_field("erased_at_unix_secs"))?,
            opted_out: self.opted_out.ok_or_else(|| BuildError::missing_field("opted_out"))?,
        })
    }
}
