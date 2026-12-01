pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct EraseUserMemoryRequestModel {
    /// ID of the end user whose memory the agent is to erase. Find it from the `user_id` your conversation initiation data sent with Find Agents User By Identity.
    #[serde(default)]
    pub user_id: String,
    /// True turns the agent's memory off for this user in future conversations, false turns it back on. Left out, the user's current setting is kept.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub opt_out: Option<bool>,
}

impl EraseUserMemoryRequestModel {
    pub fn builder() -> EraseUserMemoryRequestModelBuilder {
        <EraseUserMemoryRequestModelBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EraseUserMemoryRequestModelBuilder {
    user_id: Option<String>,
    opt_out: Option<bool>,
}

impl EraseUserMemoryRequestModelBuilder {
    pub fn user_id(mut self, value: impl Into<String>) -> Self {
        self.user_id = Some(value.into());
        self
    }

    pub fn opt_out(mut self, value: bool) -> Self {
        self.opt_out = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`EraseUserMemoryRequestModel`].
    /// This method will fail if any of the following fields are not set:
    /// - [`user_id`](EraseUserMemoryRequestModelBuilder::user_id)
    pub fn build(self) -> Result<EraseUserMemoryRequestModel, BuildError> {
        Ok(EraseUserMemoryRequestModel {
            user_id: self.user_id.ok_or_else(|| BuildError::missing_field("user_id"))?,
            opt_out: self.opt_out,
        })
    }
}

