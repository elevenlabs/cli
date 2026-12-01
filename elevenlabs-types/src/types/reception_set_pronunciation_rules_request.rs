pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ReceptionSetPronunciationRulesRequest {
    /// The full list of pronunciation rules; sending it replaces the stored list.
    #[serde(default)]
    pub rules: Vec<ReceptionPronunciationRule>,
}

impl ReceptionSetPronunciationRulesRequest {
    pub fn builder() -> ReceptionSetPronunciationRulesRequestBuilder {
        <ReceptionSetPronunciationRulesRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ReceptionSetPronunciationRulesRequestBuilder {
    rules: Option<Vec<ReceptionPronunciationRule>>,
}

impl ReceptionSetPronunciationRulesRequestBuilder {
    pub fn rules(mut self, value: Vec<ReceptionPronunciationRule>) -> Self {
        self.rules = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ReceptionSetPronunciationRulesRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`rules`](ReceptionSetPronunciationRulesRequestBuilder::rules)
    pub fn build(self) -> Result<ReceptionSetPronunciationRulesRequest, BuildError> {
        Ok(ReceptionSetPronunciationRulesRequest {
            rules: self.rules.ok_or_else(|| BuildError::missing_field("rules"))?,
        })
    }
}

