pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Whether an agent remembers its end users, and how much of it it carries.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UserMemorySettingsOutput {
    /// Whether this agent reads and writes what it remembers about its users. User memories are for business or professional use only, and their use is covered by the ElevenLabs Data Processing Addendum. Each agent remembers its users apart: no agent reads what another learned. Memories are built from the agent's stored conversations, so a value its conversation history redaction removes is never remembered. Keeping special category data in memories requires a lawful basis and the notices and consents the DPA and the ElevenAgent Terms require; health data also requires a HIPAA BAA that permits processing it. Tell end users that the agent remembers them across conversations and give them a way to opt out; erase a user's memories with the Erase User Memory endpoint.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// How much of the user's history the agent carries into the prompt: remembered facts plus verbatim transcript from earlier conversations. `minimal` keeps the facts and a short window of recent conversation, for high-volume short conversations. `balanced` suits most agents. `maximum` carries as much recent conversation as fits. Larger scales cost more prompt tokens per turn, but tend to remember intricate details better.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scale: Option<UserMemoryScale>,
    /// Which end users memories recognize. By default both ids your backend sends (`workspace_asserted`) and platform-provided ids (`provider_asserted`, such as a caller's phone number, matched only within the workspace). `challenge_verified` (users who pass an identity challenge) can be added. `unverified` is not accepted. Whoever is recognized as a user hears what the agent remembers about them, so check identity as strongly as those memories require. Platform accounts and phone numbers can be reassigned, so a new holder of one is recognized as the user who had it before. Remove `provider_asserted` to recognize only ids your backend sends.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub identity_policy: Option<IdentityPolicyOutput>,
}

impl UserMemorySettingsOutput {
    pub fn builder() -> UserMemorySettingsOutputBuilder {
        <UserMemorySettingsOutputBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UserMemorySettingsOutputBuilder {
    enabled: Option<bool>,
    scale: Option<UserMemoryScale>,
    identity_policy: Option<IdentityPolicyOutput>,
}

impl UserMemorySettingsOutputBuilder {
    pub fn enabled(mut self, value: bool) -> Self {
        self.enabled = Some(value);
        self
    }

    pub fn scale(mut self, value: UserMemoryScale) -> Self {
        self.scale = Some(value);
        self
    }

    pub fn identity_policy(mut self, value: IdentityPolicyOutput) -> Self {
        self.identity_policy = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UserMemorySettingsOutput`].
    pub fn build(self) -> Result<UserMemorySettingsOutput, BuildError> {
        Ok(UserMemorySettingsOutput {
            enabled: self.enabled,
            scale: self.scale,
            identity_policy: self.identity_policy,
        })
    }
}
