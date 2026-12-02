pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Which end users an agent feature recognizes. Each feature that acts for an end
/// user embeds its own, with its own default.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct IdentityPolicyInput {
    /// The end user is recognized when any rule matches. `workspace_asserted`: ids your backend sends through the API, your webhooks or your own app. `challenge_verified`: identities the user proved through a challenge. `provider_asserted`: platform-provided ids, the account a user messages from as the platform (Slack, WhatsApp, Telegram) reports it; ElevenLabs does not verify who uses the account. `unverified`: identities nobody verified, such as a caller's phone number, which can be spoofed.
    #[serde(default)]
    pub rules: Vec<IdentityPolicyRule>,
}

impl IdentityPolicyInput {
    pub fn builder() -> IdentityPolicyInputBuilder {
        <IdentityPolicyInputBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct IdentityPolicyInputBuilder {
    rules: Option<Vec<IdentityPolicyRule>>,
}

impl IdentityPolicyInputBuilder {
    pub fn rules(mut self, value: Vec<IdentityPolicyRule>) -> Self {
        self.rules = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`IdentityPolicyInput`].
    /// This method will fail if any of the following fields are not set:
    /// - [`rules`](IdentityPolicyInputBuilder::rules)
    pub fn build(self) -> Result<IdentityPolicyInput, BuildError> {
        Ok(IdentityPolicyInput {
            rules: self.rules.ok_or_else(|| BuildError::missing_field("rules"))?,
        })
    }
}
