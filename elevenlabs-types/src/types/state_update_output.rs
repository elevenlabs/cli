pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct StateUpdateOutput {
    pub r#type: String,
    #[serde(default)]
    pub variable_name: String,
    pub expression: AstNodeOutput,
    /// When false, the LLM may omit the values this update relies on. The update is then skipped, leaving the existing state untouched.
    #[serde(default)]
    pub required: bool,
}

impl StateUpdateOutput {
    pub fn builder() -> StateUpdateOutputBuilder {
        <StateUpdateOutputBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct StateUpdateOutputBuilder {
    r#type: Option<String>,
    variable_name: Option<String>,
    expression: Option<AstNodeOutput>,
    required: Option<bool>,
}

impl StateUpdateOutputBuilder {
    pub fn r#type(mut self, value: impl Into<String>) -> Self {
        self.r#type = Some(value.into());
        self
    }

    pub fn variable_name(mut self, value: impl Into<String>) -> Self {
        self.variable_name = Some(value.into());
        self
    }

    pub fn expression(mut self, value: AstNodeOutput) -> Self {
        self.expression = Some(value);
        self
    }

    pub fn required(mut self, value: bool) -> Self {
        self.required = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`StateUpdateOutput`].
    /// This method will fail if any of the following fields are not set:
    /// - [`r#type`](StateUpdateOutputBuilder::r#type)
    /// - [`variable_name`](StateUpdateOutputBuilder::variable_name)
    /// - [`expression`](StateUpdateOutputBuilder::expression)
    /// - [`required`](StateUpdateOutputBuilder::required)
    pub fn build(self) -> Result<StateUpdateOutput, BuildError> {
        Ok(StateUpdateOutput {
            r#type: self.r#type.ok_or_else(|| BuildError::missing_field("r#type"))?,
            variable_name: self.variable_name.ok_or_else(|| BuildError::missing_field("variable_name"))?,
            expression: self.expression.ok_or_else(|| BuildError::missing_field("expression"))?,
            required: self.required.ok_or_else(|| BuildError::missing_field("required"))?,
        })
    }
}
