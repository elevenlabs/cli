pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct RenderedUserMemoryFact {
    /// ID of the fact, to delete it on its own.
    #[serde(default)]
    pub id: String,
    /// What the fact is about, e.g. `diet`.
    #[serde(default)]
    pub attribute: String,
    /// The fact itself, e.g. `Is vegetarian.`
    #[serde(default)]
    pub text: String,
    /// When it became true, or for an event when it happened.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub valid_from: Option<String>,
    /// When it stopped being true.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub valid_to: Option<String>,
    /// When agents learned it.
    #[serde(default)]
    pub learned_at_unix_secs: i64,
    /// When agents stopped believing it. Unset while still believed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invalidated_at_unix_secs: Option<i64>,
    /// How many times the user has said it.
    #[serde(default)]
    pub reference_count: i64,
    /// The latest conversation in which the user said it.
    #[serde(default)]
    pub last_seen_conversation_id: String,
}

impl RenderedUserMemoryFact {
    pub fn builder() -> RenderedUserMemoryFactBuilder {
        <RenderedUserMemoryFactBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RenderedUserMemoryFactBuilder {
    id: Option<String>,
    attribute: Option<String>,
    text: Option<String>,
    valid_from: Option<String>,
    valid_to: Option<String>,
    learned_at_unix_secs: Option<i64>,
    invalidated_at_unix_secs: Option<i64>,
    reference_count: Option<i64>,
    last_seen_conversation_id: Option<String>,
}

impl RenderedUserMemoryFactBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn attribute(mut self, value: impl Into<String>) -> Self {
        self.attribute = Some(value.into());
        self
    }

    pub fn text(mut self, value: impl Into<String>) -> Self {
        self.text = Some(value.into());
        self
    }

    pub fn valid_from(mut self, value: impl Into<String>) -> Self {
        self.valid_from = Some(value.into());
        self
    }

    pub fn valid_to(mut self, value: impl Into<String>) -> Self {
        self.valid_to = Some(value.into());
        self
    }

    pub fn learned_at_unix_secs(mut self, value: i64) -> Self {
        self.learned_at_unix_secs = Some(value);
        self
    }

    pub fn invalidated_at_unix_secs(mut self, value: i64) -> Self {
        self.invalidated_at_unix_secs = Some(value);
        self
    }

    pub fn reference_count(mut self, value: i64) -> Self {
        self.reference_count = Some(value);
        self
    }

    pub fn last_seen_conversation_id(mut self, value: impl Into<String>) -> Self {
        self.last_seen_conversation_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`RenderedUserMemoryFact`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](RenderedUserMemoryFactBuilder::id)
    /// - [`attribute`](RenderedUserMemoryFactBuilder::attribute)
    /// - [`text`](RenderedUserMemoryFactBuilder::text)
    /// - [`learned_at_unix_secs`](RenderedUserMemoryFactBuilder::learned_at_unix_secs)
    /// - [`reference_count`](RenderedUserMemoryFactBuilder::reference_count)
    /// - [`last_seen_conversation_id`](RenderedUserMemoryFactBuilder::last_seen_conversation_id)
    pub fn build(self) -> Result<RenderedUserMemoryFact, BuildError> {
        Ok(RenderedUserMemoryFact {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            attribute: self.attribute.ok_or_else(|| BuildError::missing_field("attribute"))?,
            text: self.text.ok_or_else(|| BuildError::missing_field("text"))?,
            valid_from: self.valid_from,
            valid_to: self.valid_to,
            learned_at_unix_secs: self.learned_at_unix_secs.ok_or_else(|| BuildError::missing_field("learned_at_unix_secs"))?,
            invalidated_at_unix_secs: self.invalidated_at_unix_secs,
            reference_count: self.reference_count.ok_or_else(|| BuildError::missing_field("reference_count"))?,
            last_seen_conversation_id: self.last_seen_conversation_id.ok_or_else(|| BuildError::missing_field("last_seen_conversation_id"))?,
        })
    }
}
