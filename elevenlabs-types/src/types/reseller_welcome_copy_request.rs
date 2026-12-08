pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ResellerWelcomeCopyRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details_table: Option<Vec<BookingDetailRow>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject: Option<Vec<ResellerWelcomeCopyRequestSubjectItem>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub heading: Option<Vec<ResellerWelcomeCopyRequestHeadingItem>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub greeting: Option<Vec<ResellerWelcomeCopyRequestGreetingItem>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub intro: Option<Vec<ResellerWelcomeCopyRequestIntroItem>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<Vec<ResellerWelcomeCopyRequestBodyItem>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cta_label: Option<Vec<ResellerWelcomeCopyRequestCtaLabelItem>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub closing: Option<Vec<ResellerWelcomeCopyRequestClosingItem>>,
    #[serde(skip)]
    pub language: Option<WelcomeEmailUpdateRequestLanguage>,
}

impl ResellerWelcomeCopyRequest {
    pub fn builder() -> ResellerWelcomeCopyRequestBuilder {
        <ResellerWelcomeCopyRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ResellerWelcomeCopyRequestBuilder {
    details_table: Option<Vec<BookingDetailRow>>,
    subject: Option<Vec<ResellerWelcomeCopyRequestSubjectItem>>,
    heading: Option<Vec<ResellerWelcomeCopyRequestHeadingItem>>,
    greeting: Option<Vec<ResellerWelcomeCopyRequestGreetingItem>>,
    intro: Option<Vec<ResellerWelcomeCopyRequestIntroItem>>,
    body: Option<Vec<ResellerWelcomeCopyRequestBodyItem>>,
    cta_label: Option<Vec<ResellerWelcomeCopyRequestCtaLabelItem>>,
    closing: Option<Vec<ResellerWelcomeCopyRequestClosingItem>>,
    language: Option<WelcomeEmailUpdateRequestLanguage>,
}

impl ResellerWelcomeCopyRequestBuilder {
    pub fn details_table(mut self, value: Vec<BookingDetailRow>) -> Self {
        self.details_table = Some(value);
        self
    }

    pub fn subject(mut self, value: Vec<ResellerWelcomeCopyRequestSubjectItem>) -> Self {
        self.subject = Some(value);
        self
    }

    pub fn heading(mut self, value: Vec<ResellerWelcomeCopyRequestHeadingItem>) -> Self {
        self.heading = Some(value);
        self
    }

    pub fn greeting(mut self, value: Vec<ResellerWelcomeCopyRequestGreetingItem>) -> Self {
        self.greeting = Some(value);
        self
    }

    pub fn intro(mut self, value: Vec<ResellerWelcomeCopyRequestIntroItem>) -> Self {
        self.intro = Some(value);
        self
    }

    pub fn body(mut self, value: Vec<ResellerWelcomeCopyRequestBodyItem>) -> Self {
        self.body = Some(value);
        self
    }

    pub fn cta_label(mut self, value: Vec<ResellerWelcomeCopyRequestCtaLabelItem>) -> Self {
        self.cta_label = Some(value);
        self
    }

    pub fn closing(mut self, value: Vec<ResellerWelcomeCopyRequestClosingItem>) -> Self {
        self.closing = Some(value);
        self
    }

    pub fn language(mut self, value: WelcomeEmailUpdateRequestLanguage) -> Self {
        self.language = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ResellerWelcomeCopyRequest`].
    pub fn build(self) -> Result<ResellerWelcomeCopyRequest, BuildError> {
        Ok(ResellerWelcomeCopyRequest {
            details_table: self.details_table,
            subject: self.subject,
            heading: self.heading,
            greeting: self.greeting,
            intro: self.intro,
            body: self.body,
            cta_label: self.cta_label,
            closing: self.closing,
            language: self.language,
        })
    }
}

