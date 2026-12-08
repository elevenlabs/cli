pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateKeyterms {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_type: Option<String>,
    #[serde(default)]
    pub keyterms: Vec<String>,
}

impl UpdateKeyterms {
    pub fn builder() -> UpdateKeytermsBuilder {
        <UpdateKeytermsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateKeytermsBuilder {
    message_type: Option<String>,
    keyterms: Option<Vec<String>>,
}

impl UpdateKeytermsBuilder {
    pub fn message_type(mut self, value: impl Into<String>) -> Self {
        self.message_type = Some(value.into());
        self
    }

    pub fn keyterms(mut self, value: Vec<String>) -> Self {
        self.keyterms = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateKeyterms`].
    /// This method will fail if any of the following fields are not set:
    /// - [`keyterms`](UpdateKeytermsBuilder::keyterms)
    pub fn build(self) -> Result<UpdateKeyterms, BuildError> {
        Ok(UpdateKeyterms {
            message_type: self.message_type,
            keyterms: self.keyterms.ok_or_else(|| BuildError::missing_field("keyterms"))?,
        })
    }
}
