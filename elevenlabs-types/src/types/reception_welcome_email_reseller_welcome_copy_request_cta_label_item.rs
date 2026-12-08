pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum ResellerWelcomeCopyRequestCtaLabelItem {
        #[serde(rename = "placeholder")]
        #[non_exhaustive]
        Placeholder {
            #[serde(flatten)]
            data: PlaceholderBlock,
        },

        #[serde(rename = "text")]
        #[non_exhaustive]
        Text {
            #[serde(flatten)]
            data: TextBlock,
        },

        /// Catch-all variant for unrecognized discriminant values.
        /// If the server sends a discriminant not recognized by the current SDK
        /// version, the raw payload is captured here so callers can still inspect it.
        #[serde(untagged)]
        __Unknown(serde_json::Value),
}

impl ResellerWelcomeCopyRequestCtaLabelItem {
    pub fn placeholder(data: PlaceholderBlock) -> Self {
        Self::Placeholder { data }
    }

    pub fn text(data: TextBlock) -> Self {
        Self::Text { data }
    }

    pub fn unknown(value: serde_json::Value) -> Self {
        Self::__Unknown(value)
    }
}
