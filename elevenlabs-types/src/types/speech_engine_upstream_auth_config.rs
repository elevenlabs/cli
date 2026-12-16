pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Public verification metadata for authenticating inbound Speech Engine connections from ElevenLabs.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SpeechEngineUpstreamAuthConfig {
    /// Expected JWT `iss` claim for `X-ElevenLabs-Speech-Engine-Signature` tokens minted by this stack for the workspace.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub issuer: Option<String>,
    /// Active ML-DSA-44 public JWKs (RFC 9964 `kty: AKP`) used to verify the ML-DSA-44 JWT carried in the `X-ElevenLabs-Speech-Engine-Signature` header on inbound Speech Engine WebSocket connections.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keys: Option<Vec<SpeechEnginePublicJwk>>,
}

impl SpeechEngineUpstreamAuthConfig {
    pub fn builder() -> SpeechEngineUpstreamAuthConfigBuilder {
        <SpeechEngineUpstreamAuthConfigBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SpeechEngineUpstreamAuthConfigBuilder {
    issuer: Option<String>,
    keys: Option<Vec<SpeechEnginePublicJwk>>,
}

impl SpeechEngineUpstreamAuthConfigBuilder {
    pub fn issuer(mut self, value: impl Into<String>) -> Self {
        self.issuer = Some(value.into());
        self
    }

    pub fn keys(mut self, value: Vec<SpeechEnginePublicJwk>) -> Self {
        self.keys = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SpeechEngineUpstreamAuthConfig`].
    pub fn build(self) -> Result<SpeechEngineUpstreamAuthConfig, BuildError> {
        Ok(SpeechEngineUpstreamAuthConfig {
            issuer: self.issuer,
            keys: self.keys,
        })
    }
}
