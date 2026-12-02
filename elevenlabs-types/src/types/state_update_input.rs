pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct StateUpdateInput {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    #[serde(default)]
    pub variable_name: String,
    pub expression: AstNodeInput,
    /// When false, the LLM may omit the values this update relies on. The update is then skipped, leaving the existing state untouched.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub required: Option<bool>,
}

impl StateUpdateInput {
    pub fn builder() -> StateUpdateInputBuilder {
        <StateUpdateInputBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct StateUpdateInputBuilder {
    r#type: Option<String>,
    variable_name: Option<String>,
    expression: Option<AstNodeInput>,
    required: Option<bool>,
}

impl StateUpdateInputBuilder {
    pub fn r#type(mut self, value: impl Into<String>) -> Self {
        self.r#type = Some(value.into());
        self
    }

    pub fn variable_name(mut self, value: impl Into<String>) -> Self {
        self.variable_name = Some(value.into());
        self
    }

    pub fn expression(mut self, value: AstNodeInput) -> Self {
        self.expression = Some(value);
        self
    }

    pub fn required(mut self, value: bool) -> Self {
        self.required = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`StateUpdateInput`].
    /// This method will fail if any of the following fields are not set:
    /// - [`variable_name`](StateUpdateInputBuilder::variable_name)
    /// - [`expression`](StateUpdateInputBuilder::expression)
    pub fn build(self) -> Result<StateUpdateInput, BuildError> {
        Ok(StateUpdateInput {
            r#type: self.r#type,
            variable_name: self.variable_name.ok_or_else(|| BuildError::missing_field("variable_name"))?,
            expression: self.expression.ok_or_else(|| BuildError::missing_field("expression"))?,
            required: self.required,
        })
    }
}
