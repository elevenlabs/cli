pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AllowedValues {
    /// Name of a dynamic variable that must resolve to a single permitted value, e.g. "ws_alpha", or a JSON array of permitted values, e.g. ["ws_alpha", "ws_beta"]. System variables work only if they resolve to a value or a list.
    #[serde(default)]
    pub dynamic_variable: String,
    /// If true, the guard applies only when the dynamic variable is set; when it is missing, the LLM-provided value is accepted. If false, a missing variable rejects the call.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub skip_if_missing: Option<bool>,
}

impl AllowedValues {
    pub fn builder() -> AllowedValuesBuilder {
        <AllowedValuesBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AllowedValuesBuilder {
    dynamic_variable: Option<String>,
    skip_if_missing: Option<bool>,
}

impl AllowedValuesBuilder {
    pub fn dynamic_variable(mut self, value: impl Into<String>) -> Self {
        self.dynamic_variable = Some(value.into());
        self
    }

    pub fn skip_if_missing(mut self, value: bool) -> Self {
        self.skip_if_missing = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AllowedValues`].
    /// This method will fail if any of the following fields are not set:
    /// - [`dynamic_variable`](AllowedValuesBuilder::dynamic_variable)
    pub fn build(self) -> Result<AllowedValues, BuildError> {
        Ok(AllowedValues {
            dynamic_variable: self.dynamic_variable.ok_or_else(|| BuildError::missing_field("dynamic_variable"))?,
            skip_if_missing: self.skip_if_missing,
        })
    }
}
