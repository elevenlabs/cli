pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct EndProcedureToolConfig {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub procedures: Option<HashMap<String, EndProcedureToolConfigProceduresValue>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub completion_behavior: Option<EndProcedureCompletionBehavior>,
}

impl EndProcedureToolConfig {
    pub fn builder() -> EndProcedureToolConfigBuilder {
        <EndProcedureToolConfigBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EndProcedureToolConfigBuilder {
    procedures: Option<HashMap<String, EndProcedureToolConfigProceduresValue>>,
    completion_behavior: Option<EndProcedureCompletionBehavior>,
}

impl EndProcedureToolConfigBuilder {
    pub fn procedures(mut self, value: HashMap<String, EndProcedureToolConfigProceduresValue>) -> Self {
        self.procedures = Some(value);
        self
    }

    pub fn completion_behavior(mut self, value: EndProcedureCompletionBehavior) -> Self {
        self.completion_behavior = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`EndProcedureToolConfig`].
    pub fn build(self) -> Result<EndProcedureToolConfig, BuildError> {
        Ok(EndProcedureToolConfig {
            procedures: self.procedures,
            completion_behavior: self.completion_behavior,
        })
    }
}
