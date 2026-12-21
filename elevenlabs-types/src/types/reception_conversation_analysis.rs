pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ReceptionConversationAnalysis {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    /// What the caller wanted, e.g. Book Appointment.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub intent: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub priority: Option<PriorityIntent>,
    /// As the app's Spam view shows it: the owner's own decision when they made one, else the call analysis', which never counts an emergency or a call that produced a booking, order or quote.
    #[serde(default)]
    pub is_spam: bool,
}

impl ReceptionConversationAnalysis {
    pub fn builder() -> ReceptionConversationAnalysisBuilder {
        <ReceptionConversationAnalysisBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ReceptionConversationAnalysisBuilder {
    title: Option<String>,
    summary: Option<String>,
    intent: Option<String>,
    priority: Option<PriorityIntent>,
    is_spam: Option<bool>,
}

impl ReceptionConversationAnalysisBuilder {
    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    pub fn summary(mut self, value: impl Into<String>) -> Self {
        self.summary = Some(value.into());
        self
    }

    pub fn intent(mut self, value: impl Into<String>) -> Self {
        self.intent = Some(value.into());
        self
    }

    pub fn priority(mut self, value: PriorityIntent) -> Self {
        self.priority = Some(value);
        self
    }

    pub fn is_spam(mut self, value: bool) -> Self {
        self.is_spam = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ReceptionConversationAnalysis`].
    /// This method will fail if any of the following fields are not set:
    /// - [`is_spam`](ReceptionConversationAnalysisBuilder::is_spam)
    pub fn build(self) -> Result<ReceptionConversationAnalysis, BuildError> {
        Ok(ReceptionConversationAnalysis {
            title: self.title,
            summary: self.summary,
            intent: self.intent,
            priority: self.priority,
            is_spam: self.is_spam.ok_or_else(|| BuildError::missing_field("is_spam"))?,
        })
    }
}
