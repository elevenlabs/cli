pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BodyRevertABranchToAVersionV1ConvaiAgentsAgentIdBranchesBranchIdRevertPost {
    /// Version of the agent whose content the branch goes back to.
    #[serde(default)]
    pub version_id: String,
    /// Tip version of the branch the caller last saw. If the branch has a different tip when the revert runs, nothing changes and the request fails with 409 `branch_tip_changed`: load the branch again and retry.
    #[serde(default)]
    pub expected_tip_version_id: String,
}

impl BodyRevertABranchToAVersionV1ConvaiAgentsAgentIdBranchesBranchIdRevertPost {
    pub fn builder() -> BodyRevertABranchToAVersionV1ConvaiAgentsAgentIdBranchesBranchIdRevertPostBuilder {
        <BodyRevertABranchToAVersionV1ConvaiAgentsAgentIdBranchesBranchIdRevertPostBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BodyRevertABranchToAVersionV1ConvaiAgentsAgentIdBranchesBranchIdRevertPostBuilder {
    version_id: Option<String>,
    expected_tip_version_id: Option<String>,
}

impl BodyRevertABranchToAVersionV1ConvaiAgentsAgentIdBranchesBranchIdRevertPostBuilder {
    pub fn version_id(mut self, value: impl Into<String>) -> Self {
        self.version_id = Some(value.into());
        self
    }

    pub fn expected_tip_version_id(mut self, value: impl Into<String>) -> Self {
        self.expected_tip_version_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`BodyRevertABranchToAVersionV1ConvaiAgentsAgentIdBranchesBranchIdRevertPost`].
    /// This method will fail if any of the following fields are not set:
    /// - [`version_id`](BodyRevertABranchToAVersionV1ConvaiAgentsAgentIdBranchesBranchIdRevertPostBuilder::version_id)
    /// - [`expected_tip_version_id`](BodyRevertABranchToAVersionV1ConvaiAgentsAgentIdBranchesBranchIdRevertPostBuilder::expected_tip_version_id)
    pub fn build(self) -> Result<BodyRevertABranchToAVersionV1ConvaiAgentsAgentIdBranchesBranchIdRevertPost, BuildError> {
        Ok(BodyRevertABranchToAVersionV1ConvaiAgentsAgentIdBranchesBranchIdRevertPost {
            version_id: self.version_id.ok_or_else(|| BuildError::missing_field("version_id"))?,
            expected_tip_version_id: self.expected_tip_version_id.ok_or_else(|| BuildError::missing_field("expected_tip_version_id"))?,
        })
    }
}

