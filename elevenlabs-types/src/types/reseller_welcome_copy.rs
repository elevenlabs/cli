pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ResellerWelcomeCopy {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details_table: Option<Vec<BookingDetailRow>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject: Option<Vec<ResellerWelcomeCopySubjectItem>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub heading: Option<Vec<ResellerWelcomeCopyHeadingItem>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub greeting: Option<Vec<ResellerWelcomeCopyGreetingItem>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub intro: Option<Vec<ResellerWelcomeCopyIntroItem>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<Vec<ResellerWelcomeCopyBodyItem>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cta_label: Option<Vec<ResellerWelcomeCopyCtaLabelItem>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub closing: Option<Vec<ResellerWelcomeCopyClosingItem>>,
}

impl ResellerWelcomeCopy {
    pub fn builder() -> ResellerWelcomeCopyBuilder {
        <ResellerWelcomeCopyBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ResellerWelcomeCopyBuilder {
    details_table: Option<Vec<BookingDetailRow>>,
    subject: Option<Vec<ResellerWelcomeCopySubjectItem>>,
    heading: Option<Vec<ResellerWelcomeCopyHeadingItem>>,
    greeting: Option<Vec<ResellerWelcomeCopyGreetingItem>>,
    intro: Option<Vec<ResellerWelcomeCopyIntroItem>>,
    body: Option<Vec<ResellerWelcomeCopyBodyItem>>,
    cta_label: Option<Vec<ResellerWelcomeCopyCtaLabelItem>>,
    closing: Option<Vec<ResellerWelcomeCopyClosingItem>>,
}

impl ResellerWelcomeCopyBuilder {
    pub fn details_table(mut self, value: Vec<BookingDetailRow>) -> Self {
        self.details_table = Some(value);
        self
    }

    pub fn subject(mut self, value: Vec<ResellerWelcomeCopySubjectItem>) -> Self {
        self.subject = Some(value);
        self
    }

    pub fn heading(mut self, value: Vec<ResellerWelcomeCopyHeadingItem>) -> Self {
        self.heading = Some(value);
        self
    }

    pub fn greeting(mut self, value: Vec<ResellerWelcomeCopyGreetingItem>) -> Self {
        self.greeting = Some(value);
        self
    }

    pub fn intro(mut self, value: Vec<ResellerWelcomeCopyIntroItem>) -> Self {
        self.intro = Some(value);
        self
    }

    pub fn body(mut self, value: Vec<ResellerWelcomeCopyBodyItem>) -> Self {
        self.body = Some(value);
        self
    }

    pub fn cta_label(mut self, value: Vec<ResellerWelcomeCopyCtaLabelItem>) -> Self {
        self.cta_label = Some(value);
        self
    }

    pub fn closing(mut self, value: Vec<ResellerWelcomeCopyClosingItem>) -> Self {
        self.closing = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ResellerWelcomeCopy`].
    pub fn build(self) -> Result<ResellerWelcomeCopy, BuildError> {
        Ok(ResellerWelcomeCopy {
            details_table: self.details_table,
            subject: self.subject,
            heading: self.heading,
            greeting: self.greeting,
            intro: self.intro,
            body: self.body,
            cta_label: self.cta_label,
            closing: self.closing,
        })
    }
}
