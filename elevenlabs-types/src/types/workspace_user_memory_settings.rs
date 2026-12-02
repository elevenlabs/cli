pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Workspace-wide user memory policy, applied to the memory of every agent in it.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WorkspaceUserMemorySettings {
    /// Days to retain a user's memories after their last conversation with an agent that has user memory on. None means the system default (365). A change applies to each user from their next such conversation. Unlimited retention is not expressible. Only a workspace admin can change it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retention_days: Option<i64>,
}

impl WorkspaceUserMemorySettings {
    pub fn builder() -> WorkspaceUserMemorySettingsBuilder {
        <WorkspaceUserMemorySettingsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WorkspaceUserMemorySettingsBuilder {
    retention_days: Option<i64>,
}

impl WorkspaceUserMemorySettingsBuilder {
    pub fn retention_days(mut self, value: i64) -> Self {
        self.retention_days = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WorkspaceUserMemorySettings`].
    pub fn build(self) -> Result<WorkspaceUserMemorySettings, BuildError> {
        Ok(WorkspaceUserMemorySettings {
            retention_days: self.retention_days,
        })
    }
}
