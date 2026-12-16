pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum KnowledgeBaseToolResultModelEntriesItem {
        #[serde(rename = "chunk")]
        #[non_exhaustive]
        Chunk {
            #[serde(default)]
            document_id: String,
            #[serde(default)]
            content: String,
            #[serde(skip_serializing_if = "Option::is_none")]
            source_url: Option<String>,
        },

        #[serde(rename = "document")]
        #[non_exhaustive]
        Document {
            #[serde(default)]
            document_id: String,
            #[serde(default)]
            content: String,
            #[serde(skip_serializing_if = "Option::is_none")]
            truncated: Option<bool>,
        },

        /// Catch-all variant for unrecognized discriminant values.
        /// If the server sends a discriminant not recognized by the current SDK
        /// version, the raw payload is captured here so callers can still inspect it.
        #[serde(untagged)]
        __Unknown(serde_json::Value),
}

impl KnowledgeBaseToolResultModelEntriesItem {
    pub fn chunk(document_id: String, content: String) -> Self {
        Self::Chunk { document_id, content, source_url: None }
    }

    pub fn document(document_id: String, content: String) -> Self {
        Self::Document { document_id, content, truncated: None }
    }

    pub fn chunk_with_source_url(document_id: String, content: String, source_url: String) -> Self {
        Self::Chunk { document_id, content, source_url: Some(source_url) }
    }

    pub fn document_with_truncated(document_id: String, content: String, truncated: bool) -> Self {
        Self::Document { document_id, content, truncated: Some(truncated) }
    }

    pub fn unknown(value: serde_json::Value) -> Self {
        Self::__Unknown(value)
    }
}
