pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct RenderedUserMemoryEntity {
    /// ID of the entity, to delete it with everything known about it.
    #[serde(default)]
    pub id: String,
    /// e.g. `Piotr N`. The user themselves is `user`.
    #[serde(default)]
    pub name: String,
    /// e.g. `person`, `company`, `dog`.
    #[serde(default)]
    pub r#type: String,
    /// Whether this is the user themselves.
    #[serde(default)]
    pub is_user: bool,
    /// How the user relates to it, e.g. `colleague`.
    #[serde(default)]
    pub relations: Vec<RenderedUserMemoryFact>,
    /// What holds about it until something replaces it.
    #[serde(default)]
    pub facts: Vec<RenderedUserMemoryFact>,
    /// Things that happened once.
    #[serde(default)]
    pub events: Vec<RenderedUserMemoryFact>,
}

impl RenderedUserMemoryEntity {
    pub fn builder() -> RenderedUserMemoryEntityBuilder {
        <RenderedUserMemoryEntityBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RenderedUserMemoryEntityBuilder {
    id: Option<String>,
    name: Option<String>,
    r#type: Option<String>,
    is_user: Option<bool>,
    relations: Option<Vec<RenderedUserMemoryFact>>,
    facts: Option<Vec<RenderedUserMemoryFact>>,
    events: Option<Vec<RenderedUserMemoryFact>>,
}

impl RenderedUserMemoryEntityBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: impl Into<String>) -> Self {
        self.r#type = Some(value.into());
        self
    }

    pub fn is_user(mut self, value: bool) -> Self {
        self.is_user = Some(value);
        self
    }

    pub fn relations(mut self, value: Vec<RenderedUserMemoryFact>) -> Self {
        self.relations = Some(value);
        self
    }

    pub fn facts(mut self, value: Vec<RenderedUserMemoryFact>) -> Self {
        self.facts = Some(value);
        self
    }

    pub fn events(mut self, value: Vec<RenderedUserMemoryFact>) -> Self {
        self.events = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`RenderedUserMemoryEntity`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](RenderedUserMemoryEntityBuilder::id)
    /// - [`name`](RenderedUserMemoryEntityBuilder::name)
    /// - [`r#type`](RenderedUserMemoryEntityBuilder::r#type)
    /// - [`is_user`](RenderedUserMemoryEntityBuilder::is_user)
    /// - [`relations`](RenderedUserMemoryEntityBuilder::relations)
    /// - [`facts`](RenderedUserMemoryEntityBuilder::facts)
    /// - [`events`](RenderedUserMemoryEntityBuilder::events)
    pub fn build(self) -> Result<RenderedUserMemoryEntity, BuildError> {
        Ok(RenderedUserMemoryEntity {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            r#type: self.r#type.ok_or_else(|| BuildError::missing_field("r#type"))?,
            is_user: self.is_user.ok_or_else(|| BuildError::missing_field("is_user"))?,
            relations: self.relations.ok_or_else(|| BuildError::missing_field("relations"))?,
            facts: self.facts.ok_or_else(|| BuildError::missing_field("facts"))?,
            events: self.events.ok_or_else(|| BuildError::missing_field("events"))?,
        })
    }
}
