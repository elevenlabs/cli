pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ReceptionConversationKnowledgeGap {
    #[serde(default)]
    pub knowledge_gap_id: String,
    /// What the caller asked that the receptionist could not answer.
    #[serde(default)]
    pub question: String,
    #[serde(default)]
    pub answer: String,
    pub status: ReceptionKnowledgeGapStatus,
    #[serde(default)]
    pub created_at_unix: i64,
}

impl ReceptionConversationKnowledgeGap {
    pub fn builder() -> ReceptionConversationKnowledgeGapBuilder {
        <ReceptionConversationKnowledgeGapBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ReceptionConversationKnowledgeGapBuilder {
    knowledge_gap_id: Option<String>,
    question: Option<String>,
    answer: Option<String>,
    status: Option<ReceptionKnowledgeGapStatus>,
    created_at_unix: Option<i64>,
}

impl ReceptionConversationKnowledgeGapBuilder {
    pub fn knowledge_gap_id(mut self, value: impl Into<String>) -> Self {
        self.knowledge_gap_id = Some(value.into());
        self
    }

    pub fn question(mut self, value: impl Into<String>) -> Self {
        self.question = Some(value.into());
        self
    }

    pub fn answer(mut self, value: impl Into<String>) -> Self {
        self.answer = Some(value.into());
        self
    }

    pub fn status(mut self, value: ReceptionKnowledgeGapStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn created_at_unix(mut self, value: i64) -> Self {
        self.created_at_unix = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ReceptionConversationKnowledgeGap`].
    /// This method will fail if any of the following fields are not set:
    /// - [`knowledge_gap_id`](ReceptionConversationKnowledgeGapBuilder::knowledge_gap_id)
    /// - [`question`](ReceptionConversationKnowledgeGapBuilder::question)
    /// - [`answer`](ReceptionConversationKnowledgeGapBuilder::answer)
    /// - [`status`](ReceptionConversationKnowledgeGapBuilder::status)
    /// - [`created_at_unix`](ReceptionConversationKnowledgeGapBuilder::created_at_unix)
    pub fn build(self) -> Result<ReceptionConversationKnowledgeGap, BuildError> {
        Ok(ReceptionConversationKnowledgeGap {
            knowledge_gap_id: self.knowledge_gap_id.ok_or_else(|| BuildError::missing_field("knowledge_gap_id"))?,
            question: self.question.ok_or_else(|| BuildError::missing_field("question"))?,
            answer: self.answer.ok_or_else(|| BuildError::missing_field("answer"))?,
            status: self.status.ok_or_else(|| BuildError::missing_field("status"))?,
            created_at_unix: self.created_at_unix.ok_or_else(|| BuildError::missing_field("created_at_unix"))?,
        })
    }
}
