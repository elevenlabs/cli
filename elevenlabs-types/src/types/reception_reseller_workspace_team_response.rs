pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ReceptionResellerWorkspaceTeamResponse {
    #[serde(default)]
    pub members: Vec<ReceptionTeamMemberResponse>,
    #[serde(default)]
    pub invites: Vec<ReceptionTeamInviteResponse>,
    #[serde(default)]
    pub max_team_members: i64,
    /// Members plus pending invites, as the invite check counts them.
    #[serde(default)]
    pub seats_used: i64,
}

impl ReceptionResellerWorkspaceTeamResponse {
    pub fn builder() -> ReceptionResellerWorkspaceTeamResponseBuilder {
        <ReceptionResellerWorkspaceTeamResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ReceptionResellerWorkspaceTeamResponseBuilder {
    members: Option<Vec<ReceptionTeamMemberResponse>>,
    invites: Option<Vec<ReceptionTeamInviteResponse>>,
    max_team_members: Option<i64>,
    seats_used: Option<i64>,
}

impl ReceptionResellerWorkspaceTeamResponseBuilder {
    pub fn members(mut self, value: Vec<ReceptionTeamMemberResponse>) -> Self {
        self.members = Some(value);
        self
    }

    pub fn invites(mut self, value: Vec<ReceptionTeamInviteResponse>) -> Self {
        self.invites = Some(value);
        self
    }

    pub fn max_team_members(mut self, value: i64) -> Self {
        self.max_team_members = Some(value);
        self
    }

    pub fn seats_used(mut self, value: i64) -> Self {
        self.seats_used = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ReceptionResellerWorkspaceTeamResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`members`](ReceptionResellerWorkspaceTeamResponseBuilder::members)
    /// - [`invites`](ReceptionResellerWorkspaceTeamResponseBuilder::invites)
    /// - [`max_team_members`](ReceptionResellerWorkspaceTeamResponseBuilder::max_team_members)
    /// - [`seats_used`](ReceptionResellerWorkspaceTeamResponseBuilder::seats_used)
    pub fn build(self) -> Result<ReceptionResellerWorkspaceTeamResponse, BuildError> {
        Ok(ReceptionResellerWorkspaceTeamResponse {
            members: self.members.ok_or_else(|| BuildError::missing_field("members"))?,
            invites: self.invites.ok_or_else(|| BuildError::missing_field("invites"))?,
            max_team_members: self.max_team_members.ok_or_else(|| BuildError::missing_field("max_team_members"))?,
            seats_used: self.seats_used.ok_or_else(|| BuildError::missing_field("seats_used"))?,
        })
    }
}
