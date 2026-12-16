pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ResellerPeriodCounters {
    /// Null on a per-channel tier.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub credits_used: Option<f64>,
    /// Credits past the allowance billed as overage; null on a per-channel tier.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub overage_credits: Option<f64>,
    #[serde(default)]
    pub channel_pools: Vec<ResellerChannelPoolCounter>,
}

impl ResellerPeriodCounters {
    pub fn builder() -> ResellerPeriodCountersBuilder {
        <ResellerPeriodCountersBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ResellerPeriodCountersBuilder {
    credits_used: Option<f64>,
    overage_credits: Option<f64>,
    channel_pools: Option<Vec<ResellerChannelPoolCounter>>,
}

impl ResellerPeriodCountersBuilder {
    pub fn credits_used(mut self, value: f64) -> Self {
        self.credits_used = Some(value);
        self
    }

    pub fn overage_credits(mut self, value: f64) -> Self {
        self.overage_credits = Some(value);
        self
    }

    pub fn channel_pools(mut self, value: Vec<ResellerChannelPoolCounter>) -> Self {
        self.channel_pools = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ResellerPeriodCounters`].
    /// This method will fail if any of the following fields are not set:
    /// - [`channel_pools`](ResellerPeriodCountersBuilder::channel_pools)
    pub fn build(self) -> Result<ResellerPeriodCounters, BuildError> {
        Ok(ResellerPeriodCounters {
            credits_used: self.credits_used,
            overage_credits: self.overage_credits,
            channel_pools: self.channel_pools.ok_or_else(|| BuildError::missing_field("channel_pools"))?,
        })
    }
}
