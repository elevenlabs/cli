pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ProcedureVisibilityInput {
    /// Condition on dynamic variables. The procedure is visible to the agent in its procedure menu only while this evaluates to true.
    pub expression: AstNodeInput,
}

impl ProcedureVisibilityInput {
    pub fn builder() -> ProcedureVisibilityInputBuilder {
        <ProcedureVisibilityInputBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ProcedureVisibilityInputBuilder {
    expression: Option<AstNodeInput>,
}

impl ProcedureVisibilityInputBuilder {
    pub fn expression(mut self, value: AstNodeInput) -> Self {
        self.expression = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ProcedureVisibilityInput`].
    /// This method will fail if any of the following fields are not set:
    /// - [`expression`](ProcedureVisibilityInputBuilder::expression)
    pub fn build(self) -> Result<ProcedureVisibilityInput, BuildError> {
        Ok(ProcedureVisibilityInput {
            expression: self.expression.ok_or_else(|| BuildError::missing_field("expression"))?,
        })
    }
}
