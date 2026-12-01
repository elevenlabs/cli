pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Recognizes an end user the conversation established by `verification_method`.
/// 
/// Fields a rule gains later narrow what it matches and default to matching
/// anything, so a stored rule keeps its meaning.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct IdentityPolicyRule {
    /// How the conversation established who the end user is.
    pub verification_method: IdentityVerificationMethod,
}

impl IdentityPolicyRule {
    pub fn builder() -> IdentityPolicyRuleBuilder {
        <IdentityPolicyRuleBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct IdentityPolicyRuleBuilder {
    verification_method: Option<IdentityVerificationMethod>,
}

impl IdentityPolicyRuleBuilder {
    pub fn verification_method(mut self, value: IdentityVerificationMethod) -> Self {
        self.verification_method = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`IdentityPolicyRule`].
    /// This method will fail if any of the following fields are not set:
    /// - [`verification_method`](IdentityPolicyRuleBuilder::verification_method)
    pub fn build(self) -> Result<IdentityPolicyRule, BuildError> {
        Ok(IdentityPolicyRule {
            verification_method: self.verification_method.ok_or_else(|| BuildError::missing_field("verification_method"))?,
        })
    }
}
