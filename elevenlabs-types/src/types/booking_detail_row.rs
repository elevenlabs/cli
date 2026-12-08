pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// A row in the booking details table (label + value, both block lists).
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct BookingDetailRow {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<Vec<BookingDetailRowLabelItem>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<Vec<BookingDetailRowValueItem>>,
}

impl BookingDetailRow {
    pub fn builder() -> BookingDetailRowBuilder {
        <BookingDetailRowBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BookingDetailRowBuilder {
    label: Option<Vec<BookingDetailRowLabelItem>>,
    value: Option<Vec<BookingDetailRowValueItem>>,
}

impl BookingDetailRowBuilder {
    pub fn label(mut self, value: Vec<BookingDetailRowLabelItem>) -> Self {
        self.label = Some(value);
        self
    }

    pub fn value(mut self, value: Vec<BookingDetailRowValueItem>) -> Self {
        self.value = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BookingDetailRow`].
    pub fn build(self) -> Result<BookingDetailRow, BuildError> {
        Ok(BookingDetailRow {
            label: self.label,
            value: self.value,
        })
    }
}
