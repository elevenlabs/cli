pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ProcedureVisibilityOutput {
    /// Condition on dynamic variables. The procedure is visible to the agent in its procedure menu only while this evaluates to true.
    pub expression: AstNodeOutput,
}

impl ProcedureVisibilityOutput {
    pub fn builder() -> ProcedureVisibilityOutputBuilder {
        <ProcedureVisibilityOutputBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ProcedureVisibilityOutputBuilder {
    expression: Option<AstNodeOutput>,
}

impl ProcedureVisibilityOutputBuilder {
    pub fn expression(mut self, value: AstNodeOutput) -> Self {
        self.expression = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ProcedureVisibilityOutput`].
    /// This method will fail if any of the following fields are not set:
    /// - [`expression`](ProcedureVisibilityOutputBuilder::expression)
    pub fn build(self) -> Result<ProcedureVisibilityOutput, BuildError> {
        Ok(ProcedureVisibilityOutput {
            expression: self.expression.ok_or_else(|| BuildError::missing_field("expression"))?,
        })
    }
}
