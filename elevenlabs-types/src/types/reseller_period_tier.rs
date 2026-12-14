pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ResellerPeriodTier {
    #[serde(default)]
    pub tier_id: String,
    #[serde(default)]
    pub tier_name: String,
    /// Credits the shared pool granted, rollover included; null on a per-channel tier.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub credits: Option<f64>,
    /// Allowances per channel; empty on a shared-pool tier.
    #[serde(default)]
    pub channel_pools: Vec<ResellerChannelPoolAllowance>,
}

impl ResellerPeriodTier {
    pub fn builder() -> ResellerPeriodTierBuilder {
        <ResellerPeriodTierBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ResellerPeriodTierBuilder {
    tier_id: Option<String>,
    tier_name: Option<String>,
    credits: Option<f64>,
    channel_pools: Option<Vec<ResellerChannelPoolAllowance>>,
}

impl ResellerPeriodTierBuilder {
    pub fn tier_id(mut self, value: impl Into<String>) -> Self {
        self.tier_id = Some(value.into());
        self
    }

    pub fn tier_name(mut self, value: impl Into<String>) -> Self {
        self.tier_name = Some(value.into());
        self
    }

    pub fn credits(mut self, value: f64) -> Self {
        self.credits = Some(value);
        self
    }

    pub fn channel_pools(mut self, value: Vec<ResellerChannelPoolAllowance>) -> Self {
        self.channel_pools = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ResellerPeriodTier`].
    /// This method will fail if any of the following fields are not set:
    /// - [`tier_id`](ResellerPeriodTierBuilder::tier_id)
    /// - [`tier_name`](ResellerPeriodTierBuilder::tier_name)
    /// - [`channel_pools`](ResellerPeriodTierBuilder::channel_pools)
    pub fn build(self) -> Result<ResellerPeriodTier, BuildError> {
        Ok(ResellerPeriodTier {
            tier_id: self.tier_id.ok_or_else(|| BuildError::missing_field("tier_id"))?,
            tier_name: self.tier_name.ok_or_else(|| BuildError::missing_field("tier_name"))?,
            credits: self.credits,
            channel_pools: self.channel_pools.ok_or_else(|| BuildError::missing_field("channel_pools"))?,
        })
    }
}
