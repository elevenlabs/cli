pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ReceptionResellerBillingPeriod {
    #[serde(default)]
    pub billing_cycle_id: String,
    /// An annual term has one period per monthly allowance.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub billing_period: Option<BillingPeriod>,
    #[serde(default)]
    pub start_unix: i64,
    /// When the period closed; earlier than scheduled after a tier change.
    #[serde(default)]
    pub end_unix: i64,
    pub closed_by: ReceptionGrantReason,
    #[serde(default)]
    pub tier: ResellerPeriodTier,
    /// As of the close.
    #[serde(default)]
    pub counters: ResellerPeriodCounters,
}

impl ReceptionResellerBillingPeriod {
    pub fn builder() -> ReceptionResellerBillingPeriodBuilder {
        <ReceptionResellerBillingPeriodBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ReceptionResellerBillingPeriodBuilder {
    billing_cycle_id: Option<String>,
    billing_period: Option<BillingPeriod>,
    start_unix: Option<i64>,
    end_unix: Option<i64>,
    closed_by: Option<ReceptionGrantReason>,
    tier: Option<ResellerPeriodTier>,
    counters: Option<ResellerPeriodCounters>,
}

impl ReceptionResellerBillingPeriodBuilder {
    pub fn billing_cycle_id(mut self, value: impl Into<String>) -> Self {
        self.billing_cycle_id = Some(value.into());
        self
    }

    pub fn billing_period(mut self, value: BillingPeriod) -> Self {
        self.billing_period = Some(value);
        self
    }

    pub fn start_unix(mut self, value: i64) -> Self {
        self.start_unix = Some(value);
        self
    }

    pub fn end_unix(mut self, value: i64) -> Self {
        self.end_unix = Some(value);
        self
    }

    pub fn closed_by(mut self, value: ReceptionGrantReason) -> Self {
        self.closed_by = Some(value);
        self
    }

    pub fn tier(mut self, value: ResellerPeriodTier) -> Self {
        self.tier = Some(value);
        self
    }

    pub fn counters(mut self, value: ResellerPeriodCounters) -> Self {
        self.counters = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ReceptionResellerBillingPeriod`].
    /// This method will fail if any of the following fields are not set:
    /// - [`billing_cycle_id`](ReceptionResellerBillingPeriodBuilder::billing_cycle_id)
    /// - [`start_unix`](ReceptionResellerBillingPeriodBuilder::start_unix)
    /// - [`end_unix`](ReceptionResellerBillingPeriodBuilder::end_unix)
    /// - [`closed_by`](ReceptionResellerBillingPeriodBuilder::closed_by)
    /// - [`tier`](ReceptionResellerBillingPeriodBuilder::tier)
    /// - [`counters`](ReceptionResellerBillingPeriodBuilder::counters)
    pub fn build(self) -> Result<ReceptionResellerBillingPeriod, BuildError> {
        Ok(ReceptionResellerBillingPeriod {
            billing_cycle_id: self.billing_cycle_id.ok_or_else(|| BuildError::missing_field("billing_cycle_id"))?,
            billing_period: self.billing_period,
            start_unix: self.start_unix.ok_or_else(|| BuildError::missing_field("start_unix"))?,
            end_unix: self.end_unix.ok_or_else(|| BuildError::missing_field("end_unix"))?,
            closed_by: self.closed_by.ok_or_else(|| BuildError::missing_field("closed_by"))?,
            tier: self.tier.ok_or_else(|| BuildError::missing_field("tier"))?,
            counters: self.counters.ok_or_else(|| BuildError::missing_field("counters"))?,
        })
    }
}
