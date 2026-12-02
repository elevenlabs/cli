pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// The workspace's pronunciation rules, shared by every receptionist and the assistant.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ReceptionPronunciationRulesResponse {
    /// The full list of pronunciation rules; sending it replaces the stored list.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rules: Option<Vec<ReceptionPronunciationRule>>,
}

impl ReceptionPronunciationRulesResponse {
    pub fn builder() -> ReceptionPronunciationRulesResponseBuilder {
        <ReceptionPronunciationRulesResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ReceptionPronunciationRulesResponseBuilder {
    rules: Option<Vec<ReceptionPronunciationRule>>,
}

impl ReceptionPronunciationRulesResponseBuilder {
    pub fn rules(mut self, value: Vec<ReceptionPronunciationRule>) -> Self {
        self.rules = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ReceptionPronunciationRulesResponse`].
    pub fn build(self) -> Result<ReceptionPronunciationRulesResponse, BuildError> {
        Ok(ReceptionPronunciationRulesResponse {
            rules: self.rules,
        })
    }
}
