pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// RFC 9964 public AKP JWK for verifying upstream Speech Engine ML-DSA-44 JWTs.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SpeechEnginePublicJwk {
    /// Key identifier matching the JWT header `kid`.
    #[serde(default)]
    pub kid: String,
    /// JSON Web Key type (RFC 9964 Algorithm Key Pair).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kty: Option<String>,
    /// JWT signing algorithm (NIST FIPS 204 / RFC 9964).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alg: Option<String>,
    /// Public key use.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#use: Option<String>,
    /// Base64url-encoded 1,312-byte ML-DSA-44 public key (NIST FIPS 204 / RFC 9964).
    #[serde(default)]
    pub r#pub: String,
}

impl SpeechEnginePublicJwk {
    pub fn builder() -> SpeechEnginePublicJwkBuilder {
        <SpeechEnginePublicJwkBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SpeechEnginePublicJwkBuilder {
    kid: Option<String>,
    kty: Option<String>,
    alg: Option<String>,
    r#use: Option<String>,
    r#pub: Option<String>,
}

impl SpeechEnginePublicJwkBuilder {
    pub fn kid(mut self, value: impl Into<String>) -> Self {
        self.kid = Some(value.into());
        self
    }

    pub fn kty(mut self, value: impl Into<String>) -> Self {
        self.kty = Some(value.into());
        self
    }

    pub fn alg(mut self, value: impl Into<String>) -> Self {
        self.alg = Some(value.into());
        self
    }

    pub fn r#use(mut self, value: impl Into<String>) -> Self {
        self.r#use = Some(value.into());
        self
    }

    pub fn r#pub(mut self, value: impl Into<String>) -> Self {
        self.r#pub = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SpeechEnginePublicJwk`].
    /// This method will fail if any of the following fields are not set:
    /// - [`kid`](SpeechEnginePublicJwkBuilder::kid)
    /// - [`r#pub`](SpeechEnginePublicJwkBuilder::r#pub)
    pub fn build(self) -> Result<SpeechEnginePublicJwk, BuildError> {
        Ok(SpeechEnginePublicJwk {
            kid: self.kid.ok_or_else(|| BuildError::missing_field("kid"))?,
            kty: self.kty,
            alg: self.alg,
            r#use: self.r#use,
            r#pub: self.r#pub.ok_or_else(|| BuildError::missing_field("r#pub"))?,
        })
    }
}
